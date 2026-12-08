# Developer Automation Operating Model

## Standard task lifecycle

1. **Intake** — identify the target repository, branch, objective, constraints and owner.
2. **Inspect** — read current architecture, dependencies, tests, permissions and deployment model before editing.
3. **Plan** — define the smallest reversible change and measurable acceptance criteria.
4. **Implement** — work on an isolated branch; preserve history and avoid unrelated refactors.
5. **Validate** — run format, static checks, unit tests and relevant integration tests. Record exact commands and outcomes.
6. **Review** — inspect the diff for correctness, security, accidental data exposure and compatibility.
7. **Release** — prepare a release/PR. Require explicit approval for production or irreversible operations.
8. **Observe** — verify deployed behaviour and record rollback instructions.

## Agent task contract

Every autonomous or delegated task must declare:
- objective and non-goals;
- repository and permitted paths;
- allowed tools and operations;
- prohibited operations;
- required inputs and data classification;
- acceptance criteria and validation commands;
- expected artifacts and evidence;
- escalation conditions;
- rollback strategy.

## Permission tiers

- **Read:** inspect source, issues, logs and documentation.
- **Branch write:** create branches and commit scoped changes.
- **PR preparation:** open/update pull requests and report evidence.
- **Privileged action:** production deployment, billing, destructive data changes, credential rotation or real-money execution. Always requires explicit owner approval.

## Reporting standard

Use four statuses: Verified, Implemented but unverified, Blocked, and Owner action required. Never describe a plan as completed or a scaffold as operational.
