# etcd driver implementation status

Reviewed the working tree after TLS and authentication changes (base `a97be2c`) against `IMPLEMENTATION_PLAN.md` and `MANUAL_TEST_PLAN.md`.

**8 of 18 checklist items complete (44%).** This counts items equally, not engineering hours. Authenticated connection checks work; prefix browsing and key reads are not ready.

| Milestone | Complete | Repository evidence |
| --- | ---: | --- |
| 0. Scaffold | 4/4 | `.tabularium`, Rust stdio dispatch, explicit read-only errors, tests, seeded fixture, CI and five packaging targets are present. |
| 1. Connect and authenticate | 3/4 | Bounded concurrent probes, verified TLS, mTLS, password authentication and credential isolation passed. Web 0.38.0 needs the companion host patch for simultaneous tests. All release runners still need verification. |
| 2. Explorer | 0/3 | `src/handlers/metadata.rs` returns `UNAVAILABLE`. No virtual `keys` table, columns, prefix enforcement or verified host browse behavior. |
| 3. Read and paginate | 0/4 | `src/handlers/query.rs` returns `UNAVAILABLE`. No GET/PREFIX parser, classification, Range reads, revision-pinned paging, bounded row encoding or cancellation. |
| 4. Release readiness | 1/3 | CI includes live stdio and secured fixture checks. Full desktop/web acceptance and final release verification remain outstanding. |

## Local verification

- Passed: `just lint`, `just test` (1 unit, 9 connection, 3 RPC and 3 stdio tests). Run the P0 connection suite independently with `cargo test --locked --test connection`.
- Passed: `scripts/check-secure-fixture.sh` against etcd 3.6.18. Verified the reader role with `etcdctl` and ran 14 plugin checks covering TLS, credentials, CA and name validation, and mTLS.
- Passed: `scripts/check-connection.py` against a native etcd 3.6.18 server on macOS ARM64, port 32379. Both checks succeeded while running and failed after shutdown.
- Passed: `just release` on macOS ARM64 and `scripts/validate_manifest.py` in an isolated Python environment.
- Tested [Tabularis Web 0.38.0 in Docker](reports/p0-web/README.md), Linux ARM64 Rust tests and an isolated Compose fixture. The local host build with the companion patch passed all 11 targeted browser retests. A healthy mTLS request completed in 64 ms while another request stalled.
- Not verified: desktop behavior, remote CI results or the five release ZIPs.

## Recommended next checkpoint

Verify desktop behavior and all five release builds, and coordinate the companion host patch upstream. Then implement scoped discovery and reads, followed by end-to-end release checks.
