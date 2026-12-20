# KromaRec 0.11.0 · 2026-12-20

- Accept a shared custom API and Moderation DNS label, including mixed case. Continue rejecting unrelated collisions. Warn about directory settings outside the Patch 0.7.6 origin contract.
- Accept one trailing slash on the existing RecFlare config routes. Preserve host, method, query handling and telemetry policy.
- Parse bounded multipart LoginLock fields and reject malformed or ambiguous session submissions before applying a logout. Preserve bodyless calls, stale lock checks and Orientation state.
- Add a 36-host proxy test, seven-profile managed reader check, Easy-RSA Caddy example and OpenRC config prerequisite. Preserve schema 11, existing secrets, EU, gate and Luxon 1.5.
- Native TLS and Windows gameplay remain unresolved. See ROOT-CAUSE-ANALYSIS.md and compat/verification-0.11.0.md.

# KromaRec 0.10.9 · 2026-12-14

- Compare discovery with the pinned RecFlare directory through an opt-in recflare profile. Default minimal keeps 33 origins. The three extra names have no active receivers.
- Validate composed DNS lengths, reject ambiguous Host headers, normalize WWW links and support the documented moderation-to-api override. Discovery requests now receive Cache-Control no-store.
- Add safe routing diagnostics, independent fixture tests and a managed origin consumer for patch integration. No schema, auth, gate, Luxon, EU default or dependency changes.
- Native notebook and connection errors remain unresolved. See RECNET-COMPATIBILITY.md.

# KromaRec 0.10.8 · 2026-12-12

- POST /api/gamesight/event on API accepts and discards events, replying with an empty HTTP 200. Bounded streaming discard preserves keep-alive. The local safety limits are 1 MiB and five seconds.
- Added fixed Gamesight and Amplitude startup labels and precise local-http configuration errors.
- Split isolated LAN and loopback examples. Kept EU, external HTTPS, SQLite 11, RealtimeAppId and private gate behavior unchanged.
- See [verification](compat/verification-0.10.8.md) for managed Patch 0.5.6 checks and remaining native tests.

# KromaRec 0.10.7 · 2026-12-12

- Direct local HTTP/WS with a loopback default and optional single private test PC. Generate all service URLs and ShareBaseUrl from the configured mode.
- Explicit https-proxy mode accepts only loopback binds and requires one HTTPS scheme header. Caddy and Cloudflare Tunnel are optional. Wildcard and public origin binds are refused.
- Status and doctor understand both modes. EU defaults, patched Luxon 1.5, gate, account security and SQLite schema 11 are unchanged.
- See [Networking](docs/NETWORK.md) for examples and the HTTPS requirement in Patch 0.5.4.

# KromaRec 0.10.6 · 2026-12-06

- Added direct server.env loading and start, status, doctor, check-config, backup and routes commands. Empty signing credentials fail before startup. See CONFIGURATION.md for breaking changes to unconfigured discovery-only launches and shell expressions.
- Added ns GET /kromarec/status, external HTTPS port configuration and explicit service mapping. Renamed hosts use the configured origin. Unknown hostnames have no implicit service fallback.
- Added authenticated profile and banner image key changes, persisted by migration 011. Public account reads and profile notifications use the saved keys.
- Added configurable self-hosted latency targets and three partial v2 matchmaking forms with typed JSON input and PascalCase envelopes. Legacy room joins retain their response format.
- Moved room and social authorization checks next to the operation. Revalidate session expiry and generation after reading settings, rooms and social request bodies. Avoid a separate initial database dispatch for these reads and writes.
- Expanded tests for CLI, live backup, revocation, explicit ports and 50 synthetic players across three instances. Measured RSS increased relative to 0.10.5. See PERFORMANCE.md.
- Added Alpine installation and verified-bundle upgrade scripts. Retained the patched glibc Luxon 1.5 distribution. Native Windows gameplay remains unverified.

