# etcd driver implementation status

**15 of 18 checklist items complete (83%).** This counts items equally, not engineering hours. Authenticated reads and the scoped virtual explorer are implemented. [Phase 1 Web tests](reports/phase1-web/README.md) passed for browsing and reads; stock Web still serializes connection checks. Desktop acceptance is pending.

| Milestone | Complete | Repository evidence |
| --- | ---: | --- |
| 0. Scaffold | 4/4 | `.tabularium`, Rust stdio dispatch, explicit read-only errors, tests, seeded fixture, CI and five packaging targets are present. |
| 1. Connect and authenticate | 3/4 | Bounded concurrent probes, verified TLS, mTLS, password authentication and credential isolation passed. Web 0.38.0 needs the companion host patch for simultaneous tests. All release runners still need verification. |
| 2. Explorer | 3/3 | Static `keys` metadata, snapshots and column batches. The host's quoted table browse query requires a configured prefix. |
| 3. Read and paginate | 4/4 | Shared classification and execution parser, scoped Range reads, pinned forward pagination, bounded binary encoding, deadlines and stdio cancellation. |
| 4. Release readiness | 1/3 | CI includes live stdio and secured fixture checks. Desktop acceptance, concurrent Web probe ordering and final release verification remain outstanding. |

## Local verification

- Passed: `cargo test --locked`, Clippy and manifest validation. `scripts/check-fixture.sh` exercises the executable against etcd 3.6.18, including updates between pages, compaction, empty and binary values, and oversized replies.
- Passed: `scripts/check-secure-fixture.sh` against etcd 3.6.18. Verified the reader role with `etcdctl` and ran 14 plugin checks covering TLS, credentials, CA and name validation, and mTLS. Both TLS and mTLS also passed plugin reads inside the role's prefix and denied reads outside it.
- Passed: `scripts/check-connection.py` against a native etcd 3.6.18 server on macOS ARM64, port 32379. Both checks succeeded while running and failed after shutdown.
- Passed: `just release` on macOS ARM64 and `scripts/validate_manifest.py` in an isolated Python environment.
- Tested [Tabularis Web 0.38.0 in Docker](reports/p0-web/README.md), Linux ARM64 Rust tests and an isolated Compose fixture. The local host build with the companion patch passed all 11 targeted browser retests. A healthy mTLS request completed in 64 ms while another request stalled.
- Not verified: desktop behavior, remote CI results or the five release ZIPs.

## Recommended next checkpoint

Verify desktop behavior and all five release builds, and coordinate the companion host patch upstream. Repeat the explorer and query editor checks on desktop before release.
