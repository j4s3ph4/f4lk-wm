# Security Policy

## Supported Versions

Security fixes are applied to the latest development branch. Until a stable
release is published, development builds should be treated as experimental.

## Reporting a Vulnerability

Please do not publish exploitable vulnerabilities in public issues.
Use GitHub's private vulnerability reporting feature:
https://github.com/j4s3ph4/f4lk-wm/security/advisories/new

Include the affected commit/version, impact, reproduction steps, and any
suggested mitigation. Do not include secrets or personal data.

## Security Design Requirements

- Run the compositor as an unprivileged user; never set setuid/setgid.
- Do not add broad Linux capabilities or world-writable device permissions.
- Restrict Wayland sockets to the owning user's runtime directory.
- Do not expose compositor control interfaces over TCP by default.
- Treat all client metadata and protocol payloads as untrusted.
- Bound client-controlled dimensions, allocations, and resource usage.
- Never execute client-provided shell commands.
- Avoid logging client content, window titles, credentials, clipboard data,
  keystrokes, paths, or environment secrets.
- Default to no telemetry or remote reporting.
- Keep screen capture, input monitoring, and remote control disabled unless
  explicitly enabled and visibly indicated.
- Keep unsafe Rust forbidden in the portable core; review any backend FFI.
- Review dependencies, lockfile changes, CI permissions, and release artifacts.

See [docs/OPSEC.md](docs/OPSEC.md) for the detailed defensive baseline.
