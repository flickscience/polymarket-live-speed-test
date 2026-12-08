# Model and Agent Evaluation Plan

## Objective

Select a low-cost, replaceable model and agent stack without assuming the local laptop can host large models.

## Candidate layers

- Inference: Ollama or llama.cpp for local model serving; remote APIs only where a verified free tier or approved budget exists.
- Agent framework: smolagents or LangGraph for explicit tool and state orchestration.
- Coding surface: OpenCode, Aider, Cline or OpenHands depending on task and sandbox requirements.
- Gateway: a provider adapter/router only when it materially simplifies multi-model failover and usage controls.

## Evaluation dimensions

1. Licence and commercial-use terms for both code and model weights.
2. Current maintenance, release cadence, open issues and security advisories.
3. Minimum and recommended RAM/VRAM, disk footprint and measured tokens/sec.
4. Context window, tool calling, structured output and multilingual performance.
5. Offline capability and data egress.
6. Sandboxing, filesystem boundaries, shell permissions and approval gates.
7. Model quality on our real tasks: repository analysis, code repair, test generation, research synthesis and Hindi/English instructions.
8. Total cost including inference, compute, storage and operator time.

## Benchmark policy

Use a fixed test set and record model ID, quantization, hardware, prompt version, tokens, latency, success rate and human correction rate. Do not select by benchmark marketing or star count alone.

## Hardware constraint

The current Windows laptop configuration recorded in the project context has 8 GB RAM and integrated graphics. Treat it as a control/interactive client, not a suitable host for large local models. Benchmark small quantized models only if memory and thermal limits permit; prefer free remote compute only when terms, quotas and availability are verified.
