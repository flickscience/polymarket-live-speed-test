use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use polyfill_rs::{Side, StreamMessage};
use rust_decimal::Decimal;
use serde_json::Value;
use std::{collections::{BTreeMap, HashMap, HashSet}, time::{Duration, Instant}};
use tokio::{select, time::interval};
use tokio_tungstenite::{connect_async, tungstenite::Message};

const GAMMA: &str = "https://gamma-api.polymarket.com/events";
const WS: &str = "wss://ws-subscriptions-clob.polymarket.com/ws/market";
const MAX_TOKENS: usize = 400;

#[derive(Clone, Debug)]
struct Token {
    event: String,
    market: String,
    outcome: String,
}
#[derive(Default)]
struct Book {
    bids: BTreeMap<Decimal, Decimal>,
    asks: BTreeMap<Decimal, Decimal>,
    ready: bool,
    updates: u64,
    last_update: Option<Instant>,
}
impl Book {
    fn apply(&mut self, token_id: &str, event: StreamMessage) {
        match event {
            StreamMessage::Book(b) if b.asset_id == token_id => {
                self.bids = b.bids.into_iter().map(|x| (x.price, x.size)).collect();
                self.asks = b.asks.into_iter().map(|x| (x.price, x.size)).collect();
                self.ready = true;
                self.bump();
            }
            StreamMessage::PriceChange(p) => {
                for c in p.price_changes.into_iter().filter(|x| x.asset_id == token_id) {
                    if let Some(size) = c.size {
                        let side = match c.side {
                            Side::BUY => &mut self.bids,
                            Side::SELL => &mut self.asks,
                        };
                        if size.is_zero() { side.remove(&c.price); }
                        else { side.insert(c.price, size); }
                        if self.ready { self.bump(); }
                    }
                }
            }
            _ => {}
        }
    }
    fn bump(&mut self) { self.updates += 1; self.last_update = Some(Instant::now()); }
    fn best(&self) -> (Option<Decimal>, Option<Decimal>) {
        (self.bids.last_key_value().map(|(p,_)| *p), self.asks.first_key_value().map(|(p,_)| *p))
    }
}
fn arr(v: &Value) -> Vec<Value> {
    match v {
        Value::Array(a) => a.clone(),
        Value::String(s) => serde_json::from_str::<Vec<Value>>(s).unwrap_or_default(),
        _ => vec![],
    }
}
fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or_default().to_owned()
}
fn is_tennis(e: &Value) -> bool {
    let mut parts = vec![text(e,"title"), text(e,"slug"), text(e,"description")];
    for t in arr(&e["tags"]) {
        parts.push(t.as_str().map(str::to_owned).unwrap_or_else(|| text(&t,"label") + " " + &text(&t,"slug")));
    }
    let hay = parts.join(" ").to_lowercase();
    ["tennis","atp","wta","challenger","wimbledon","roland-garros","us-open","australian-open","itf"]
        .iter().any(|needle| hay.contains(needle))
}
async fn discover() -> Result<HashMap<String, Token>> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(15)).build()?;
    let events: Vec<Value> = client.get(GAMMA)
        .query(&[("active","true"),("closed","false"),("live","true"),("limit","500"),("order","volume24hr"),("ascending","false")])
        .send().await?.error_for_status()?.json().await.context("Gamma events response was not an array")?;
    let mut tokens = HashMap::new();
    let mut seen_events = HashSet::new();
    for e in events {
        let eid = text(&e,"id");
        if !is_tennis(&e) || e["live"] != true || e["closed"] == true || (!eid.is_empty() && !seen_events.insert(eid)) { continue; }
        let event_name = if text(&e,"title").is_empty() { text(&e,"slug") } else { text(&e,"title") };
        for m in arr(&e["markets"]) {
            if m["active"] == false || m["closed"] == true || m["enableOrderBook"] == false { continue; }
            let ids = arr(&m["clobTokenIds"]);
            let outcomes = arr(&m["outcomes"]);
            let market_name = if text(&m,"question").is_empty() { text(&m,"groupItemTitle") } else { text(&m,"question") };
            for (i,id) in ids.iter().enumerate() {
                let Some(id) = id.as_str() else { continue };
                let outcome = outcomes.get(i).and_then(Value::as_str).unwrap_or("Outcome").to_owned();
                if !id.is_empty() {
                    tokens.entry(id.to_owned()).or_insert(Token { event: event_name.clone(), market: market_name.clone(), outcome });
                }
            }
        }
    }
    Ok(tokens)
}
fn decode_batch(raw: &str) -> Result<Vec<StreamMessage>> {
    let v: Value = serde_json::from_str(raw)?;
    let values = v.as_array().cloned().unwrap_or_else(|| vec![v]);
    values.into_iter().map(|x| serde_json::from_value(x).map_err(Into::into)).collect()
}
async fn run_group(tokens: Vec<String>, meta: HashMap<String, Token>) -> Result<()> {
    let (mut socket, _) = connect_async(WS).await.context("WebSocket connect failed")?;
    let sub = serde_json::json!({"type":"market","assets_ids":tokens,"initial_dump":true,"custom_feature_enabled":true});
    socket.send(Message::Text(sub.to_string())).await?;
    let mut books: HashMap<String, Book> = tokens.iter().map(|t| (t.clone(), Book::default())).collect();
    println!("Subscribed to {} outcome tokens", tokens.len());
    let mut heartbeat = interval(Duration::from_secs(10));
    loop {
        let incoming = select! {
            _ = heartbeat.tick() => {
                socket.send(Message::Text("PING".into())).await?;
                continue;
            }
            msg = socket.next() => match msg { Some(msg) => msg?, None => break },
        };
        match incoming {
            Message::Text(raw) if raw == "PING" => socket.send(Message::Text("PONG".into())).await?,
            Message::Text(raw) if raw == "PONG" => {},
            Message::Text(raw) => {
                for event in decode_batch(&raw)? {
                    match &event {
                        StreamMessage::Book(b) => if let Some(book) = books.get_mut(&b.asset_id) { book.apply(&b.asset_id, event.clone()); },
                        StreamMessage::PriceChange(p) => {
                            let ids: HashSet<String> = p.price_changes.iter().map(|c| c.asset_id.clone()).collect();
                            for id in ids { if let Some(book) = books.get_mut(&id) { book.apply(&id, event.clone()); } }
                        }
                        _ => {}
                    }
                }
                for (id, book) in &books {
                    if let Some(last) = book.last_update {
                        let (bid,ask) = book.best();
                        let m = meta.get(id).expect("token metadata");
                        println!("{} | {} | {} | bid={} ask={} updates={} age={:.2}s",
                            m.event, m.market, m.outcome,
                            bid.map(|x|x.to_string()).unwrap_or_else(||"--".into()),
                            ask.map(|x|x.to_string()).unwrap_or_else(||"--".into()),
                            book.updates, last.elapsed().as_secs_f64());
                    }
                }
            }
            Message::Ping(p) => socket.send(Message::Pong(p)).await?,
            Message::Close(_) => break,
            _ => {}
        }
    }
    Ok(())
}
#[tokio::main]
async fn main() -> Result<()> {
    let meta = discover().await?;
    if meta.is_empty() { anyhow::bail!("Gamma returned no events matching live tennis filters. This may mean Gamma's live flag/tag metadata is incomplete."); }
    println!("Discovered {} live tennis outcome tokens", meta.len());
    let mut tokens: Vec<String> = meta.keys().cloned().collect();
    tokens.sort();
    if tokens.len() > MAX_TOKENS {
        eprintln!("Capping this run at {} tokens ({} discovered); raise MAX_TOKENS after confirming exchange subscription limits.", MAX_TOKENS, tokens.len());
        tokens.truncate(MAX_TOKENS);
    }
    for chunk in tokens.chunks(100) {
        let group = chunk.to_vec();
        let group_meta = meta.clone();
        tokio::spawn(async move {
            if let Err(e) = run_group(group, group_meta).await { eprintln!("stream group failed: {e:#}"); }
        });
    }
    tokio::signal::ctrl_c().await?;
    Ok(())
}
