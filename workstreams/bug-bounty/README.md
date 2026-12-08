# Authorized Bug Bounty Workstream

## Goal
Create a policy-driven assistant for legitimate security research on explicitly authorized assets.

## First deliverables
- Program-policy intake and scope record schema.
- Deny-by-default scope compiler and immutable allowlist.
- Passive-research workflow and controlled low-impact validation stages.
- Evidence redaction and finding deduplication.
- Human-reviewed report drafting and disclosure checklist.

## Acceptance
The runner refuses targets not present in an approved scope file, enforces conservative rate limits, logs all target interactions and has a stop switch. No autonomous exploitation or submission.
