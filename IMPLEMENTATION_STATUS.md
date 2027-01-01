# etcd driver implementation status

**18 of 18 plugin checklist items complete.** The read-only driver passed desktop and Web verification with one documented upstream Web limitation. See the [Phase 4 report](reports/phase4/README.md) and [GitHub Releases](https://github.com/TabularisDB/tabularis-etcd-plugin/releases) for verification and publication status.

| Milestone | Complete | Repository evidence |
| --- | ---: | --- |
| 0. Scaffold | 4/4 | `.tabularium`, Rust stdio dispatch, explicit read-only errors, tests, seeded fixture, CI and five packaging targets are present. |
| 1. Connect and authenticate | 4/4 | Native client builds for all five targets. Live stdio checks passed for bounded concurrent probes, verified TLS, mTLS, password authentication and credential isolation. |
| 2. Explorer | 3/3 | Static `keys` metadata, snapshots and column batches. The host's quoted table browse query requires a configured prefix. |
| 3. Read and paginate | 4/4 | Shared classification and execution parser, scoped Range reads, pinned forward pagination, bounded binary encoding, deadlines and stdio cancellation. |
| 4. Release readiness | 3/3 | Linux desktop and stock Web 0.39.0 were tested. The manual hosted Release workflow and all five ZIP checks passed. Stock Web still serializes concurrent probes. |

## Phase 1 verification

- Passed on macOS ARM64: `just lint`, `just test` (20 tests), `just release` and manifest validation.
- Passed against etcd 3.6.18: `scripts/check-fixture.sh` confirmed working probes, bounded errors after shutdown and a healthy probe finishing ahead of a stalled endpoint. It also covered read pagination, compaction, binary values and response size limits.
- Passed against etcd 3.6.18: `scripts/check-secure-fixture.sh` verified 14 secured probes and four overlapping anonymous probes to a second independent endpoint. Bad CA, wrong host name, invalid login and missing client identity failed without exposing secrets. Restricted reads succeeded only inside the granted prefix. The enhanced fixture passed on the packaged macOS ARM64, macOS x64 (Rosetta) and Linux ARM64 binaries.
- [Hosted Release run on `1f1514f`](https://github.com/TabularisDB/tabularis-etcd-plugin/actions/runs/53163463917): all five builds and archive checks passed with `protoc` 29.3. The publish step was skipped. [CI on `e22331c`](https://github.com/TabularisDB/tabularis-etcd-plugin/actions/runs/53164894296) passed with the expanded two-endpoint fixture.

## Known host limitation

The first release ships with the [documented Web connection-check serialization](reports/phase4/README.md#known-upstream-limitation). The driver handles concurrent probes; removing the serialization requires an upstream change in Tabularis.