# KromaRec 0.10.5

- Persist each local account’s worn avatar and saved outfit slots. Serve the separate public render view and both pinned default inventory catalogs from the econ origin. The API and econ wardrobe reads share the same SQLite rows.
- Add public account-prefix search and PUT profile identity flags. Preserve legacy POST clients. Publish owner-only and public profile notifications after a successful mutation. Bulk account lookup now accepts multipart form IDs as well as URL-encoded and query IDs.
- Migration 010 preserves schema 9 accounts and rooms. Rollback requires the matching pre-upgrade backup.
- Align the OpenRC default DNS suffix with the Caddy example. Add a disposable HTTPS and managed-protocol test against the distributed KromaRec-Patch 0.3.2 tools.
- See [verification](docs/verification-0.10.5.md) for measured resource costs, the full route inventory and native acceptance status.

# KromaRec 0.10.4

- Refuse an explicit SQLite database path without the JWT signing secret. The startup banner identifies persistent or stateless mode. The binary supports `--version`.
- Implement the two pinned matchmaking region latency acknowledgements and bounded, ordered public bulk account lookup by query and URL-encoded form. Fix form media-type case handling and prefix lookalikes.
- Reconcile all 689 reference entries and preserve hand-maintained classifications when refreshing the inventory. Publish exact anonymous HTTP errors, direct and TLS host results, and a reproducible Orientation diagnostic.
- Both Linux binaries were rebuilt. SQLite remains at schema 9. See [verification](docs/verification-0.10.4.md) for workloads, security tests, and native Windows blockers.

# KromaRec 0.10.3

- Validate all advertised service hostnames and the NameServer together before opening SQLite. Conflicting custom hostnames previously sent clients to the wrong service.
- Apply the existing login version length limit during GET /api/versioncheck/v4. The build check and password grant now agree on overlong dotted build strings.
- The client-side HTTPS preflight identifies DNS, certificate verification and connection refusal separately and reports overall success after validating response contracts.
- Exercise real Luxon admission for synthetic Orientation and dorm clients, and verify ten independent RecCenter actors receive 900 event deliveries. See [measurements and native blockers](docs/verification-0.10.3.md).
- SQLite remains at schema 9. The existing patched Luxon 1.5 protocol and application dependencies are retained.

# KromaRec 0.10.2

- Read discovery sections by repeated ID and serve curated list captures and stored owner lists with numeric 64-bit list IDs.
- Query persistent room comments with paging, public club profiles and Studio build metadata. Migration 009 adds empty tables without modifying existing account or room rows.
- Match Cards channel validation, account-channel lookup, Game AI refusal and the no-purchases response to the pinned service contracts. No upstream services or new runtime dependencies are required.
- Added nonempty, negative, authorization and cross-host regression checks. All 33 configured services remain in the HTTPS suite. See [verification](docs/verification-0.10.2.md).

# KromaRec 0.10.1 routing update

Added 13 pinned public service health routes, routed overridden discovery and service names, and honored the www override in the API share URL. The release includes per-host HTTPS regression coverage and preserves schema 8. See [the audit](docs/API-AUDIT.md) for results and remaining gaps.

# KromaRec 0.5.0

- Match the pinned RecFlare startup flow by persisting new accounts in the canonical Orientation scene and retaining it during the client's early logout. Later room entry clears onboarding presence.
- Answer the platform picker for unlinked local accounts, and implement bounded GET and form POST room bulk lookup. Guests who redeemed a room invitation can fetch that room's scene metadata while present.
- Add a tested Luxon 1.5 sample configuration and a real ENet/Photon protocol probe. The probe consumes a KromaRec room allocation and tests transport handoff, bidirectional events, leave and rejoin.
- Apply SQLite migration 005 in place. Retain all 689 upstream compatibility entries.
- Document actual game-client acceptance steps, stock Luxon authentication limits and the unverified Photon Voice path.

