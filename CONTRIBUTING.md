# Contributing to Interleave

Start with the [experiment](README.md) and [model assumptions](docs/design.md). [Sprint 01](docs/sprint-01.md) lists the first planned changes. Coordinate larger public API or format changes in an issue before implementing them.

## Local checks

Use a stable Rust toolchain with rustfmt and Clippy. From the repository root run

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --locked --offline
cargo run --locked --offline -- demo
```

A direct `check rolling` intentionally exits 1. The CLI integration tests assert that behavior. Keep `Cargo.lock` checked in for the executable.

## Review checklist

- State the invariant and include the shortest concrete input you have.
- Pair each failing transition with passing homogeneous controls and a repair.
- Cover ties at event boundaries. Avoid wall-clock delays, external services and unordered iteration in the execution path.
- Add a regression test, document any changed CLI behavior and explain the limits of the result.
- Use synthetic fixtures. Remove private paths, credentials and production payloads from reports.

Keep a pull request focused on one observable behavior. Include the exact command a reviewer can run and its expected exit status.
