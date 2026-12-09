import test from "node:test";
import assert from "node:assert/strict";
import { localOllamaEndpoint, runHandoff, validateTask } from "./ollama-handoff.mjs";

const validTask = () => ({
  task_id: "task-001",
  parent_task_id: "task-root",
  objective: "Review a local implementation plan and identify missing tests.",
  policy_class: "permitted",
  fallback_policy: "local-only",
  data_classification: "internal",
  repository: "flickscience/example",
  base_ref: "main",
  branch: "task/review-001",
  permissions: { read: true, write: false, execute: false, network: [] },
  acceptance_criteria: ["Return a review with test gaps."],
  allowed_paths: ["docs/"],
  non_goals: ["Do not edit files."]
});

test("accepts a bounded permitted local task", () => {
  assert.equal(validateTask(validTask()).task_id, "task-001");
});

test("blocks policy-denied work instead of handing it off", () => {
  assert.throws(() => validateTask({ ...validTask(), policy_class: "blocked" }), /must be permitted/);
});

test("blocks restricted data", () => {
  assert.throws(() => validateTask({ ...validTask(), data_classification: "restricted" }), /Restricted/);
});

test("requires read-only inference adapter permissions", () => {
  assert.throws(() => validateTask({ ...validTask(), permissions: { read: true, write: true } }), /write=false/);
});

test("rejects remote Ollama hosts", () => {
  assert.throws(() => localOllamaEndpoint("https://ollama.example.com"), /loopback/);
});

test("rejects malformed host", () => {
  assert.throws(() => localOllamaEndpoint("not a url"), /valid local URL/);
});

test("calls local Ollama and returns model response", async () => {
  let requestedUrl;
  let requestBody;
  const result = await runHandoff(validTask(), {
    host: "http://127.0.0.1:11434",
    model: "qwen3.5:2b",
    fetchImpl: async (url, options) => {
      requestedUrl = url;
      requestBody = JSON.parse(options.body);
      return {
        ok: true,
        json: async () => ({ model: "qwen3.5:2b", done: true, message: { content: "Review complete." } })
      };
    }
  });
  assert.equal(requestedUrl, "http://127.0.0.1:11434/api/chat");
  assert.deepEqual(requestBody.tools, []);
  assert.equal(result.provider, "ollama-local");
  assert.equal(result.response, "Review complete.");
});

test("does not silently fall back when local Ollama is unavailable", async () => {
  await assert.rejects(
    runHandoff(validTask(), {
      fetchImpl: async () => ({ ok: false, status: 503 })
    }),
    /no remote fallback was attempted/
  );
});

test("rejects empty model responses", async () => {
  await assert.rejects(
    runHandoff(validTask(), {
      fetchImpl: async () => ({
        ok: true,
        json: async () => ({ model: "qwen3.5:2b", message: { content: "" } })
      })
    }),
    /no assistant content/
  );
});
