# Phase 4 — first read-only release verification

Tested plugin `0.1.0` from [Release run 53163463917](https://github.com/TabularisDB/tabularis-etcd-plugin/actions/runs/53163463917), commit `1f1514ff88d2adbc24c4ea21df2b9311614ba473`. [CI on `e22331c`](https://github.com/TabularisDB/tabularis-etcd-plugin/actions/runs/53164894296) also passed, including the expanded two-endpoint fixture. Both hosts ran unmodified Tabularis **0.39.0** with disposable profiles and etcd **3.6.18**, using synthetic data and short-lived local certificates.

| Environment | Result |
| --- | --- |
| **Desktop** — official Linux x64 `.deb`, Debian 13 and Xvfb, emulated on macOS ARM64 | The picker listed etcd under Key-value with port 2379 and an SSL tab. Trusted TLS with a restricted password user and [mTLS](desktop-mtls.png) passed. A bad CA and wrong password produced distinct errors without exposing the inputs. Reopening the saved mTLS connection after restarting the app showed the scoped [keys table](desktop-browse.png). `GET` returned `Tabularis`; `PREFIX` returned the three seeded keys, including binary `AP8B`. The console rejected an out-of-scope read and a write. Stopping the fixture produced an endpoint error; the same query [recovered](desktop-recovery.png) after restart. |
| **Web** — official Linux ARM64 image `ghcr.io/tabularisdb/tabularis:0.39.0`, Chrome | Verified discovery, explicit local plaintext, TLS defaults, invalid CA/name/password, mTLS, stale SSL paths, scoped permissions and write/multi-statement rejection. Three one-row pages contained no missing or duplicate keys. A cancelled stalled query returned a cancellation error; the next healthy read succeeded. The [scoped table](web-browse.png) opened in the browser before and after host restart. |
| **GitHub Actions** | The manual Release run succeeded on Linux x64/ARM64, macOS x64/ARM64 and Windows x64 with `protoc` 29.3. The verify job passed and the publish step was skipped. All five downloaded ZIPs also passed `scripts/verify-release-archives.py` locally. Cargo, the lockfile and the manifest agree on `0.1.0`; the manifest passed validation for `v0.1.0`. The live driver schema was structurally identical to the bundled schema. |

`etcdctl` confirmed the seeded value and revision stayed unchanged after negative queries on both hosts. Sampled host logs did not contain the disposable passwords or a private-key marker. The desktop test was Linux x64 only; the macOS and Windows ZIPs were verified as build artifacts, not tested in their native desktop UIs.

## Known upstream limitation

Stock Web 0.39.0 still serializes connection tests. In the two-tab test, the healthy probe started about 300 ms after a stalled probe, took about 2.7 s, and completed just after the stalled probe timed out. The next probe succeeded. Live stdio tests passed independently: the healthy request completes before the stalled one. This is a Tabularis host limitation, not a plugin timeout or isolation failure. The [0.38.0 companion patch and retest](../p0-web/README.md) show the host-side fix; that patch was not applied to the 0.39.0 test build.

No release or tag was published. The next step is a release review, including whether to ship with the documented host limitation.
