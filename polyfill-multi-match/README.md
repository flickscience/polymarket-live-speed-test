# Polyfill multi-match live tennis monitor

This is an isolated Rust companion project for the existing Polymarket Live Speed Test dashboard. It uses the `polyfill-rs` stream message types and Polymarket's public Gamma + CLOB market WebSocket endpoints.

## Run

```bash
cd polyfill-multi-match
cargo run --release
```

No API key or trading credentials are required. Read-only market data only.

## Behaviour

- Discovers Gamma events marked `live=true`, then applies tennis-name/tag filtering.
- Extracts every CLOB outcome token from each eligible market (not just the first outcome).
- Subscribes to token groups over the public market WebSocket.
- Prints each token's best bid/ask, update count and local age of its last received update.
- Caps the initial run at 400 outcome tokens, in groups of 100. Adjust only after confirming current CLOB subscription limits.

## Important limitations

Gamma's `live=true` flag and text/tag metadata can be incomplete. This is a best-effort live-event filter, not a guarantee that every tennis match is discovered. The CLOB stream reports market order-book changes, not tennis point scores. A quiet book can legitimately show no new updates. Local receive age is not exchange-to-client network latency.

This companion is separate from the upstream `examples/orderbook` demo and does not modify or claim ownership of the upstream repository.
