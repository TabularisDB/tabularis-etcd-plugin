# Phase 1 — Docker and browser verification

Tested the plugin 0.1.0 working tree based on `20f6737` against the **unmodified** Linux ARM64 images pulled for this run:

| Image | Version | Digest |
| --- | --- | --- |
| `ghcr.io/tabularisdb/tabularis:latest` | 0.38.0 | `sha256:7de1a95fb34ca439be8eb9437cfb21a225316e82131d63d0efba9718d6a16500` |
| `gcr.io/etcd-development/etcd:v3.6.18` | 3.6.18 | `sha256:476376559da943bafe3b507f7066837a7d8e056bac011e81ccea36b1629055e3` |

Built the Linux plugin in `rust:1-trixie` with `protoc` and mounted the executable and `.tabularium` read-only at `/data/.local/share/tabularis/plugins/drivers/etcd/`. Used a disposable, password-protected Web profile published only on `127.0.0.1`. `TABULARIS_ALLOW_HIGH_RISK=true` was enabled for local plugin administration; do not enable this broadly on an exposed server. The three disposable etcd servers shared the Web network namespace (loopback ports 2379, 32379 and 42379). Only synthetic data and temporary test certificates were used.

## Results

- **Automated:** All 20 Rust tests passed on macOS ARM64 and again in Linux ARM64 Docker. Formatting, Clippy with warnings denied, manifest validation and the macOS release build passed. Both `scripts/check-fixture.sh` and `scripts/check-secure-fixture.sh` passed, including concurrent changes during paging, compaction, empty and oversized values, TLS and mTLS.
- **Web API:** 25 checks passed through the authenticated Chrome session (login/driver discovery plus 24 checks). These covered local transport, TLS defaults, stale paths, valid and invalid credentials, bad CA, wrong host name, client identity, metadata, reads and rejections. Both TLS and mTLS readers could browse `/demo/` but were denied `/demo-other/outside` before setting any plugin scope.
- **Browser UI:** The picker listed etcd under Key-value with port 2379 and an SSL tab. Without a prefix, implicit table reads were rejected. After setting `plugins.etcd.settings.prefix` to `/demo/` through Web configuration and syncing settings, opening [keys](browse.png) issued `SELECT * FROM "keys"` and showed six columns. [GET](get.png) returned `Tabularis`; [PREFIX](prefix.png) showed JSON, text and the binary object `AP8B` (`00 ff 01`). The console rejected [PUT](reject.png) and a read outside the configured prefix. The host displayed its generic read-only error for both. `etcdctl` confirmed unchanged data and revision after the negative cases.
- **Pagination:** The Web API returned three one-row pages with `has_more` true, true, false. With 501 additional synthetic keys, the real grid displayed rows 1–500; clicking Next displayed [rows 501–504](next.png), ending at `/demo/page/0500`. Removed the extra keys afterward.
- **Recovery:** A Web cancellation sent about 350 ms into a stalled read returned `Query cancelled` at 357 ms from start. The next healthy GET succeeded. Restarting Web preserved the prefix and table browsing. Stopping etcd caused both the Web probe and GET to fail within 13 ms combined. No fixture password or private-key marker was found in the Web container logs.

## Exceptions and scope

- **Two-tab connection check ordering failed on the stock host.** A stalled probe timed out after 3,012 ms. A healthy probe started 303 ms later but waited 2,726 ms and finished after the stalled probe. Direct plugin concurrency tests passed. This reproduces the [previously documented host serialization](../p0-web/README.md); no companion patch was applied.
- Remote plugin registry requests returned HTTP 504. Local discovery still worked after the delay.
- This run covered the plugin and its integration with Web, not the full Tabularis upstream suite, the native desktop UI, or the five release archives.
