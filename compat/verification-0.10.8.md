# KromaRec 0.10.8 verification · 2026-12-12

Linux x86_64, Rust 1.100.0, .NET SDK 6.0.428, Caddy 2.6.2. Disposable databases and credentials.
No changes to production, SQLite schema 11, JWT issuance, gate validation or patched Luxon.

## Startup contracts

| API request | 0.10.7 | 0.10.8 | Evidence |
| --- | --- | --- | --- |
| POST /api/gamesight/event | 404 | PASS 200 empty body | [RecFlare gameplay.ts](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/api/src/routes/gameplay.ts#L310-L322) |
| GET /api/config/v1/amplitude | 200 | PASS 200 JSON | [Six disabled analytics fields](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/api/src/routes/config.ts#L26-L45) |
| GET /api/gameconfigs/v1/all | 200 | PASS 200 JSON | [2023 catalogue](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/api/static/gameconfigs-v1-all.json) |

The catalogue has the same 455 entries and fields. Seven pre-existing Value differences cover analytics, crash reporting and split-test overrides. Retained the local values. No additional missing startup contract was confirmed. The 689-entry route-status.tsv updates only Gamesight. Dated 0.10.6 inventories remain historical.

Gamesight discards bytes without parsing, storing or forwarding. Local defensive limits return 413 above 1 MiB and 408 after five seconds. The first implementation dropped unread bodies and broke a subsequent request after a 32 KiB upload. The final regression uses the same socket across empty, fixed-length and chunked requests. Trace output contains only fixed labels, method and status. The original source said local-http, not local-https. Distinct errors now identify the mode, bind or test PC setting.

## Results

| Check | Result | Scope |
| --- | --- | --- |
| Optimized release builds | PASS | x86_64 static PIE musl and dynamically linked glibc. Cargo --locked |
| Rust unit tests | PASS | 4/4 glibc release |
| startup_test.py | PASS | Both modes, blank ACK, wrong paths, methods and host, redaction, 413, SQLite integrity. A separate stalled socket probe confirmed 408 |
| network_test.py | PASS | 33 links and port preservation, bind guards, proxy header rejection |
| service_hosts_test.py and https_proxy_smoke.py | PASS | 33 hosts via loopback Caddy, HTTPS signup, bootstrap, WSS and test CA validation |
| admin_test.py and smoke.py | PASS | Authentication, rotation, revocation, backup, 300 reconnects |
| Patch 0.5.6 managed tests | PASS | Exact HTTP directory at port 8080, three API responses, signup, profile, connection info, negotiation and WS |
| rooms_smoke.py with patched Luxon 1.5 | PASS | Synthetic admission, authentication, rejection, room privacy, bidirectional events, disconnects, active revocation and restart |
| Deployment examples | PASS | Config validation with disposable secrets and temp paths, OpenRC shell syntax |
| Native Windows client | BLOCKED | No authorized running Unity/IL2CPP installation here. No proof of scene loading, notebook resolution or movement |
| Cloudflare Tunnel, public UDP, physical LAN, booted Alpine/OpenRC | NOT TESTED | No live deployment |

Only a scratch copy of the patch's backend104.py harness was adapted to recognize 0.10.8 and select its 0.10.7 local HTTP path. Managed C# sources were unchanged. The fixture reported Unity opt-out unavailable (MissingMethodException). No Unity process ran. This package contains the backend only. For native follow-up use [NETWORK.md](../docs/NETWORK.md) and check the first failed method and sanitized route label with the time and status. Keep certificate and integrity checks enabled.

## Reproduction and resource samples

Run python3 tools/startup_test.py bin/kromarec and python3 tools/network_test.py bin/kromarec.
Use python3 tools/rooms_smoke.py bin/kromarec --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu on glibc.
For Alpine build the Luxon integration separately. RSS figures are snapshots in KiB. No performance improvement is inferred.
Musl HTTP idle 4060, warm 6672 with 100 keep-alive connections.

```text
two wire peers | KromaRec 4252 KiB | Luxon 3652 KiB | combined 7904 KiB
PASS | Luxon discovery and Name → Master → Game, bidirectional events, leave, disconnect and rejoin
15 bidirectional exchanges in 15.00s | CPU seconds: KromaRec 0.010, Luxon 0.050
PASS | live password/logout/ban eviction, observer continuity and fresh admission
PASS | Luxon rejects invalid, expired, banned and unauthorized joins at the network boundary
PASS | Luxon discovery and Name → Master → Game, bidirectional events, leave, disconnect and rejoin
PASS | Orientation and dorm wire admission; 10 actors in room 2, 900 deliveries in 10.056s | RSS KiB 4228/4996 | CPU seconds 0.010/0.060
Instance sizes [10]
VmHWM:	   23664 kB
VmHWM:	    4996 kB
PASS | active room deletion, stalled backend and clean shutdown disconnect Game peer
PASS | rooms, migration, session allocation, privacy, SignalR, restart | idle 3936 KiB | after joins with SignalR open 4148 KiB
```
