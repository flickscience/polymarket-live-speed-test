# Repository Automation Policy

- All autonomous edits happen on isolated branches.
- Agents receive only the repository/path permissions needed for the task.
- Untrusted code is executed in an isolated sandbox without secrets.
- Pull requests must include purpose, scope, test evidence, risks and rollback.
- CI tokens use least privilege and read-only permissions by default.
- Workflows triggered by untrusted pull requests must not receive deployment secrets.
- Pin third-party actions to reviewed immutable references before production use.
- Secret scanning, dependency checks and static analysis run before release.
- Failed checks block promotion; no silent bypass.
- Human approval is required for production deploys, paid resources, destructive migrations, credentials and real-money operations.
