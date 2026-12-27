# Contributing

Start with the [implementation plan](IMPLEMENTATION_PLAN.md). Keep a change
focused on one observable behavior. Describe how to reproduce it with synthetic
keys and values. Never attach credentials, actual keyspaces or certificate files.

## Local checks

Use stable Rust, Python 3.11+ in a virtual environment and Docker Compose v2.
Use Bash for the fixture scripts.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release --bin etcd-plugin
python3 -m pip install -r scripts/requirements.txt
python3 scripts/validate_manifest.py
./scripts/check-fixture.sh
```

With cargo-audit installed, run `cargo audit` to reproduce the dependency check.

Keep stdout reserved for JSON-RPC responses. Route methods in
`src/handlers/mod.rs` and keep protocol parsing separate from client code.
Return a JSON-RPC error for failures. A successful response to `ping` or
`test_connection` tells the host the connection is healthy. Enable each
manifest capability only alongside its implementation and tests.

The [driver schema](https://registry.tabularis.dev/manifest.schema.json?kind=driver)
is checked into `schemas/` for offline validation. Review schema diffs before
refreshing the snapshot. See the [host guide](https://github.com/TabularisDB/tabularis/blob/main/plugins/PLUGIN_GUIDE.md)
for compatibility requirements.

## Release procedure

1. Review the [manual checks](MANUAL_TEST_PLAN.md). Align `Cargo.toml`,
   `Cargo.lock` and `.tabularium`. Check the proposed tag locally with
   `python3 scripts/validate_manifest.py v0.1.0`, substituting the intended version.
2. Run **Release** manually from the intended commit to test packaging
   without publishing. CI runs first. The workflow verifies executable formats
   and CPU targets for Linux and macOS x64/arm64 and Windows x64.
3. When ready to publish, push the matching `vX.Y.Z` tag. The tag workflow
   publishes all five ZIPs, SHA256SUMS.txt and the standalone manifest to
   GitHub Releases. Registry submission is a separate step.
