# Ollama Task Handoff Adapter (Inference-only MVP)

This is a local-only inference adapter for bounded delegated subtasks. It is not yet an autonomous coding agent: it cannot read a repository, execute tools, edit files, create branches, or merge code. The parent orchestrator must supply a task envelope and independently validate the returned proposal.

## Requirements

- Node.js 22+
- Ollama installed and running locally
- A local model pulled into Ollama (default candidate: `qwen3.5:2b`)

No paid model API or remote inference endpoint is used.

## Run

Start Ollama and ensure the chosen model is available locally:

```bash
ollama pull qwen3.5:2b
ollama run qwen3.5:2b
```

Create a task envelope JSON file with:
- `policy_class: "permitted"`
- `fallback_policy: "local-only"` or `"approved-open-source-only"`
- `data_classification: "public"` or `"internal"`
- a unique task/parent ID, repository, base ref and isolated branch
- `permissions.write: false`
- acceptance criteria

Then run:

```bash
node scripts/ollama-handoff.mjs task-envelope.json
```

Optional environment variables:
- `OLLAMA_HOST`: loopback address only; default `http://127.0.0.1:11434`
- `OLLAMA_MODEL`: local Ollama model tag; default `qwen3.5:2b`

## Safety properties

- Denies tasks not explicitly classified as permitted.
- Denies restricted data.
- Requires inference-only, read-only task permissions.
- Rejects non-loopback Ollama endpoints.
- Sends no tools to the model.
- Does not execute returned content or write to a repository.
- Does not silently fall back to a remote or paid provider if local Ollama fails.
- No task permission can be expanded by the child model.

## Current limits

This is a first adapter, not the complete ecosystem router. Local model availability and performance have not yet been verified on the user's laptop. CI uses a mocked Ollama response and proves request/policy handling only; it does not prove that local inference is installed or fast enough. A future agent-runtime adapter can add repository worktree creation and bounded tools behind the same task contract.
