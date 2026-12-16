# Debugging f4lk-wm

## Build

The normal build has no diagnostic subscriber and emits no tracing stream.

```sh
cargo build
cargo build --features debug-logging
```

## Run

```sh
cargo run --features debug-logging -- --debug
F4LK_LOG=debug cargo run --features debug-logging -- --debug
F4LK_LOG=f4lk_wm=trace cargo run --features debug-logging -- --debug
```

The current executable is still a layout-engine demonstration; this switch
initializes structured logging but does not start a compositor session.

## Privacy

Diagnostics go to stderr. Use coarse event names and error categories only.
Never log client titles, document paths, clipboard contents, keystrokes,
credentials, environment variables, complete command lines, or client buffers.
Do not enable verbose logging on shared systems unless the output is reviewed.
Debug logging is opt-in at compile time and run time; release builds do not
enable it by default.

## Useful checks

```sh
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo check --features debug-logging
```
