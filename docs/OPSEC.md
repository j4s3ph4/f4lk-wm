# f4lk-wm OPSEC and privacy baseline

## Scope and honest guarantees

This document defines defensive defaults for a local desktop compositor. It is
not an anonymity system and cannot prevent a privileged host administrator,
malicious kernel, compromised application, network observer, or physical
attacker from learning information. A desktop theme is not a security control.

## Runtime identity and privilege

- Run the compositor as the logged-in, unprivileged desktop user.
- Never run the compositor as root and never set setuid/setgid bits.
- Do not add broad capabilities to the executable.
- Keep device access under the active seat/session manager (for example,
  logind/seatd); do not create world-writable DRM or input device nodes.
- Keep the Wayland socket inside the user's runtime directory with restrictive
  ownership and permissions. The backend checks that `XDG_RUNTIME_DIR` is an
  absolute normalized non-symlink directory owned by the effective user with
  private `0700` permissions, and refuses to start if the check fails.
- Apply a restrictive `077` process umask before creating the Wayland socket
  and its lock file so they are not exposed to other local users by default.
- Do not expose compositor control sockets or debug endpoints on TCP.

## Client and protocol boundaries

- Treat all client metadata, titles, app IDs, sizes, and protocol payloads as
  untrusted input.
- Bound allocations, dimensions, message sizes, and per-client resources.
- Avoid shell execution. If launching an application is implemented, use a
  fixed executable plus structured arguments; never pass client strings to a
  shell.
- Keep XWayland isolated to its required sockets and lifecycle. Do not assume
  X11 clients receive Wayland's security properties.
- Do not expose privileged compositor operations to ordinary clients.
- Validate surface and window lifecycle transitions before mutating core state.

## Logging and telemetry

- Default to no telemetry and no remote reporting.
- Never log passwords, tokens, clipboard contents, keystrokes, window titles,
  document paths, full command lines, environment variables, or client buffers.
- Prefer coarse event codes and error categories over client-provided strings.
- Keep debug logging opt-in, visibly documented, and disabled in release builds.
- Do not write session data to persistent storage unless the user explicitly
  enables a feature that requires it.

## Configuration and secrets

- Store configuration in the user's config directory with user-only permissions.
- Do not store credentials in f4lk-wm configuration.
- Parse configuration as data; do not evaluate it as code or shell.
- Reject unknown security-sensitive options and invalid values.
- Avoid leaking secrets through crash reports, panic messages, or diagnostics.

## Build and supply-chain hygiene

- Keep `unsafe_code = "forbid"` in the portable core.
- Keep `unwrap_used` and `expect_used` denied in Clippy.
- Pin or constrain dependencies deliberately; review lockfile changes.
- Run formatting, tests, Clippy, and dependency/security audits in CI.
- Build release artifacts in a clean, reproducible environment where practical.
- Sign release artifacts and publish checksums; keep signing keys offline and
  never commit private keys or tokens.
- Review GitHub Actions permissions and use least-privilege workflow tokens.

## User-facing privacy controls (implementation requirements)

- Provide a one-action "quiet mode" that hides optional status text and
  notifications without pretending to hide the machine from the OS.
- Make clipboard clearing opt-in and time-bounded; never silently rewrite it.
- Keep screen capture, input monitoring, and remote-control features disabled
  unless explicitly requested and clearly indicated.
- Provide a visible indicator whenever screen capture or remote control is active.
- Do not add covert persistence, stealth execution, process hiding, or evasion.

## Release checklist

- [ ] Compositor runs without root or elevated capabilities.
- [ ] Runtime socket permissions are checked.
- [ ] No network listener or telemetry is enabled by default.
- [ ] Logs contain no client content or secrets.
- [ ] Client-controlled values are bounded and validated.
- [ ] XWayland permissions and lifecycle are tested.
- [ ] CI checks formatting, tests, Clippy, and dependency advisories.
- [ ] Release artifacts have published checksums and verified signatures.
