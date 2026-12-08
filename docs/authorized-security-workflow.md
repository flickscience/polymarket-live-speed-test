# Authorized Security Research Workflow

## Purpose

Provide a controlled workflow for legitimate bug bounty and security research. The workflow is designed for assets explicitly included in a program's current written scope or assets owned by the operator.

## Mandatory intake gate

Before any target interaction, capture:
- program name and official policy URL;
- exact in-scope domains, IP ranges, apps and API hosts;
- explicit out-of-scope assets and prohibited test classes;
- allowed automation, request rate and testing windows;
- authentication and test-account rules;
- disclosure channel and evidence requirements;
- date checked and a copy/reference of the policy version.

If scope is ambiguous, expired, or does not explicitly permit the proposed activity, stop at public documentation review and ask for clarification. Never infer authorization from a domain name, public accessibility, or a bounty listing alone.

## Workflow stages

1. **Policy analysis:** human-reviewed extraction of scope, exclusions and rules.
2. **Scope compiler:** produce a strict allowlist; deny by default; reject wildcards unless the program explicitly authorizes them.
3. **Passive discovery:** use public sources and program-approved sources only.
4. **Safe validation:** only approved, low-impact checks with conservative rate limits and a kill switch.
5. **Manual verification:** a researcher validates every finding; do not rely on scanner severity alone.
6. **Evidence:** minimal reproducible evidence, redacted secrets and personal data, timestamps and affected asset.
7. **Report drafting:** impact, prerequisites, reproduction at a safe level, evidence, remediation suggestions.
8. **Disclosure:** submit only through the program's official channel and respect its policy.

## Agent permission model

- Research agent: read policy and public references; cannot initiate target traffic.
- Scope agent: creates candidate allowlist; human must approve it.
- Scanner runner: can only read an approved, immutable scope file and enforce rate limits.
- Verification agent: analyses captured results; no exploit chaining or destructive actions.
- Reporting agent: drafts reports; human submits them.

## Hard prohibitions

No testing outside written scope. No denial-of-service, spam, phishing, social engineering, credential stuffing, persistence, destructive actions, data exfiltration, access to other users' data, evasion of platform controls, or bypassing program restrictions. No autonomous exploitation. Stop immediately on instability, sensitive data exposure, or unexpected impact.

## Stop conditions

Stop on any out-of-scope redirect, unresolved DNS/IP ownership, ambiguous scope, rate-limit response, service degradation, unexpected access to sensitive data, or program policy conflict. Preserve only the minimum evidence needed and notify the owner.

## Safety note

This repository provides workflow design, not authorization. Each program's current policy controls what is permitted.
