# etcd v3 driver implementation plan

## First usable release

A user can connect to an etcd endpoint, inspect a permitted key prefix and read
one value without granting write access. Every operation must have a deadline
and a bounded response. Keep SQL import/export, DDL, editing, watches, lease
management, cluster administration and arbitrary RPC forwarding out of scope.

The reference fixture runs etcd 3.6.18. Other versions need separate coverage.
The [etcd API](https://etcd.io/docs/v3.6/learning/api/) defines the byte ranges,
revision semantics and metadata used below. Follow the
[Tabularis RPC contract](https://github.com/TabularisDB/tabularis/blob/main/plugins/PLUGIN_GUIDE.md)
for requests and results.

## 0. Scaffold — complete

- [x] Add a single-database, read-only key-value manifest and a Rust stdio process.
- [x] Route initialization, connection checks, discovery and queries. Reject
      unavailable operations explicitly and ignore notifications without replying.
- [x] Cover malformed input, unsupported methods, credential redaction and EOF.
- [x] Provide a seeded Compose fixture, CI checks and five release targets.

## 1. Connect and authenticate — plugin complete

- [x] In `src/client.rs` and `src/models.rs`, add a locked native etcd v3 gRPC
      client with bounded connect and request deadlines. Verify that the TLS
      and protobuf dependencies build for all five release targets. See the
      [build and fixture results](IMPLEMENTATION_STATUS.md#phase-1-verification).
- [x] Resolve host, port (default 2379), IPv6, CA and optional client certificate
      and key from each request. Require verified TLS for credentials. Keep
      plaintext limited to explicitly configured local development.
- [x] Implement `test_connection` and `ping` with a real non-mutating round trip
      supported by the intended role. Avoid cluster-admin permissions and
      keyspace-wide reads. Distinguish transport, TLS, authentication and
      authorization failures without echoing credentials, key data or tokens.
- [x] Isolate connections and authentication state across requests. Enable
      `supports_ssl` only after the relevant host fields work end to end.

**Acceptance passed over stdio** — The plugin connects to live etcd and fails
when it stops. The fixtures cover bad CA, invalid credentials, a restricted user
and concurrent probes to two independent endpoints. A stalled probe times out
without blocking a healthy request. Stock Tabularis Web serializes probes in
the host; see the [Web report and companion patch](reports/p0-web/README.md).
Desktop UI and hosted Release verification are recorded in the
[Phase 4 report](reports/phase4/README.md).

## 2. Define the explorer model

- [x] Expose one implicit database and a virtual `keys` table in
      `src/handlers/metadata.rs`. Return static columns for key, value,
      create_revision, mod_revision, version and lease. No prefix scan on connect.
- [x] Define how the user selects a permitted prefix before browsing. Restrict
      each read to that prefix. An absent scope must never trigger a full scan.
- [x] Implement `get_tables`, `get_columns`, snapshot and batch metadata
      consistently. Check what the installed host sends when opening a table.
      If it generates SQL, implement only the exact bounded browse pattern or
      use a native workspace. Keep general SQL features disabled.

**Acceptance** — The explorer opens without reading values. A role restricted to
`/demo/` can inspect that scope and cannot retrieve `/demo-other/outside`.
A denied request displays an error instead of an empty successful result.

## 3. Read keys and page through prefixes

- [x] In `src/handlers/query.rs`, propose a strict grammar for
      `GET "/demo/app/name"` and `PREFIX "/demo/"`. Parse quoted literals once.
      Reject empty prefixes, writes, trailing statements and unknown options
      before contacting etcd. Use the same parser for `classify_query` and
      execution, then enable `query_classification` with contract tests.
- [x] Map reads to [KV Range](https://etcd.io/docs/v3.6/learning/api/#range).
      Use bytewise prefix bounds, ascending key order and a hard page limit.
      Pin the first response revision, resume after the last key and retain
      the original upper bound. Scope cursors to connection, prefix and page
      size. Expire them on cancellation, compaction or a new search.
- [x] Return Tabularis rows with accurate `pagination.has_more`. Bound total
      response bytes, distinguish missing keys from empty values, preserve
      non-UTF-8 data with an explicit encoding and keep 64-bit IDs lossless.
- [x] Keep cancellation off the blocked request path. Release resources on
      notification, deadline or EOF. Never emit a second reply.

**Acceptance** — Compare with `etcdctl` for text, JSON, empty and binary data.
Test adjacent prefixes, a trailing 0xff byte, one-row pages, concurrent updates,
compaction, oversized values and cancellation. Verify no duplicate or skipped
keys at a fixed revision and no mutation for any accepted command.

## 4. Release readiness — verification complete

- [x] Extend the fixture CI job to drive the actual executable through stdio
      and check TLS and scoped permissions. Keep isolated offline tests fast.
- [x] Run the [manual test plan](MANUAL_TEST_PLAN.md) on desktop and web.
      Record versions, architectures, results and the stock Web concurrency
      exception in the [release verification report](reports/phase4/README.md).
- [x] Update the README, review manifest capabilities and compare the bundled
      registry schema with the live schema. Verify Cargo and manifest versions,
      run the Release workflow manually and check all five ZIPs. Tagging and
      publishing are separate release actions.

Evaluate writes separately after read-only release feedback. Any write proposal
must cover revision conflicts, RBAC, lease preservation and explicit confirmation
of destructive actions.
