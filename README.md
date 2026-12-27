# etcd driver for Tabularis

[![CI](https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/ci.yml/badge.svg)](https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/ci.yml)

**Development scaffold.** The Rust executable speaks Tabularis JSON-RPC over
stdio. It does not open a network connection or read keys yet. The first
milestone is a read-only etcd v3 client. See the [implementation plan](IMPLEMENTATION_PLAN.md)
for the proposed keyspace model, request syntax and acceptance tests.

## Try it locally

Install stable Rust with rustfmt and Clippy. From the repository root, run

```sh
cargo build --locked
cargo test --locked --all-targets
cargo run --locked --bin test_plugin
```

Enter one method name per line. Try `initialize`, `test_connection`,
`get_schemas` and `exit`. The harness uses the same dispatcher as the
plugin. To test the actual executable in a POSIX shell, run

```sh
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"settings":{}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"test_connection","params":{"params":{"host":"127.0.0.1","port":2379}}}' \
  | cargo run --locked --quiet --bin etcd-plugin
```

| Request | Expected result today |
| --- | --- |
| `initialize` | `null` |
| `test_connection`, `ping` | Invalid endpoint fields return `-32602`. A valid host and port reach the client placeholder and return `-32000`. |
| Keyspace discovery and reads | `-32000` until the client is wired in |
| Schemas, views, routines, triggers, foreign keys and indexes | Empty lists |
| Record writes | Read-only error `-32001` |
| Unknown or unsupported methods | `-32601` with `Method not found` |
| Notifications without an ID | No response |

With [just](https://github.com/casey/just) installed, `just dev-install` copies
the debug binary and `.tabularium` into the local Tabularis
`plugins/drivers/etcd/` directory, replacing those two files. Restart Tabularis
to check discovery. The connection test will return the scaffold error.

## Disposable etcd fixture

With Docker Compose v2 and Bash installed, run `./scripts/check-fixture.sh`
to start etcd, seed example keys, check them with `etcdctl` and tear down
the container. This tests the fixture independently of the driver.

To keep the fixture running, use `just fixture-up` and later `just fixture-down`.
The unauthenticated endpoint binds to `127.0.0.1:2379`. Use synthetic data only.
The seed writes four keys, including a binary value and a key outside `/demo/`.

## Development

- [Implementation plan](IMPLEMENTATION_PLAN.md)
- [Manual test plan](MANUAL_TEST_PLAN.md)
- [Contribution and release instructions](CONTRIBUTING.md)
- [Tabularis plugin protocol](https://github.com/TabularisDB/tabularis/blob/main/plugins/PLUGIN_GUIDE.md)

The project follows the [Trino plugin](https://github.com/TabularisDB/tabularis-trino-plugin)
layout and adapts its release archive checks. Licensed under [Apache-2.0](LICENSE).
