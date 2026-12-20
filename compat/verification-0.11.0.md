# KromaRec 0.11.0 · Verification · 20 December 2026

**Backend regressions passed. Native startup remains blocked.** Built from the recovered 0.10.9 Linux release with SHA-256 `a8b583a2b6d673f73696e41d81397a84d43bdaba0847ed5a7719386d5bae9ccf`. Tests used isolated databases, accounts and local network processes. No installation, private key or production database was edited.

## Acceptance matrix

| Check | Result | Observed scope |
|---|---|---|
| Baseline reproductions | FAIL | 0.10.9 returned 404 on GameConfigs with one trailing slash, rejected a custom shared API alias and returned 409 for the active lock after an older multipart logout. Intentional negative control. |
| Corrected cases | PASS | Canonical and trailing slash responses matched. Custom shared API worked on both schemes. The newer lock and reservation survived stale and malformed logouts. Invalid forms returned 400, 413 or 415. |
| Release builds | PASS | Rust 1.100.0 locked release builds, x86-64 static PIE musl and dynamically linked glibc. Four release unit tests passed on each target. No new dependency. |
| Directory | PASS | Seven fixture cases on HTTP and HTTPS with 33 or 36 keys, custom ports, alias sharing, negative host and configuration checks. Exact decoded reference fixture on standard full HTTPS. |
| Patch 0.7.6 managed | PASS | Original Origin, ServiceDirectory and ClientSettings sources on SDK 6.0.428 accepted 243 origin values across seven documents, constructed 21 URLs, rejected seven mismatched ports. Does not execute a Unity request. |
| Caddy and SignalR | PASS | Local direct and CA-verified HTTPS comparison on 33 and 36 labels, including expected errors. Authenticated WS and proxy WSS, signup, negotiation, Orientation metadata and notifications. Caddy 2.6.2 used a disposable internal CA. Existing Easy-RSA example passed Caddy adaptation only. |
| Startup | PASS | GameConfigs, version, config v2, Amplitude, Gamesight empty ACK, size limit, keep-alive, no persistence of test marker and fixed-label trace. |
| API inventory | PASS | 689 registrations preserved. 671 transport responses and 18 skipped entries. Of these 689 rows, 40 have contract assertions in the inventory probe. 649 are NOT TESTED by that probe for contract parity. Other suites exercise additional paths. |
| Full game API parity | NOT TESTED | Inventory still classifies 114 implemented, 40 partial, 517 missing, 14 unverified and 4 deliberately unsupported. Anonymous probes yielded 481 HTTP 404 responses. No blanket success handlers were added. |
| Accounts and security | PASS | Local signup, password, profile retrieval, refresh rotation, invalid/expired credentials, password changes, revocation, stale session handling and 300 reconnects in the admin suite. |
| SQLite | PASS | Reopened a populated 0.10.9 fixture on schema 11, verified accounts, tokens, settings, rooms, persisted avatar and restart behavior. WAL snapshot reopened, integrity ok and no foreign key errors. No migration from 0.10.9. |
| Rooms and matchmaking | PASS | Synthetic Orientation and Dorm admission, RecCenter, room creation, reservations, capacity checks, visibility, invitation and private-room controls. No scene rendered. |
| Patched Luxon 1.5 | PASS | Unchanged glibc binary. Loopback NameServer → Master → Game, two-way events, disconnect/rejoin, invalid and expired tickets, authorization, live revocation, room deletion, stalled backend and shutdown. Ten peers, 900 deliveries. |
| Alpine 3.24.4 | PASS | Static executable in x86-64 minirootfs chroot, version, fresh DB, 36-key profile, HTTP on 127.0.0.1:8080, gate configured on 127.0.0.1:8081, Discovery and Amplitude requests, clean SIGTERM. Reopened schema 11, WAL and integrity checks passed. |
| OpenRC service lifecycle and Alpine Luxon | NOT TESTED | Shell syntax passed. No booted OpenRC environment or native musl Luxon binary. The included Luxon binary needs glibc. |
| Existing managed TLS 1.2 and CRL | PASS | Prior operator evidence only. No repeated production diagnostics. |
| Native HTTPS from supplied Patch 0.7.6 trace | FAIL | Certificate handling and TLS alert 90 before an accepted directory. The precise trust decision remains unknown. |
| Windows 20230414 against this release | BLOCKED | No authorized running Windows game instance in this environment. No native successful login, ticket, scene load, player replication, interaction, rejoin or gameplay demonstrated. |
| Live LAN, real Easy-RSA chain, public Photon and voice | NOT TESTED | Local tests did not validate the deployed infrastructure. |

