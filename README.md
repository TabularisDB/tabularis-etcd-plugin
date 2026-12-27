<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/TabularisDB/tabularis/main/.github/assets/banner-dark.png" />
    <img src="https://raw.githubusercontent.com/TabularisDB/tabularis/main/.github/assets/banner-light.png" alt="Tabularis — the database client your AI agent can actually use" width="600" />
  </picture>

  <br/>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/TabularisDB/tabularis-etcd-plugin/main/assets/etcd-banner-dark.svg" />
    <img src="https://raw.githubusercontent.com/TabularisDB/tabularis-etcd-plugin/main/assets/etcd-banner-light.svg" alt="Native etcd driver" width="600" />
  </picture>
</div>

# tabularis-etcd-plugin

<p align="center">
  <a href="https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/ci.yml"><img src="https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/release.yml"><img src="https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/release.yml/badge.svg" alt="Release workflow" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=flat" alt="Apache License 2.0" /></a>
</p>

An [etcd](https://etcd.io/) driver plugin for [Tabularis](https://github.com/TabularisDB/tabularis),
the open-source database client.

> [!IMPORTANT]
> **Development scaffold.** You can install the driver locally, open its
> connection form and test the JSON-RPC interface. The driver cannot connect
> to etcd or read keys yet. The [implementation plan](IMPLEMENTATION_PLAN.md)
> covers the first read-only release.

**[Start here if you want to contribute](#start-here--contributing)** or
[try the local test harness](#try-the-rpc-harness).

## Table of Contents

- [Features](#features)
- [Screenshots](#screenshots)
- [Connection Configuration](#connection-configuration)
- [Installation](#installation)
  - [From the Tabularium registry](#from-the-tabularium-registry)
  - [Manual Installation](#manual-installation)
- [How It Works](#how-it-works)
- [Supported Operations](#supported-operations)
- [Building from Source](#building-from-source)
- [Development and Testing](#development-and-testing)
- [Start Here — Contributing](#start-here--contributing)
- [License](#license)

## Features

- **Driver discovery** — Tabularis lists etcd under **Key-value** and opens
  the connection form with port `2379` selected.
- **Read-only configuration** — The manifest disables table management and
  SQL import and export. The driver rejects record writes.
- **Interactive testing** — Send requests to the Rust dispatcher without a
  running cluster or a Tabularis installation.
- **Local etcd fixture** — Explore text, JSON and binary values in a disposable
  etcd 3.6.18 container with `etcdctl`.
- **Cross-platform builds** — The release workflow packages Linux x64 and
  ARM64, macOS x64 and ARM64, and Windows x64.

The first release will focus on authenticated connections, exact-key lookups
and paginated reads within a permitted prefix. See the
[implementation plan](IMPLEMENTATION_PLAN.md) for milestones and acceptance tests.

## Screenshots

After a local installation, search for **etcd** in **Add Connection**.

![Tabularis database picker showing the installed etcd driver under Key-value](https://raw.githubusercontent.com/TabularisDB/tabularis-etcd-plugin/main/assets/01-database-picker.png)

Select **Etcd** to open the connection form. This example uses the local fixture.

![etcd connection form with host 127.0.0.1, port 2379 and empty credentials](https://raw.githubusercontent.com/TabularisDB/tabularis-etcd-plugin/main/assets/02-connection-form.png)

## Connection Configuration

| Tabularis field | Local fixture | Current behavior |
| --- | --- | --- |
| Host | `127.0.0.1` | Required. The driver rejects a blank host. |
| Port | `2379` | Tabularis supplies the default. An explicit port must be an integer from 1 to 65535. |
| Username and password | Leave blank | The fixture runs without authentication. The driver does not use credentials yet. |
| Connect via | Direct | The fixture listens on the loopback interface. |

The manifest declares a single keyspace, so there is no database selector.
Connection-string import and TLS settings are disabled.

**Test Connection** returns an error explaining that the etcd client is still
under development, even when the fixture is running. Use the
[fixture check](#local-etcd-fixture) to verify the server independently.

## Installation

### From the Tabularium registry

The plugin has no published release yet. For development, clone this repository
and run `just dev-install` or follow the manual steps below.

### Manual Installation

1. [Build the release executable](#building-from-source).
2. Copy the executable and the hidden [`.tabularium`](.tabularium) manifest
   into the directory for your platform.

   | OS | Plugin directory |
   | --- | --- |
   | **Linux** | `~/.local/share/tabularis/plugins/drivers/etcd/` |
   | **macOS** | `~/Library/Application Support/tabularis/plugins/drivers/etcd/` |
   | **Windows** | `%APPDATA%\tabularis\plugins\drivers\etcd\` |

3. Restart Tabularis and search for **etcd** in **Add Connection**.

## How It Works

1. Tabularis reads the manifest and starts `etcd-plugin` as a child process.
2. The host writes one **JSON-RPC 2.0** request per line to standard input.
3. The [dispatcher](src/handlers/mod.rs) routes each request to a handler.
   The plugin writes one response per request ID to standard output.
   Notifications receive no reply.
4. The plugin exits when the host closes standard input.

The [connection handler](src/client.rs) validates the nested connection fields
locally. The [metadata](src/handlers/metadata.rs) and [query](src/handlers/query.rs)
handlers reserve the entry points for the future etcd v3 client.

## Supported Operations

| Request | Current result |
| --- | --- |
| `initialize` | Returns `null`. |
| `test_connection`, `ping` | Returns `-32602` for invalid fields or `-32000` when validation passes. |
| Database, table and column discovery | Returns `-32000` until the client is available. |
| `execute_query`, `count_query` | Returns `-32000`. No keys are read. |
| Schemas, views, routines, triggers, foreign keys and indexes | Returns empty lists. |
| `insert_record`, `update_record`, `delete_record` | Returns the read-only error `-32001`. |
| Unknown methods and unsupported DDL | Returns `-32601` (`Method not found`). |

## Building from Source

### Prerequisites

- [Stable Rust](https://rustup.rs/) with rustfmt and Clippy
- [just](https://just.systems/) for the optional command shortcuts
- Docker Compose v2 and Bash for the local fixture only

### Build and install locally

```sh
git clone https://github.com/TabularisDB/tabularis-etcd-plugin.git
cd tabularis-etcd-plugin
just dev-install
```

This builds the debug executable and replaces the binary and manifest in the
local [plugin directory](#manual-installation).

To build an optimized executable for manual installation, run

```sh
cargo build --locked --release --bin etcd-plugin
```

The output is `target/release/etcd-plugin` (`etcd-plugin.exe` on Windows).

## Development and Testing

Run the offline Rust checks from the repository root.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

### Try the RPC harness

```sh
cargo run --locked --bin test_plugin
```

Enter `initialize`, `test_connection`, `get_schemas` and `exit` on separate
lines. The harness shares the plugin's dispatcher. To exercise the executable
itself, send two requests from a POSIX shell.

```sh
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"settings":{}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"test_connection","params":{"params":{"host":"127.0.0.1","port":2379}}}' \
  | cargo run --locked --quiet --bin etcd-plugin
```

Expect a `null` result for request 1 and error `-32000` for request 2.

### Local etcd fixture

With port `2379` free, run the self-contained fixture check.

```sh
./scripts/check-fixture.sh
```

It starts etcd, seeds four synthetic keys, checks exact reads, prefix boundaries
and binary data with `etcdctl`, then removes the container. To inspect the keys
yourself, run these commands instead.

```sh
just fixture-up
docker compose -f fixture/docker-compose.yml exec -T etcd etcdctl get /demo/ --prefix --keys-only
just fixture-down
```

The prefix matches `/demo/app/name`, `/demo/app/config` and `/demo/binary`.
The key `/demo-other/outside` stays outside the result. Use synthetic data only.

## Start Here — Contributing

Choose a milestone in the [implementation plan](IMPLEMENTATION_PLAN.md).

| Area | Where to start | First check |
| --- | --- | --- |
| Connection | [Client](src/client.rs) and [models](src/models.rs) | Test a live round trip and a stopped server. |
| Explorer | [Metadata handler](src/handlers/metadata.rs) | List the virtual columns without reading values. |
| Key reads | [Query handler](src/handlers/query.rs) | Verify prefix boundaries against the fixture. |

Read the [contributor guide](CONTRIBUTING.md) for setup and release checks,
the [manual test plan](MANUAL_TEST_PLAN.md) for app verification and the
[Tabularis plugin guide](https://github.com/TabularisDB/tabularis/blob/main/plugins/PLUGIN_GUIDE.md)
for the RPC contract.

## License

This project is licensed under the [Apache License 2.0](LICENSE).
The layout and release archive checks follow the
[Trino plugin](https://github.com/TabularisDB/tabularis-trino-plugin).
The banner uses the [official etcd glyph](https://github.com/etcd-io/etcd/blob/v3.6.18/logos/etcd-glyph-color.svg).
