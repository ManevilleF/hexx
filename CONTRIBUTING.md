# Contributing to Hexx

Contributions are welcome! Open an issue to report a bug or discuss a feature,
or open a pull request against `main`.

## Pull request checklist

- Add unit tests for new code and fixes
- Update the documentation of changed APIs
- Add a `CHANGELOG.md` entry under `[Unreleased]`, in the relevant section,
  with the PR number (e.g. `(#123)`), prefixed with `(**BREAKING**)` when needed
- Make sure the checks below pass

## Checks

CI runs the following, run them locally before pushing:

```sh
cargo +nightly fmt --all
cargo clippy --all-features -- -D warnings
cargo clippy --no-default-features -- -D warnings
cargo clippy --all-features --examples -- -D warnings
cargo test --all-features
cargo rustdoc --all-features -- -D warnings
```

## README

The README section between the `cargo-rdme` markers is generated from the
`src/lib.rs` crate documentation with [`cargo-rdme`](https://github.com/orium/cargo-rdme).
Edit `src/lib.rs`, never that README section directly, then regenerate it:

```sh
cargo install cargo-rdme
cargo rdme install-rust-toolchain-for-intralinks # once, needed for intralinks
cargo rdme
```

CI fails if `cargo rdme --check` reports differences.

## License

Contributions are licensed under the project [Apache 2.0 License](./LICENSE).
