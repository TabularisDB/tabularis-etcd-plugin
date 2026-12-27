# P0 connection checks — Tabularis Web

**Retest: all four reported issues passed with the updated plugin and the companion Web host patch.** The official 0.38.0 image still serializes Web connection tests. The original observations and screenshots below are retained as the baseline.

## Fix verification

The plugin now runs up to 16 concurrent requests, writes complete responses by ID, and drains on EOF. A separate host lock also serialized probes: in a timing-only trace, the next HTTP request arrived 310 ms after the stalled request, but Web did not pass that second request to the driver until 2 ms *after* the timeout reply. The [host patch](tabularis-0.38.0-concurrent-probes.patch) lets `TestConnection` probes share a read lock. Provisioning, grant updates and all other previously locked commands remain exclusive.

| Chrome, two tabs (Linux ARM64) | Healthy mTLS call | Stalled TCP call |
|---|---:|---:|
| Updated driver, unmodified Web 0.38.0 | 2,749 ms | 3,043 ms |
| Updated driver and patched Web 0.38.0 | **64 ms** | **3,046 ms** |

These are individual click-to-response observations, not latency guarantees. The healthy request started about 300 ms later and finished first. A subsequent local test succeeded in 46 ms.

All 11 targeted browser checks returned the expected outcomes. Switching from mTLS to Disabled with stale paths succeeded on anonymous loopback; adding credentials was still rejected. The untouched default attempted TLS against a plaintext server and failed safely. Missing login, missing mTLS credentials and timeout produced distinct redacted diagnostics. The client certificate message is a hint, because a peer may also close a TLS stream for other reasons. The secured stdio fixture additionally verified that omitted and empty modes connect with a trusted CA and reject an untrusted CA.

Plugin checks: 11 Rust tests each on macOS and Linux ARM64, 10 TLS and 4 mTLS integration checks, live/stopped stdio probes, Clippy, formatting and release builds passed. The host was built and browser-tested, not subjected to its full upstream test suite.

### Using the host fix

The local ARM64 test image `tabularis-etcd-p0:0.38.0` layers the patched Web server (development build) and release plugin on the pinned image below. It has no embedded test credentials or fixtures. It was not published. Use a fresh data volume; an existing volume can mask the bundled plugin. The test used a password-protected, loopback-only instance with `TABULARIS_ALLOW_HIGH_RISK=true` to permit plugin discovery. Do not enable this broad permission on an exposed instance.

For an upstream build, use a clean **Tabularis** source checkout at `7f73c3057e0d98188b9efaa311143839a96a27d1`. Run `git apply --check /absolute/path/to/tabularis-0.38.0-concurrent-probes.patch` followed by `git apply` with the same path, then rebuild Web and install the updated plugin. The patch is for the host, not this plugin repository. No existing Tabularis source checkout was modified.

## Original test run (before fixes)

## Environment

- `ghcr.io/tabularisdb/tabularis:latest`, Tabularis Web **0.38.0**, Linux ARM64, digest `sha256:7de1a95fb34ca439be8eb9437cfb21a225316e82131d63d0efba9718d6a16500`.
- Plugin 0.1.0, working tree based on `a97be2c`, built in `rust:1-trixie` with `protoc`. Installed the Linux binary and `.tabularium` in `/data/.local/share/tabularis/plugins/drivers/etcd/`. A symlink was not discovered; a real directory worked.
- Chrome driven by Playwright against a fresh, password-protected Web instance published only on `127.0.0.1`. The default policy returned 403 for `get_installed_plugins` and the picker hid etcd. In this isolated test only, `TABULARIS_ALLOW_HIGH_RISK=true` allowed the picker to list the installed driver. This setting grants broader permissions than plugin discovery. Registry requests timed out after ~30 s; local discovery still worked.
- Disposable etcd 3.6.18 containers shared the Web container's network namespace. Inside Web, `127.0.0.1` is **not** the Mac. Ports: 2379 IPv4, 15379 IPv6, 52379 TLS only, 32379 TLS + passwords, 42379 mTLS. Client-side files were inside the Web container at `/data/certs`. A separate TCP listener on 22379 accepted connections but never replied.

