# Contributing

## Setup

```bash
git clone <repo>
cd orbis-cli
cargo build
cargo test
```

Rust 1.75 or newer. No other system dependency is needed to build the CLI.

## Before you open a pull request

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs the same three commands on Linux, macOS, and Windows.

## What to change where

| Area | Files |
| --- | --- |
| CLI surface | `src/cli.rs`, `src/main.rs` |
| Commands | `src/commands/` |
| Toolchain manifest | `registry/registry.toml` |
| Project templates | `templates/` |
| SFO format | `src/sfo/` |
| Docs | `README.md`, `docs/` |

Adding a toolchain or a template is described in
[docs/registry.md](docs/registry.md).

## Rules

- Keep changes focused. One topic per pull request.
- No `unwrap()` on production paths. Tests may use it.
- Error messages must say what failed and what to run next.
- Docs, comments, and generated files are ASCII only.
- Never add Sony SDK files, firmware, keys, games, or anything that bypasses
  licensing. Toolchain entries must point at open-source releases.

## Tests

- Unit tests live next to the code in `#[cfg(test)] mod tests`.
- Integration tests are in `tests/cli.rs` and drive the real binary through
  `CARGO_BIN_EXE_orbis`.
- Tests that need a toolchain use a temporary `HOME` and a local archive, so
  they never touch the network.
