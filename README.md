# AI Development & Automation

Reusable engineering automation for the FlickScience AI ecosystem.

This repository owns developer-facing automation: repository checks, agent workflow specifications, safe code-change patterns, test orchestration, release readiness and deployment guardrails. It is designed to work across multiple project repositories without coupling their runtime code.

## Responsibilities

- Standardised repository intake and technical assessment.
- Agent task specifications with explicit scope, tools, permissions and acceptance tests.
- CI validation and reusable workflow building blocks.
- Change review, test evidence, release checklists and rollback planning.
- Human approval gates for consequential actions.

## Initial structure

- `docs/operating-model.md` — automation lifecycle and operating rules.
- `templates/agent-task.md` — reusable agent task contract.
- `templates/repository-onboarding.md` — onboarding checklist for each project.
- `scripts/validate-templates.mjs` — local validation.
- `.github/workflows/ci.yml` — pull-request and branch validation.

## Run checks

Requires Node.js 20+.

```bash
npm run validate
```

## Safety boundary

Automation must not bypass authentication, authorization, platform controls, rate limits or terms. Never expose secrets in logs or source. Do not execute production deployments, paid activations, destructive migrations or real-money actions without explicit owner approval.

This repository is public. Keep private source code, credentials, internal endpoints and personal or customer data out of commits.
