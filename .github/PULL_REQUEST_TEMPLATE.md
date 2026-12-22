## Summary
Describe the change and its motivation.

## Validation
- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test --all-targets`
- [ ] Android lint/build when Android code changes
- [ ] Niri / Flatpak checks when packaging or compositor files change

## Security and compatibility
- [ ] No secrets, signing keys, tokens, personal data, or generated user files committed.
- [ ] Permissions and network behavior are unchanged or explained.
- [ ] Installation changes preserve the existing desktop and include rollback instructions.
- [ ] User-facing documentation is updated.
