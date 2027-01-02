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
  <a href="https://github.com/TabularisDB/tabularis-etcd-plugin/releases/latest"><img src="https://img.shields.io/github/v/release/TabularisDB/tabularis-etcd-plugin?style=plastic&amp;label=release&amp;color=blue" alt="Latest release" /></a>
  <a href="https://github.com/TabularisDB/tabularis-etcd-plugin/releases"><img src="https://img.shields.io/github/downloads/TabularisDB/tabularis-etcd-plugin/total?style=plastic&amp;label=downloads&amp;color=green" alt="Total GitHub release downloads" /></a>
  <a href="https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/ci.yml"><img src="https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/release.yml"><img src="https://github.com/TabularisDB/tabularis-etcd-plugin/actions/workflows/release.yml/badge.svg" alt="Release workflow" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=flat" alt="Apache License 2.0" /></a>
</p>

An [etcd](https://etcd.io/) driver plugin for [Tabularis](https://github.com/TabularisDB/tabularis),
the open-source database client.

> [!IMPORTANT]
> **Read-only driver.** Native etcd v3 supports verified TLS, client
> certificates, password authentication and scoped key reads. See the
> [release verification report](reports/phase4/README.md) for tested hosts and
> the known Web concurrency limitation.

**[Start here if you want to contribute](#start-here--contributing)** or
[try the local test harness](#try-the-rpc-harness).

## Table of Contents

- [Features](#features)
- [Downloads](#downloads)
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

The driver supports authenticated connections, exact-key lookups
and paginated reads within a permitted prefix. See the
[implementation plan](IMPLEMENTATION_PLAN.md) for milestones and acceptance tests.

## Downloads

Install from [Tabularium](https://registry.tabularis.dev/plugins/etcd), or download a ZIP for [manual installation](#manual-installation):

| Platform | Architecture | Latest ZIP |
| --- | --- | --- |
| macOS | Apple silicon (ARM64) | [Download](https://github.com/TabularisDB/tabularis-etcd-plugin/releases/latest/download/etcd-plugin-darwin-arm64.zip) |
| macOS | Intel (x64) | [Download](https://github.com/TabularisDB/tabularis-etcd-plugin/releases/latest/download/etcd-plugin-darwin-x64.zip) |
| Linux | ARM64 | [Download](https://github.com/TabularisDB/tabularis-etcd-plugin/releases/latest/download/etcd-plugin-linux-arm64.zip) |
| Linux | x64 | [Download](https://github.com/TabularisDB/tabularis-etcd-plugin/releases/latest/download/etcd-plugin-linux-x64.zip) |
| Windows | x64 | [Download](https://github.com/TabularisDB/tabularis-etcd-plugin/releases/latest/download/etcd-plugin-win-x64.zip) |

[SHA-256 checksums](https://github.com/TabularisDB/tabularis-etcd-plugin/releases/latest/download/SHA256SUMS.txt) · [Release history](https://github.com/TabularisDB/tabularis-etcd-plugin/releases) · [Tabularium download statistics](https://registry.tabularis.dev/api/plugins/etcd/downloads)

## Screenshots

These screenshots show Tabularis Desktop 0.39.0 with the etcd 3.6.18 test fixture and synthetic keys.

**Find etcd under Key-value** in the Add Connection dialog.

![Tabularis Desktop database picker with etcd installed under Key-value](https://raw.githubusercontent.com/TabularisDB/tabularis-etcd-plugin/main/assets/desktop/picker.png)

**Verify a mutual TLS connection** from the SSL tab.

![Desktop etcd connection form showing a successful mutual TLS connection](https://raw.githubusercontent.com/TabularisDB/tabularis-etcd-plugin/main/assets/desktop/mtls.png)

**Browse the scoped `keys` table** or run a read in the console.

![Scoped etcd keys table showing text, JSON and a binary value](https://raw.githubusercontent.com/TabularisDB/tabularis-etcd-plugin/main/assets/desktop/keys.png)

![Desktop console showing an etcd GET result](https://raw.githubusercontent.com/TabularisDB/tabularis-etcd-plugin/main/assets/desktop/get.png)

## Connection Configuration

| Tabularis field | Local fixture | Current behavior |
| --- | --- | --- |
| Host | `127.0.0.1` | DNS name, IPv4 or IPv6 address without a scheme or port. |
| Port | `2379` | Tabularis supplies the default. An explicit port must be an integer from 1 to 65535. |
| Username and password | Leave blank | Supply both or neither. Requires verified TLS. |
| SSL mode | `disabled` | Select `verify_identity` for secured servers. |
| CA certificate | Leave blank | Optional path to a PEM trust bundle instead of bundled WebPKI roots. |
| Client certificate and key | Leave blank | For mTLS, provide a PEM certificate chain and matching unencrypted PEM key. |
| Connect via | Direct | The fixture listens on the loopback interface. |

The manifest declares a single keyspace, so there is no database selector.
Connection-string import is disabled. Missing, null or blank SSL mode means
verified TLS, matching the form's **Required** default. The driver always
checks the certificate chain and host name or IP for `required`,
`verify_ca`, `verify_identity` and their `require`, `verify-ca`, `verify-full`
and `verify-identity` aliases. There is no plaintext fallback. Use paths on
the plugin machine for `ssl_ca`, `ssl_cert` and `ssl_key` (1 MiB per file).

For local development only, explicitly select `disabled` or `disable` for an
anonymous loopback endpoint. Plaintext `localhost` maps to `127.0.0.1`.
The driver ignores hidden certificate paths retained by the form in this mode
without opening those files. It still rejects usernames, passwords and remote hosts.

## Installation

### From the Tabularium registry

If etcd is available in your Tabularium catalogue, select it under **Key-value**.
Otherwise, use a [GitHub release](https://github.com/TabularisDB/tabularis-etcd-plugin/releases)
or build from source using the manual steps below.

### Manual Installation

1. Download and extract the ZIP for your OS and CPU from
   [GitHub Releases](https://github.com/TabularisDB/tabularis-etcd-plugin/releases),
   or [build the release executable](#building-from-source).
2. Copy the executable and the hidden [`.tabularium`](.tabularium) manifest
   into the directory below. On Linux and macOS, make sure the executable is
   marked executable (`chmod +x etcd-plugin`).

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
   Up to 16 requests run concurrently. The plugin writes one response per
   request ID in completion order. Match responses by ID, not line position.
   Notifications receive no reply.
4. The plugin exits when the host closes standard input.

The [connection handler](src/client.rs) creates a fresh native gRPC client for
one etcd `Maintenance/Status` request without reading keys. Each check has a
five-second overall deadline. A successful check does not establish read access.
Stock Tabularis Web 0.38.0 and 0.39.0 serialize connection tests before
sending them to the plugin. A healthy check in another tab can therefore wait
behind a stalled one. See the [0.39.0 retest](reports/phase4/README.md#known-upstream-limitation)
and the [host patch tested on 0.38.0](reports/p0-web/README.md).

## Supported Operations

| Request | Current result |
| --- | --- |
| `initialize` | Returns `null`. |
| `test_connection`, `ping` | On success, `{"success":true}` and `null` respectively. Errors: `-32602` for invalid parameters or `-32000` for unsupported settings or failed checks. |
| Database, table, column, snapshot and batch discovery | Static `etcd` database and `keys` table. No keyspace reads. |
| `execute_query`, `execute_read_only_query` | Exact-key or scoped prefix reads. |
| `classify_query` | `select` for supported reads, `unknown` otherwise. |
| `cancel` notification | Cancels an active request by `params.id`; no notification reply. |
| Schemas, views, routines, triggers, foreign keys and indexes | Returns empty lists. |
| `insert_record`, `update_record`, `delete_record` | Returns the read-only error `-32001`. |
| Unknown methods and unsupported DDL | Returns `-32601` (`Method not found`). |

### Reading keys

Run one command at a time in the query editor. Use uppercase commands and one
nonempty JSON string, with no semicolon or additional options:

```text
GET "/demo/app/name"
```

```text
PREFIX "/demo/"
```

To browse the `keys` table, set **Browse prefix** in the plugin settings to
`/demo/` (`initialize.params.settings.prefix`). This setting applies to **all
connections** and also restricts explicit commands. Without it, only explicit
`GET` and `PREFIX` reads are allowed. The only SQL form accepted is the host's
`SELECT * FROM "keys"` with an optional positive `LIMIT` as a page cap.
Use etcd roles to enforce permissions; a plugin setting is not an access control.

Rows contain `key`, `value`, `create_revision`, `mod_revision`, `version` and
`lease`. Metadata integers are decimal strings. UTF-8 is returned as text,
including JSON and the empty string. Invalid UTF-8 is returned as an object,
e.g. `{"encoding":"base64","data":"AP8B"}`. A missing key returns zero rows.

- Use `page: 1` and a positive `limit` (default 100, capped at 500). While
  `pagination.has_more` is true, request the next page with the same connection,
  session, prefix and page size. Pages follow ascending byte order at the first
  page's revision. Starting a new search replaces the previous cursor for that
  connection and session. Restart at page 1 after cancellation, compaction,
  expiry (two minutes), eviction (64 searches) or a plugin restart.
- Each read has a five-second deadline. The driver accepts 128 KiB per input
  line, 16 KiB per key and 2 MiB each for the gRPC response and encoded result.
  An oversized page returns an error rather than silently skipping rows.
  At 16 active network requests, additional ones fail immediately so cancellation
  remains available. Closing stdin gives outstanding reads one second to finish.

## Building from Source

### Prerequisites

- [Stable Rust](https://rustup.rs/) with rustfmt and Clippy
- [just](https://just.systems/) for the optional command shortcuts
- Protocol Buffers compiler (`protoc`, CI uses 29.3) on `PATH` and a C toolchain for `ring`
- Docker Compose v2, Bash and Python 3 for the local fixture only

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

Run just the [P0 connection tests](tests/connection.rs) with:

```sh
cargo test --locked --test connection
```

These tests use disposable loopback sockets, not Docker or a running etcd
server. They check input validation, credential redaction, TLS defaults,
request isolation and timeout recovery. Use the [secured fixture](#secured-connection-checks)
for real password authentication and certificate verification.

### Try the RPC harness

```sh
cargo run --locked --bin test_plugin
```

Enter `initialize`, `test_connection`, `get_schemas` and `exit` on separate
lines. The harness shares the plugin's dispatcher. To exercise the executable
itself, send two requests from a POSIX shell.

```sh
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"settings":{}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"test_connection","params":{"params":{"host":"127.0.0.1","port":2379,"ssl_mode":"disable"}}}' \
  | cargo run --locked --quiet --bin etcd-plugin
```

Expect `null` for request 1 and `{"success":true}` for request 2 with the
fixture running (`just fixture-up`), or `-32000` with it stopped.

### Local etcd fixture

With port `2379` free, run the self-contained fixture check.

```sh
./scripts/check-fixture.sh
```

It builds the plugin, checks `test_connection` and `ping` over stdio with etcd
running and stopped, and verifies four seeded keys with `etcdctl` before cleanup. To inspect the keys
yourself, run these commands instead.

```sh
just fixture-up
docker compose -f fixture/docker-compose.yml exec -T etcd etcdctl get /demo/ --prefix --keys-only
just fixture-down
```

The prefix matches `/demo/app/name`, `/demo/app/config` and `/demo/binary`.
The key `/demo-other/outside` stays outside the result. Use synthetic data only.

### Secured connection checks

With `etcd` and `etcdctl` 3.6.18, OpenSSL 3+, and Python 3 on `PATH`, run:

```sh
just build
./scripts/check-secure-fixture.sh
```

The script uses loopback ports 32379–32382 and temporary data directories.
It generates test certificates, grants a reader access only to `/demo/`, checks
that scope with `etcdctl`, and exercises TLS, passwords and mTLS over plugin stdio.
It runs anonymous probes against a second endpoint concurrently to verify
connection isolation, then removes the temporary credentials and data.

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
