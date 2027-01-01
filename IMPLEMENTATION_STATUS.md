# etcd driver implementation status

**16 of 18 checklist items complete (89%).** This counts items equally, not engineering hours. Phase 1 plugin acceptance passed. The scoped explorer and authenticated reads are implemented. Desktop and stock Web acceptance remain open in milestone 4.

| Milestone | Complete | Repository evidence |
| --- | ---: | --- |
| 0. Scaffold | 4/4 | `.tabularium`, Rust stdio dispatch, explicit read-only errors, tests, seeded fixture, CI and five packaging targets are present. |
| 1. Connect and authenticate | 4/4 | Native client builds for all five targets. Live stdio checks passed for bounded concurrent probes, verified TLS, mTLS, password authentication and credential isolation. |
| 2. Explorer | 3/3 | Static `keys` metadata, snapshots and column batches. The host's quoted table browse query requires a configured prefix. |
| 3. Read and paginate | 4/4 | Shared classification and execution parser, scoped Range reads, pinned forward pagination, bounded binary encoding, deadlines and stdio cancellation. |
| 4. Release readiness | 1/3 | CI includes live stdio and secured fixture checks. Desktop acceptance, stock Web probe ordering and the full hosted Release run remain outstanding. |

## Phase 1 verification

- Passed on macOS ARM64: `just lint`, `just test` (20 tests), `just release` and manifest validation.
- Passed against etcd 3.6.18: `scripts/check-fixture.sh` confirmed working probes, bounded errors after shutdown and a healthy probe finishing ahead of a stalled endpoint. It also covered read pagination, compaction, binary values and response size limits.
- Passed against etcd 3.6.18: `scripts/check-secure-fixture.sh` verified 14 secured probes and four overlapping anonymous probes to a second independent endpoint. Bad CA, wrong host name, invalid login and missing client identity failed without exposing secrets. Restricted reads succeeded only inside the granted prefix. The enhanced fixture passed on the packaged macOS ARM64, macOS x64 (Rosetta) and Linux ARM64 binaries.
- [Hosted Release run on `1f1514f`](https://github.com/TabularisDB/tabularis-etcd-plugin/actions/runs/53163463917): Linux, macOS and Windows CI checks passed. Linux x64, Linux ARM64 and Windows x64 release jobs passed with `protoc` 29.3. Both macOS targets built and packaged locally with `protoc` 29.3 while the hosted macOS packaging jobs were queued. `scripts/verify-release-archives.py` passed on the three hosted ZIPs and two local ZIPs. No release was published.
- [Tabularis Web 0.38.0](reports/phase1-web/README.md) previously passed browsing and reads. Stock Web serializes concurrent probes; the [companion host patch](reports/p0-web/README.md) passed targeted browser retests. The stock 0.39.0 source still takes an exclusive lock around connection tests; it was not browser-retested here. Desktop GUI acceptance was not run.

## Recommended next checkpoint

Finish the hosted Release run, verify the desktop UI in a test profile, and coordinate the Web host concurrency patch upstream before release.