See [verification](compat/verification-0.5.md) for measured results.

# KromaRec 0.4.0

## Added

- SQLite migration 004 for rooms, room roles, room instances, live player locations and invitations. Existing account, refresh, relationship, inbox and settings records are migrated in place.
- Built-in RecCenter and template scenes from the pinned RecFlare release, plus private player dorms.
- Persistent room creation, template cloning, search, metadata editing, deletion, co-ownership offers, role changes and ownership transfer.
- Transactional 2023 session allocation with a capacity limit, public reuse, private sessions, an owner instance listing, expiry and round-in-progress state.
- Configurable Photon Realtime, Voice and Chat app IDs, a region and signed Photon identity. Photon tokens cannot be used as RecNet bearer tokens.
- Live SignalR JSON WebSockets for room edits, game invites and redacted friend locations. Co-owner invitations also appear in the inbox.
- Local password grants now include RecFlare-style client JWT claims.
- Automated migration, room, session and notification coverage. The compatibility matrix retains each of the original 689 entries.

## Verification

The static musl and glibc builds passed the HTTP and SignalR suites. Two HTTP
players reached the same room instance and received the same Photon room name.
Luxon 1.5 was started separately and bound its UDP ports. Real client
authentication, the Photon handshake and in-game interaction remain
unverified. See the [test report](compat/verification-0.4.md) for memory
measurements and the [multiplayer runbook](compat/multiplayer.md) for setup.

# KromaRec 0.3.0

## Added

- Password changes using the authenticated upstream route. Changes verify the old password when set, use Argon2id, and revoke all persisted refresh tokens in the same transaction. Existing access tokens still expire normally. Local passwords retain the 8–128 byte limit.
- Persistent public bios, identity flags, and pronoun flags with authenticated writes.
- Transactional friend requests, crossed-request acceptance, accept/remove/direct add, mutual friends, and per-player ignore, mute, and favorite flags. Removes preserve flags.
- A durable inbox for friend-request and acceptance messages, bounded to 20 messages per recipient. Message deletion is scoped to the recipient.
- SQLite-backed lobby login, heartbeat and logout with expiring presence, stale login-lock handling on heartbeat, and the online-friend count.
- SQLite schema migration 003. Existing accounts, password hashes, tokens and settings are retained.
- HTTP tests for the new routes and their main error paths, with the original 689 upstream inventory rows retained.

## Compatibility limits

The lobby presence records do not include rooms or in-game instance state. Profile and social changes appear on the next HTTP read. Live SignalR notifications, direct chat, game invites, platform login, recovery, account deletion and abuse controls remain pending. No room lifecycle, matchmaking, Photon or Tachyon process was added. Economy, progression, leaderboards, moderation and asset uploads remain pending. Telemetry remains disabled. See the route matrix for per-declaration status.

## Verification and footprint

The full HTTP smoke suite passed with the x86-64 static musl and glibc release builds on the Linux build host. A database created by the 0.2 executable migrated to version 3 with its account and settings intact and passed SQLite integrity check. The authoritative upstream inventory still has 689 entries. The matrix records 63 as implemented and awaiting client verification, including 32 newly smoke-tested rows. The remaining 626 include incomplete, excluded telemetry, and unported entries.

The static musl build measured 2,800 KiB RSS at idle and 5,388 KiB after the expanded smoke workload while holding 100 HTTP keep-alive connections. The prior 0.2 review recorded 2,824 KiB and 5,424 KiB respectively. The difference is within run-to-run variation and the workload changed. The musl binary grew by 110,592 bytes. In the glibc run, RSS was 3,660 KiB at idle and 25,084 KiB after the same workload. That post-workload sample is an observed glibc footprint, without allocator attribution. These are process RSS snapshots, not game-session or peak-memory benchmarks. The actual client, live upstream comparison, and Alpine/OpenRC runtime remain unverified.
