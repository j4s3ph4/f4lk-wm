# Security Policy

## Supported Versions

Security fixes are applied to the latest development branch.

## Reporting a Vulnerability

Please do not publish exploitable vulnerabilities in public issues.
Use GitHub's private vulnerability reporting feature:
https://github.com/j4s3ph4/f4lk-wm/security/advisories/new

Include the affected version, impact, reproduction steps, and any
suggested mitigation. Do not include secrets or personal data.

## Security Design

- The compositor must run as an unprivileged user.
- Never execute client-provided shell commands.
- Restrict Wayland socket permissions to the owning user.
- Validate client-controlled sizes and protocol inputs.
- Avoid logging client content, credentials, or environment secrets.
- Keep unsafe Rust forbidden unless a documented, reviewed exception
  becomes strictly necessary.
