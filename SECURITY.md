# Security Policy

## Supported versions
Security fixes are applied to the current development branch. Alpha builds are experimental and are not recommended for security-critical deployments.

## Reporting a vulnerability
Do not publish exploit details, credentials, personal data, or weaponized proof-of-concept code in public issues. Use GitHub's **Report a vulnerability** private reporting feature for this repository. Include affected commit/version, impact, reproduction conditions, and a safe mitigation if known.

## Project security principles
- No telemetry or analytics by default.
- Never commit credentials, Android signing keys, tokens, private configuration, or user data.
- Keep compositor and launcher permissions minimal.
- Validate external input and fail closed on security-sensitive errors.
- Treat Niri and other upstream dependencies as pinned, reviewed third-party code.
- Do not run installation scripts as root unless explicitly required and documented.
- Preserve a recovery path before changing desktop-session configuration.

## Disclosure
Allow maintainers reasonable time to investigate and prepare a fix before public disclosure. Coordinate disclosure through the private GitHub vulnerability report.
