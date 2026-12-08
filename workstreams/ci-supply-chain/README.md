# CI & Supply-Chain Workstream

## Goal
Establish free-tier-friendly repository validation and software supply-chain hygiene.

## First deliverables
- Test, lint and typecheck workflow templates.
- Secret scanning and dependency vulnerability checks.
- SBOM and provenance evaluation.
- Least-privilege GitHub Actions permissions.
- PR summaries with exact test evidence and release readiness.

## Acceptance
Workflows run on public repositories without paid runner assumptions, never expose secrets to untrusted PRs, and fail closed on critical validation errors.
