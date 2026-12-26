# Contributing

Describe the expected result and include the smallest input that reproduces a bug. Use synthetic fixtures for private data. Keep changes focused and include a regression test.

Run these commands with Rust from the repository root. CI checks Linux, Windows and macOS.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```
