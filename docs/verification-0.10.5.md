# KromaRec 0.10.5 verification

**Native Rec Room 20230414 multiplayer compatibility remains unverified.** Two independent synthetic suites entered the expected scenes at the Photon transport layer. This run had a Linux backend and the 0.3.2 client-side test programs. It had no authorized Windows game installation.

## Source and compatibility

The attached 0.10.4 Linux ZIP had SHA-256 `d03b75cd94cd4d3cfe2a94040ee357256b502d90788dea44e6dde5550abcaa01`. Its ZIP CRC and internal checksums passed before editing. Source and verification baselines came from that distribution. Reference contracts were checked in RecFlare commit `86bdd02063629677f120916d5d419440e0aeee71`, particularly apps/accounts/src/accounts.app.ts, packages/domain/src/accounts-db.ts, apps/econ/src/econ.app.ts, and apps/api/src/routes/avatar.ts. The three default JSON files are byte-for-byte copies of pinned MIT-licensed metadata. Their notice is in compat/avatar/LICENSE. There are no new Cargo dependencies or application services.

| New method and route | Functional contract tested |
|---|---|
| accounts GET /account/search | Public username-prefix search, case-insensitive for local account names, escaped literal wildcard characters, alphabetical order and bounded result count. |
| accounts PUT /account/me/identityflags | Update the authenticated owner's persisted flags. Existing POST remains available. The owner receives SelfAccountUpdate and the public update. Other subscribers receive the public update. Bio and pronoun writes now use the same delivery path. |
| econ GET /api/avatar/v1/defaultunlocked | All 570 starter catalog records, including their reference fields and order. |
| econ GET /api/avatar/v1/defaultbaseavataritems | Two base clothing records, independently compared to the reference fixture. |
| econ GET /api/avatar/v2 | Authenticated full worn-avatar document, with the pinned default for a new account. |
| econ POST /api/avatar/v2/set | Authenticated JSON object save and echo. Another account retains its own avatar. |
| econ GET /api/avatar/v2/:id | Public render projection with OutfitSelections, FaceFeatures, SkinColor and HairColor when present. A test stored an extra private field and verified its absence here. |
| econ GET /api/avatar/v3/saved | Read the caller's persisted outfit slots in ascending order. |
| econ POST /api/avatar/v3/saved/set | Save or replace one integer slot and echo the document, preserving embedded JSON strings. |
| econ POST /api/avatar/v4/saved/set | Same storage, with the version-specific Success and Slot acknowledgement. |
| api GET /outfits/me | Read slot zero, with the four-field new-account envelope when empty. |
| api GET /outfits/me/saved | Read the same wardrobe as econ. Owner isolation and cross-host consistency passed. |

The bare API outfit reads are documented for newer clients; their necessity during 20230414 startup is unverified. POST accounts /account/bulk additionally accepts repeated multipart text IDs, merged with query IDs in first-occurrence order. It retains strict numeric parsing, the 100-ID cap and partial status. JSON avatar writes are limited to 64 KiB, and each account may retain 32 wardrobe slots. Overwriting an existing slot at capacity succeeds. Invalid JSON or slots receive 400, oversized requests 413 and a new slot at capacity 409. Saved outfit data does not confer item ownership or an inventory grant.

## Verification milestones

| Status | Milestone | Observed result |
|---|---|---|
| PASS | Locked Rust release builds and formatting | Rust 1.100.0, static PIE x86-64 musl (3,833,248 bytes), dynamic glibc x86-64 (3,697,352 bytes). Two Rust unit tests passed on each target. Both binaries passed HTTP smoke. |
| PASS | 689-entry inventory | 110 implemented, 37 partial, 524 missing, four telemetry exclusions and 14 upstream router mounts. Local sweep of 671 concrete requests returned 56 HTTP 200, 3 HTTP 400, 126 HTTP 401, 1 HTTP 403, 484 HTTP 404 and 1 HTTP 415. No 5xx. Forty rows also had explicit sample assertions in the sweep. |
| PASS | All 33 advertised hosts and ns | Test CA, SNI, wildcard Caddy config and preserved Host. Direct HTTP and proxied HTTPS agreed. Missing roots and private bearer-protected reads retain their errors. |
| PASS | Accounts and avatar APIs | Signup, login, profile, refresh rotation, social operations, valid/invalid form bodies, signed sessions and owner-only writes. Two HTTP clients observed different private avatar values and the documented public projection. |
| PASS | Migration and restart | Upgrade suites covered schema 8 and the populated 0.10.4 schema 9 database. Both migrated in place to schema 10. Existing account, password login, refresh token, room, instance and settings survived. Newly saved avatar and wardrobe survived restart. Integrity, foreign keys, WAL and online backup/reopen passed on disposable data. |
| PASS | SignalR | Authenticated TLS WebSocket upgrade, handshake, ping, reconnect, invitations and revocation. Two subscribers verified private self and public peer profile updates. |
| PASS | KromaRec-Patch 0.3.2 consumer | Called the distributed client HTTPS verifier against Caddy and ran its original .NET 6.0.428 ProtocolChecks executable against the backend. It accepted the real discovery map, signup, self profile and connection-info ticket for its own account. The test directly invokes those programs because the patch release’s backend104.py launcher checks the exact 0.10.4 version. |
| PASS | Luxon and security | Bundled glibc Luxon 1.5 verified against its input checksum. Patch 0.3.2 encrypted probe accepted 36 NameServer Authenticate and one AuthenticateOnce operation. Name, Master and Game handoffs, private room enforcement, expiry, revocation, bans, actor eviction, disconnect/rejoin and stalled-backend cleanup passed. |
| PASS | Scene admission and multiplayer transport | New synthetic player entered Orientation (room 13, subroom 23) and its private dorm. Match, connection-info and room scene metadata agreed. Ten accounts shared RecCenter and received 900/900 broadcasts. Twenty shared Park and received 3,800/3,800. Synthetic payloads asserted sender and contents. |
| PASS | Alpine x86-64 backend execution | Ran the packaged musl binary in a checksum-verified Alpine 3.24.4 minirootfs, initialized SQLite, retrieved the Orientation scene over HTTP and stopped cleanly with SIGTERM. |
| PASS | Release ZIP | Clean extraction, manifest checksums, executable permissions, both backend startup and HTTP smoke suites, trusted HTTPS host tests and reproduction of the packaged inventory JSON from the extracted binary. |
| NOT TESTED | Booted OpenRC and operator network | No booted Alpine init system, native Alpine Luxon binary, LAN DNS, Tailscale or WAN stability test. Bundled Luxon uses the glibc loader. Its same-host Alpine build recipe is in packaging/luxon/build.sh. |
| FAIL | Last recorded native discovery attempt | Historical Windows evidence from patch 0.3.1 shows the game rejected discovery at the TLS verifier before an HTTP response. The 0.3.2 verification report retains that failure. |
| BLOCKED | Native 0.3.2/0.10.5 startup and gameplay | No authorized Windows game run here. Native login, device reporting, scene rendering, movement, gestures, voice and a complete two-player session remain unverified. |

