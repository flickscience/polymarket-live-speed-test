# Workstream Tree and Integration Plan

```text
AI DEVELOPMENT & AUTOMATION
|
+-- Intake / project discovery
|   +-- repository inventory
|   +-- licence, activity, dependency and security review
|   +-- baseline build and test capture
|
+-- Coding workflow [workstream/agent-runtime]
|   +-- task spec -> isolated branch -> agent patch
|   +-- unit/static/integration checks
|   +-- independent review -> PR -> approval
|
+-- Model workflow [workstream/model-intelligence]
|   +-- local/open model inventory
|   +-- provider adapter and model routing
|   +-- quality, latency and resource evaluation
|
+-- Authorized security workflow [workstream/bug-bounty-authorized]
|   +-- program rules and written scope intake
|   +-- allowlist and exclusions
|   +-- passive discovery
|   +-- low-impact, rate-limited checks
|   +-- manual reproduction and evidence
|   +-- report draft and responsible disclosure
|
+-- CI / supply-chain workflow [workstream/ci-supply-chain]
|   +-- tests and lint
|   +-- dependency and secret scanning
|   +-- SBOM / provenance checks
|   +-- release gates
|
+-- Integration
    +-- combine tested workstreams
    +-- compatibility checks
    +-- release notes and rollback plan
```

## Branch model

- `main`: stable, reviewed baseline.
- `automation-foundation`: current integration foundation under review.
- `workstream/*`: isolated parallel development tracks based on the foundation.
- Each workstream submits a pull request to the integration branch after passing its checks.
- Integration PRs are not auto-merged to the stable default branch.
- Avoid long-lived divergence; rebase/merge from the agreed integration base as needed.

## Completion definition

A workstream is complete only when its scope, implementation, tests, security review, operator instructions and rollback notes are present. A branch existing is not evidence of a working feature.