[First failure](../ROOT-CAUSE-ANALYSIS.md) · [36-host matrix](../COMPATIBILITY.md) · [Measurements](../PERFORMANCE.md) · [Inventory](routes-0.11.0.md) · [Modified files](../MODIFIED-FILES.txt)

## Extract, install and test

On x86-64 Linux, put the ZIP and sidecar together. Use a new directory. No production service is needed to run the test suites. Use Python 3.11+, Caddy and a glibc host for the included Luxon. Run without inherited KROMAREC variables.

```sh
set -eu
n=KromaRec-0.11.0-Linux-x86_64
sha256sum -c "$n.zip.sha256"
test ! -e "$n"
unzip -q "$n.zip"
cd "$n"
sha256sum -c SHA256SUMS
for b in bin/kromarec bin/kromarec-x86_64-linux-gnu; do
    "$b" --version
    for test in discovery_test network_test startup_test smoke admin_test; do
        python3 -B "tools/$test.py" "$b"
    done
done
for profile in minimal recflare; do
    python3 -B tools/service_hosts_test.py bin/kromarec --profile "$profile"
    KROMAREC_DISCOVERY_PROFILE="$profile" python3 -B tools/https_proxy_smoke.py bin/kromarec
done
python3 -B tools/route_audit.py bin/kromarec --output "$(mktemp -d)"
python3 -B tools/startup_probe.py bin/kromarec
python3 -B tools/rooms_smoke.py bin/kromarec --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu
```

For the cross-version fixture append `--baseline "$OLD/bin/kromarec" --baseline-schema 11` to the last command, with OLD set to the absolute extracted 0.10.9 directory. See [measurements](../PERFORMANCE.md) for controlled workloads.

For a new server use [installation](../docs/INSTALL.md). For an existing host follow [backup](../docs/BACKUP.md) and [upgrade and rollback](../docs/UPGRADE.md) first. Use the actual environment and working directory. With manual deployment check the staged binary before starting exactly one server.

```sh
cd /home/server/KromaRec
/usr/local/bin/kromarec check-config --config ./server.env
/usr/local/bin/kromarec start --config ./server.env
```

Run the above only after installation, while stopped. With OpenRC use the service commands instead. Start the same-host patched Luxon after KromaRec. Keep gate settings private and EU consistent. See [multiplayer setup](multiplayer.md) and [client TLS requirements](../ROOT-CAUSE-ANALYSIS.md).

## Rebuild and managed checks

Install the two Rust target libraries, the GNU toolchain and a musl C compiler for bundled SQLite. Use a separate target directory. These tests are separate from binary installation.

```sh
export CC_x86_64_unknown_linux_musl=musl-gcc
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=musl-gcc
for target in x86_64-unknown-linux-musl x86_64-unknown-linux-gnu; do
    cargo build --locked --release --target "$target"
    cargo test --locked --release --target "$target"
done
```

With PATCH set to the absolute source directory of KromaRec-Patch 0.7.6 and .NET 6 SDK available, run from the backend root. The test only reads the three patch sources.

```sh
export DOTNET_CLI_TELEMETRY_OPTOUT=1
work=$(mktemp -d)
python3 -B tools/discovery_test.py bin/kromarec "$work/fixtures"
dotnet new console -f net6.0 -o "$work/check"
cp tools/PatchDirectoryCheck.cs "$work/check/Program.cs"
cp "$PATCH/Origin.cs" "$PATCH/Integration/ClientSettings.cs" "$PATCH/Integration/ServiceDirectory.cs" "$work/check/"
dotnet run -c Release --project "$work/check" -- "$work"/fixtures/*.json
```