See [per-host results](../compat/service-hosts-0.10.5.md), [all route classifications](../compat/routes-0.10.5.md) and [machine-readable evidence](../compat/routes-0.10.5.json). The per-route transport status records an observed reply. Authentication and semantic parity require separate assertions.

## Performance on the same Linux host

The musl builds ran against disposable databases with the same patched glibc Luxon. Values are process RSS snapshots in KiB. HTTP rows are medians of three runs. Each Photon row shows one sampled run, so small differences can reflect allocator and process variation.

| Workload | 0.10.4 | 0.10.5 | Difference |
|---|---:|---:|---:|
| Backend idle | 3,312 | 4,064 | +752 |
| Backend after HTTP with 100 open keep-alives | 6,068 | 6,648 | +580 |
| Two Photon peers, backend + Luxon | 3,820 + 3,592 = 7,412 | 4,208 + 3,828 = 8,036 | +624 |
| Ten Photon peers in RecCenter | 3,796 + 5,036 = 8,832 | 4,204 + 5,152 = 9,356 | +524 |
| Twenty Photon peers in Park | 3,732 + 6,732 = 10,464 | 4,248 + 7,096 = 11,344 | +880 |

Both versions recorded 0.000 s process CPU over the two-second idle sample and 0.420 s median CPU for the HTTP workload. The 20-peer event loop completed 3,800 validated deliveries in 11.109 s on 0.10.4 and 10.467 s on 0.10.5. Backend/Luxon CPU seconds were 0.010/0.100 and 0.010/0.090 respectively. The harness includes deliberate waits. These timings do not establish a throughput improvement. The musl executable grew by 278,528 bytes to 3,833,248 bytes with the new handlers and embedded catalog. RSS rose in all sampled workloads. Peak RSS and allocation-level attribution were not measured.

| Local latency (milliseconds) | 0.10.4 | 0.10.5 |
|---|---:|---:|
| Process launch to first successful reply, one launch | 7.894 | 5.704 |
| Name service GET /, p50 / p95 | 0.193 / 1.202 | 0.150 / 0.546 |
| Orientation GET /rooms/13, p50 / p95 | 0.223 / 0.533 | 0.394 / 0.907 |

The HTTP distributions use 100 fresh loopback connections per route, without TLS. A client on the operator network will see different latency.

## Reproduction

Use extracted packages in a clean Linux environment. Both builds require the Rust release toolchain; the musl target also needs its C compiler/linker for SQLite. Caddy and Python are test dependencies. The optional patch tests require .NET SDK 6.0.428 and Python cryptography. Do not export production credentials into test shells.

```sh
sha256sum -c SHA256SUMS
cargo fmt --check
cargo build --locked --release --target x86_64-unknown-linux-gnu
cargo build --locked --release --target x86_64-unknown-linux-musl
cargo test --locked --release --target x86_64-unknown-linux-gnu
cargo test --locked --release --target x86_64-unknown-linux-musl
python3 tools/smoke.py bin/kromarec
python3 tools/smoke.py bin/kromarec-x86_64-linux-gnu
python3 tools/service_hosts_test.py bin/kromarec --caddy caddy
python3 tools/https_proxy_smoke.py bin/kromarec --caddy caddy --patch-root "$PATCH_ROOT"
python3 tools/route_audit.py bin/kromarec --reference "$RECFLARE_PINNED" --output /tmp/kromarec-route-report
python3 tools/rooms_smoke.py bin/kromarec --baseline "$V104/bin/kromarec" --baseline-schema 9 --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu --load-players 20
python3 "$PATCH_ROOT/tools/encrypted_luxon_probe.py" .
python3 tools/rooms_smoke.py bin/kromarec --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu
python3 tools/memory_rss.py bin/kromarec
python3 tools/startup_probe.py bin/kromarec --compare "$V104/bin/kromarec"
```

For an installation upgrade follow [backup](BACKUP.md) and [upgrade and rollback](UPGRADE.md) before starting the binary. Upgrade and restore were exercised only with disposable databases. See [DEVELOPMENT-HANDOFF.md](../DEVELOPMENT-HANDOFF.md) for the first Windows acceptance step and unresolved routes.