The Web audit log recorded **60 Test Connection requests** (30 HTTP 200, 30 HTTP 409). These are attempts, including expected rejections, retries and diagnostic probes, not 60 independent test cases. The form exercised `test_connection`; `ping` was tested separately over stdio.

## P0 checklist

| # | Browser test | Observed result |
|---|---|---|
| 1–4 | Install, picker, default port, SSL tab | Pass with the Web configuration above. Key-value, port 2379, no database selector. |
| 5–6 | Loopback and localhost | Pass with explicitly disabled SSL. `::1` and `[::1]` also passed. |
| 7–9 | Stop, restart, wrong port | Stopped and unused ports rejected. Restart succeeded without reloading Web. |
| 10–11 | Credentials or remote host over plaintext | Both rejected. TLS against a plaintext listener failed without fallback. |
| 12–14 | TLS and server identity | Trusted CA passed. Missing CA, unrelated CA and `localhost` against an IP-only certificate failed. |
| 15–19 | Password and restricted role | Restricted reader succeeded. Wrong password, unknown user, missing password and anonymous access to auth-enabled etcd rejected. Correct credentials recovered. |
| 20–22 | Mutual TLS | Matching certificate and key passed. No certificate, mismatched key and incomplete pair failed. Restoring the pair worked. |
| 23 | Recovery | Successful immediately after a failed check with corrected settings. Switching to plaintext requires clearing old TLS paths first. |
| 24 | Redaction | No tested password values or private-key filenames found in sampled error replies or Web container logs. This is not a full secret-storage audit. |
| 25 | Credential isolation | Three overlapping browser pairs against password TLS and mTLS returned success/success, failure/success with a wrong password in the first tab, then success/success. No cross-user result observed. |
| 26 | Timeout and responsiveness | **Partial.** Stalled TCP peer failed after ~3 s and subsequent requests worked. A healthy concurrent request waited behind it. |

## Original findings (see fix verification above)

1. **Head-of-line blocking.** Start a test against a nonresponding listener. About 300 ms later test a healthy mTLS endpoint in a second tab. The first call took 3.015 s; the healthy call took 2.725 s and finished only 12 ms later. In a normal overlapping pair the mTLS call took ~0.12 s. `src/main.rs` processes one stdio line to completion before reading the next. Test independent request handling before declaring concurrency complete.
2. **Hidden SSL paths.** Set a CA in Verify Identity, then change the same form to Disabled. Web still sent `ssl_ca` with `ssl_mode=disabled`. The plugin correctly rejected plaintext with TLS material. Clear the certificate fields *before* disabling SSL, or use a new form. The clean six-step plaintext/mTLS alternation passed, including the deliberate bad-key rejection.
3. **Displayed default is not explicit.** A new form displayed Required, but leaving it untouched triggered the plugin's missing-mode rejection. Select Verify Identity or explicitly choose Disabled for anonymous loopback testing. Do not silently downgrade to plaintext.
4. **Generic errors.** Missing mTLS identity, anonymous access on the password-protected server and a stalled response all surfaced as `etcd status request failed`. The result was safe but not diagnostic.

## Additional verification

- `just lint`, `just test` (9/9), `just release` on macOS ARM64; 9/9 Rust tests on Linux ARM64.
- `scripts/check-secure-fixture.sh`: 6 TLS + 4 mTLS checks passed. Separate Docker Compose fixture check passed using an isolated copy mapped to host port 38474 instead of occupied 2379.
- Inside the Web image, direct `test_connection` and `ping` assertions passed for 20 sequential scenarios and two parallel endpoint probes. `etcdctl` confirmed the reader could access `/demo/app/name` but not `/demo-other/outside` on both secured servers. This is not plugin key-read coverage.
- Removed disposable containers, volume, credentials and test keys. The pre-existing Compose fixture was left running. Desktop, all five release archives and post-P0 explorer/query features were not tested here.

## Browser evidence

[Picker](picker.png) · [General form](general.png) · [TLS reader](reader-confirm.png) · [mTLS success](mtls.png) · [Hidden CA rejection](retain-ca.png)
