# Contributing

Contributions to Mycelium Treaty are welcome. Bug reports, documentation
improvements and focused code changes help the project grow.

## Reporting issues

Use the issue templates to describe the problem or proposal. Include the
platform, version and steps to reproduce a bug where possible. Report
vulnerabilities privately using the [security policy](.github/SECURITY.md).

## Development

Install the pinned Rust toolchain through rustup and the native dependencies
listed in the [README](README.md). Create a branch for your change and run the
following checks from the repository root.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
```

Add tests for changes to simulation behavior. If an intentional model change
alters the deterministic fixture, verify the new behavior and explain the
updated hash in the pull request. Keep changes focused and describe their
purpose and verification in the pull request.

Use clear Conventional Commit messages such as `fix: preserve nutrient totals`.
All participation is subject to the [Code of Conduct](CODE_OF_CONDUCT.md).
