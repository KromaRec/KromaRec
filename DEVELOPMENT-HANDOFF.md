# KromaRec 0.11.0 development handoff

## Photon defaults for this and all future releases

Keep Europe (`eu`) as the permanent default. Use `KROMAREC_PHOTON_REGION=eu`,
Luxon 1.5 `Regions: [eu]` and KromaRec-Patch 0.7.6 `Region = eu` together.
The local client uses `NameServerHost = 192.168.1.219` and `NameServerPort = 5058`.
For a different LAN address, edit all three Luxon `external_address` entries
(UDP 5058, 5055, 5056) and the client host. Keep Photon Gate on 127.0.0.1:8081.
Existing explicit settings take precedence. Edit only the relevant lines in
server.env and config.yml, then restart KromaRec followed by Luxon.
Keep the existing RealtimeAppId, database and secrets unchanged.

## Network contract

Based on the 0.10.9 ZIP. Check COMPATIBILITY.md and ROOT-CAUSE-ANALYSIS.md first. The last failing native request ended before HTTP. Preserve the existing Easy-RSA trust policy.
Preserve schema 11, loopback gate and the separate local-http and https-proxy policies.
Run tools/startup_test.py, tools/network_test.py, tools/https_proxy_smoke.py and tools/rooms_smoke.py with the patched Luxon.
See [networking](docs/NETWORK.md). The Patch 0.7.6 managed origin parser accepted local HTTP fixtures. See DISCOVERY-PROTOCOL.md for 0.7.6. Keep public deployments on HTTPS. Gamesight discards events without persistence. Never forward them.
Public tunnel operation and Photon reachability require independent validation.

## Next acceptance steps

1. Back up the live deployment. Confirm the exact old database and config locations. Upgrade using docs/UPGRADE.md. Run check-config, status and doctor from the configured directory. Verify the gate stays on loopback and configure the patched Luxon with the matching gate key.
2. Use TROUBLESHOOTING.md to validate DNS, HTTPS trust and all directory URLs on the Windows test PC. Preserve platform, integrity and certificate checks. For local HTTP follow docs/NETWORK.md. Confirm the three startup requests reach the backend before attributing notebook or invalid URI errors to a response.
3. Test the authorized 20230414 client with patch 0.7.6 EU. Capture the first failure with time, origin, method, sanitized route label and status. Avoid bodies, cookies, query strings and identifiers. Verify real connection-info consumption, encrypted ticket submission and Game admission. The managed check alone cannot confirm Unity submitted a ticket.
4. Use two real accounts. Check Orientation, Dorm, shared RecCenter, mutual visibility, movement in each direction, gestures, leave, rejoin and correct revocation. Follow compat/multiplayer.md.
5. Confirm actual application needs before expanding missing registrations. Three new v2 forms cover the default entrance only. Validate more subrooms, invite flows and account image delivery before claiming full parity. Profile updates persist keys without hosting uploads.
6. Test a booted Alpine host with normal UID mappings, both service scripts and an Alpine build of patched Luxon. Repeat RSS and latency on the target CPU and check idle and under-load allocations. Investigate the HTTP RSS increase before setting production capacity.

## Security and operational boundaries

The configuration parser does not run a shell. Shell-style commands require conversion to literals. Use a trusted working directory and file permissions. The private gate validates ticket use, generation, expiry, bans and reservations. The new regression covers password revocation while a write body is still arriving. The database semaphore remains held by blocking work through cancellation. Existing bounded SignalR channels and connection limits are preserved. This release adds no general per-IP rate limiter. Use private access controls, disable registration after enrollment, and monitor resource exhaustion. Doctor performs bounded local probes and database checks. It cannot inspect a remote firewall or guarantee that a UDP socket belongs to Luxon.

The included KromaRecClient contract documents and Launcher 0.3.0 server logic were reviewed. Their Windows UI, installer, Quest and native voice need device tests. No Unity process ran here. No client binaries are bundled or modified.
