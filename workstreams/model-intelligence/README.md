# Model & Intelligence Workstream

## Goal
Build a provider-neutral model inventory, adapter contract and reproducible evaluation harness.

## First deliverables
- Candidate register with upstream source, licence, model-weight terms and last-verified date.
- Adapter interface for chat, tool calling, structured output and health checks.
- Evaluation dataset and reproducible latency/quality/resource report.
- Local inference feasibility assessment separate from remote free-tier availability.

## Acceptance
No provider is hard-coded into the agent runtime. No secrets in source. Benchmarks record hardware, model revision, quantization, prompt version, latency and quality. No model is marked free without verifying its current usage terms.
