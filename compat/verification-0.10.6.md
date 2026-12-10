# KromaRec 0.10.6 verification · 6 December 2026

**Native Rec Room 20230414 multiplayer compatibility remains unverified.** This is a Linux backend and protocol build. No production installation was modified.

| Status | Check | Evidence and boundary |
|---|---|---|
| PASS | Baseline | Verified original ZIP SHA-256 and internal checksums. Reproduced 110 implemented, 37 partial, 524 missing, 4 excluded and 14 mounts. |
| PASS | Rust and packaging | Rust 1.100.0, cargo fmt --check, locked Clippy all targets with warnings denied, optimized musl static PIE and dynamic glibc x86-64. Four unit tests per target. |
| PASS | Native configuration and CLI | Both binaries started directly from config/server.env and from --config. Verified environment precedence, legacy local file, explicit missing file, shell rejection, port validation, unavailable status, doctor, route list, 300 HTTP reconnects per target, SIGTERM, backup and restart with restored database. |
| PASS | Routing | All 33 advertised origins plus ns tested locally behind Caddy with validated test CA, SNI and Host forwarding. HTTP and HTTPS agreed. Discovery includes configured non-default HTTPS port. |
| FAIL | Ordinary DNS on test worker | All 33 rec.test lookups unresolved here. Local HTTPS tests pinned connections to loopback. Operator DNS requires independent verification. |
| PASS | Inventory | 689 pinned entries, 671 probes per backend, zero 5xx. 113 implemented, 40 partial, 518 missing, 4 excluded and 14 mounts. See [API coverage](api-coverage-0.10.6.md) and [matrix](service-hosts-0.10.6.md). |
| PASS | Authentication and revocation | Password login and change, competing refresh requests, stale replay, bearer rejection, protected edits and three deliberately delayed writes. Changing the password before completing the bodies resulted in 401 for room creation, settings and a social mutation. |
| PASS | Database and profiles | Schema 9 and populated 10 upgraded to 11. Existing account, settings, room, refresh and allocation checks passed. WAL snapshot reopened, integrity and foreign keys passed. Two separate account images round-tripped through the backup. Empty and unsafe keys were rejected. |
| PASS | Patch 0.5.0 Reviewed and 0.5.1 | Original managed .NET 6 ProtocolChecks and HTTPS preflight used live temporary backend instances. Directory, account, refresh, connection-info and password revocation contracts passed. The 0.5.1 managed fixture printed Unity opt-out unavailable (MissingMethodException). Native method availability is unresolved. |
| PASS | Caddy and SignalR | Trusted HTTPS configuration, version checks, loading tips, Orientation metadata, WSS handshake, negotiation, profile updates, invitations, logout and reconnect. |
| PASS | Matchmaking | QoS configured target, method rejection, typed v2 join-by-room, subroom fallback, private player denial, correlation echo, missing room and shared allocation. Existing authorization, capacity and matchmaking policy tests passed. |
| PASS | Luxon 1.5 | Same patched glibc build as 0.10.5. Name to Master to Game, 36 encrypted Authenticate and one AuthenticateOnce NameServer success in the 0.5.1 probe. Expired, invalid, banned and unauthorized peers rejected. Logout, password change, ban and room deletion eviction, observer continuity, rejoin and stalled-backend cleanup passed. |
| PASS | Synthetic traffic | Two-peer exchange over 15 s, Orientation and private Dorm admission, 900/900 deliveries with ten peers in RecCenter, 3,800/3,800 with twenty in Park, 8,500/8,500 with fifty in three Park instances. [RSS, high-water marks, CPU and latency](../PERFORMANCE.md). |
| PASS | Alpine 3.24.4 minirootfs | Ran the static backend, checked configuration, HTTP status, doctor, Orientation via local hosts mapping, gate 127.0.0.1:8081, backup and SIGTERM. Staged upgrade script from 0.10.5 verified checksums and preserved server.env. |
| BLOCKED | Fresh service ownership | The isolated worker maps one UID. Assigning the new service UID failed with Invalid argument. The remaining installer path passed with the required directories provisioned beforehand. |
| NOT TESTED | OpenRC, LAN and Tailscale | No booted OpenRC host, native Alpine Luxon build or client on the operator network. No external port forwarding required. |
| NOT TESTED | Windows installer, Launcher UI, Quest, Voice | Reviewed Launcher and client contracts. A real runtime and separate voice service are required. |
| BLOCKED | Native acceptance | No authorized Windows installation in the test environment. Historical native discovery certificate failure needs a fresh capture. No evidence of Unity scene rendering, two-player movement or gestures. |
| PASS | Clean ZIP check | CRC, archive SHA-256, complete manifest, executable modes, both extracted backend launches and CLI tests, HTTP smoke, origin checks and reproduced route inventory. |

## Reproduce

Use clean test accounts and an isolated host without an installed production configuration. Required tools include Rust with both targets, musl-gcc, Python 3, Caddy and a glibc runtime for the bundled Luxon. Patch checks use the extracted patch root, .NET 6.0.428 and Python cryptography. Set REF to recflare/server at 86bdd02063629677f120916d5d419440e0aeee71 and V105 to the extracted baseline.

```sh
sha256sum -c SHA256SUMS
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
for target in x86_64-unknown-linux-musl x86_64-unknown-linux-gnu; do
  cargo build --release --locked --target "$target"
  cargo test --release --locked --target "$target"
done
for bin in bin/kromarec bin/kromarec-x86_64-linux-gnu; do
  python3 tools/admin_test.py "$bin"
  python3 tools/smoke.py "$bin"
  python3 tools/route_audit.py "$bin" --reference "$REF" --output /tmp/kr-audit
done
python3 tools/service_hosts_test.py bin/kromarec
python3 tools/https_proxy_smoke.py bin/kromarec --patch-root "$PATCH_ROOT"
python3 tools/rooms_smoke.py bin/kromarec --baseline "$V105/bin/kromarec" --baseline-schema 10 --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu --load-players 20
python3 "$PATCH_ROOT/tools/encrypted_luxon_probe.py" .
python3 tools/rooms_smoke.py bin/kromarec --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu --load-players 50
```

Reference contracts came from pinned apps/accounts/src/accounts.app.ts, apps/match/src/match.app.ts and the corresponding integration tests. The distribution keeps existing license notices. No external probe address is enabled automatically.
