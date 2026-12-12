# KromaRec 0.10.7 verification · 2026-12-12

Linux x86_64, Rust 1.100.0. Temporary databases and test accounts only.
No production server changes. No new dependencies or migrations. Schema 11.

| Check | Result | Evidence |
| --- | --- | --- |
| Release builds | PASS | Cargo --locked, musl static PIE and glibc dynamically linked ELF |
| Rust release tests | PASS | 4/4 on glibc |
| tools/network_test.py | PASS | Both binaries, 33 HTTP and HTTPS URLs, ShareBaseUrl, custom ports, duplicate/missing/wrong scheme handling, forwarded host ignored, bind validation and CLI status |
| tools/service_hosts_test.py | PASS | 33 local HTTPS hosts via Caddy with forced loopback routing, representative routes, gate bind rejection. No public DNS test |
| tools/https_proxy_smoke.py | PASS | Caddy 2.6.2, strict https-proxy mode, certificate verification, startup, signup, SignalR WSS |
| tools/admin_test.py | PASS | CLI, backup, restore, QoS, revocation and 300 reconnects |
| tools/smoke.py | PASS | HTTP API and authentication |
| tools/rooms_smoke.py --secure-luxon | PASS | Direct local-http and WS, SQLite restart, privacy, patched Luxon 1.5 loopback UDP and gate, synthetic peers only |
| Configuration | PASS | Both example files with temporary secrets and paths. OpenRC and installation shell syntax checked |
| LAN packet filtering on physical interfaces | NOT TESTED | Private address configuration checked without a second physical host |
| Booted Alpine/OpenRC | NOT TESTED | Included Luxon binary requires glibc. See packaging/luxon for building separately |
| Cloudflare Tunnel and public Photon | NOT TESTED | No live tunnel, public TCP/UDP or NAT validation |
| Native Windows acceptance | BLOCKED | No authorized Windows game runtime here. Patch 0.5.4 EU requires HTTPS. No native scene rendering or gameplay verified |

Run Python tools from the extracted root with bin/kromarec as first argument.
For rooms_smoke.py append --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu.
For checksums use sha256sum -c SHA256SUMS. See [Networking](../docs/NETWORK.md).

## Measured musl run

RSS values are snapshots except VmHWM. These are local samples, not limits or a comparison across hardware.

```text
PASS | binary 3952032 bytes | idle RSS 4064 KiB | warm RSS with 100 keep-alives 6680 KiB
two wire peers | KromaRec 4216 KiB | Luxon 3724 KiB | combined 7940 KiB
PASS | Luxon discovery and Name → Master → Game, bidirectional events, leave, disconnect and rejoin
15 bidirectional exchanges in 15.00s | CPU seconds: KromaRec 0.000, Luxon 0.030
PASS | live password/logout/ban eviction, observer continuity and fresh admission
PASS | Luxon rejects invalid, expired, banned and unauthorized joins at the network boundary
PASS | Luxon discovery and Name → Master → Game, bidirectional events, leave, disconnect and rejoin
PASS | Orientation and dorm wire admission; 10 actors in room 2, 900 deliveries in 10.413s | RSS KiB 4184/4908 | CPU seconds 0.000/0.030
Instance sizes [10]
VmHWM:	   23424 kB
VmHWM:	    4908 kB
PASS | active room deletion, stalled backend and clean shutdown disconnect Game peer
PASS | rooms, migration, session allocation, privacy, SignalR, restart | idle 3868 KiB | after joins with SignalR open 4100 KiB
```
