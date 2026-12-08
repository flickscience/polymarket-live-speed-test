# Agent Runtime Workstream

## Goal
Design a safe, resumable agent execution loop integrated with GitHub issues, branches, pull requests and tests.

## First deliverables
- Task schema with objective, allowed paths, tools, permissions and acceptance tests.
- Explicit planner / executor / reviewer separation.
- Durable task state, bounded retries and audit events.
- Sandboxed command execution with no ambient credentials.
- Human approval gates for privileged operations.

## Acceptance
A demo task can read a repository, create an isolated branch, implement a bounded change, run tests and prepare a PR. It cannot merge or deploy without approval.
