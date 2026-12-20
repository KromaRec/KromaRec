# KromaRec 0.11.0 · Rec Room 20230414

The reference is [RecFlare Server 0.0.10](https://github.com/recflare/server/tree/86bdd02063629677f120916d5d419440e0aeee71). This release keeps the existing 33-key default and the full 36-key recflare profile. Both are accepted by the managed Patch 0.7.6 directory reader. Neither has completed native acceptance here.

| Contract | Comparison and release decision |
|---|---|
| [Discovery](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/ns/src/endpoints.ts) | GET / on ns or the configured apex. Flat, unique case-sensitive JSON keys, absolute HTTP(S) origins, no trailing slash, no redirect, no-store. Full HTTPS on rec.example.com matches the decoded 36-entry fixture. Discovery inside the map is a content service. |
| [Patch directory](https://github.com/KromaRec/KromaRec-Patch/blob/main/Integration/ServiceDirectory.cs) | All origins share the external scheme, port and suffix. Only Moderation may share the API hostname. 0.10.9 allowed that exception only for the literal api alias. Both may now resolve to the same custom label. The API router owns the shared host. All other collisions still fail. |
| [Config routes](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/api/src/routes/config.ts) | RecFlare uses non-strict routing. KromaRec now accepts one final slash for the existing API config, gameconfigs, versioncheck, voice/config and statsigUserProperties handlers. Method and host checks remain. No redirect, new route or fallback. |
| GameConfigs | Compared all 455 ordered 2023 records. Seven values differ. Existing overrides concern Avatars.CollectAnalytics, three Backtrace settings, CannedChatAnalyticsSampleRate, splitTestHardOverrides and UGC.CircuitsV2.LogCV2ErrorsToAnalyticsInRooms. Retained existing local policies. |
| Config v2 and Amplitude | All nine top-level v2 fields compared. Bundled PhotonConfig uses eu instead of upstream us. ShareBaseUrl follows the real WWW origin at runtime. Amplitude returns six fields with disabled providers. Statsig remains disabled locally. |
| [Gamesight](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/api/src/routes/gameplay.ts) | POST /api/gamesight/event drains and discards a bounded body. Empty 200 for accepted input. No telemetry storage or forwarding. 1 MiB and five-second limits remain. |
| [Auth](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/auth/src/auth.app.ts) and profile | Local signup when enabled, password grant, rotating refresh token, JWT validation and account/me tested. No automatic platform entitlement, linked platform authentication or native account picker asserted. |
| [Presence](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/match/src/match.app.ts) | LoginLock is a form field. Previously a multipart or unreadable logout could silently become unconditional and invalidate a newer session. Login, exclusive login, verification, heartbeat and logout now share bounded multipart and URL-encoded parsing. A valid older lock cannot clear the new one. Genuine bodyless logout remains supported. Local lock enforcement remains active. |
| Rooms and Photon | Orientation seed, private Dorm, RecCenter capacity, reservations, role checks and connection-info tested. No authority derived from an arbitrary instance ID. Luxon requires the existing gate for authenticated handoffs and room entry. The synthetic protocol harness cannot prove native encryption, transforms or scene loading. |
| SignalR | HTTP negotiation, authenticated WS and proxy WSS verified. Game notification consumption and native reconnect remain open. |

## Full profile routing

Caddy 2.6.2 in a disposable loopback test with certificate and hostname validation. TCP destinations were mapped locally. This does not test the Windows resolver. HTTP errors in the table are expected for the sampled methods and authorization state. A root status never proves a full service implementation.

| Key | Host | HTTPS GET / | Additional probe |
|---|---|---:|---|
| AI | ai.rec.test | 200 | GET /gameai/user/access → 401 |
| API | api.rec.test | 404 | GET /api/versioncheck/v4?v=20230414 → 200 |
| Accounts | accounts.rec.test | 200 | GET /account/me → 401 |
| Auth | auth.rec.test | 404 | POST /connect/token → 415 |
| BugReporting | bugreporting.rec.test | 404 | POST /data/event → 404 (disabled) |
| CDN | cdn.rec.test | 200 | GET /config/LoadingScreenTipData → 200 |
| CMS | cms.rec.test | 404 | No additional probe |
| Cards | cards.rec.test | 200 | GET /iam/me/channels/Announcements → 401 |
| Chat | chat.rec.test | 200 | GET /thread/1/message → 404 |
| Clubs | clubs.rec.test | 404 | GET /club/1 → 404 |
| Commerce | commerce.rec.test | 200 | GET /purchase/v1/hasspentmoney → 200 |
| Data | data.rec.test | 404 | No additional probe |
| DataCollection | datacollection.rec.test | 404 | POST /data/event → 404 (disabled) |
| Discovery | discovery.rec.test | 200 | GET /sections/bulk → 200 |
| Econ | econ.rec.test | 404 | GET /api/influencerpartnerprogram/influencers → 404 |
| GameLogs | gamelogs.rec.test | 404 | POST /data/event → 404 (disabled) |
| Geo | geo.rec.test | 404 | No additional probe |
| Images | img.rec.test | 200 | GET /openapi.json → 404 |
| Leaderboard | leaderboard.rec.test | 200 | GET /openapi.json → 404 |
| Link | link.rec.test | 200 | POST /actionlink → 404 |
| Lists | lists.rec.test | 200 | GET /curatedlists → 200 |
| Matchmaking | match.rec.test | 401 | GET /player/connection-info → 401 |
| Moderation | moderation.rec.test | 200 | GET /voice/config → 200 |
| Notifications | notify.rec.test | 404 | POST /hub/v1/negotiate?negotiateVersion=1 → 200 |
| PlatformNotifications | platformnotifications.rec.test | 200 | GET /preferences → 404 |
| PlayerSettings | playersettings.rec.test | 200 | GET /playersettings → 401 |
| RoomComments | roomcomments.rec.test | 200 | GET /comments/get/1 → 200 |
| RoomieIntegrations | roomieintegrations.rec.test | 404 | No additional probe |
| Rooms | rooms.rec.test | 200 | GET /rooms/13 → 200 |
| Storage | storage.rec.test | 200 | GET /openapi.json → 404 |
| Strings | strings.rec.test | 404 | No additional probe |
| StringsCDN | strings-cdn.rec.test | 404 | No additional probe |
| Studio | studio.rec.test | 200 | GET /cloud-builds → 400 |
| Thorn | thorn.rec.test | 404 | No additional probe |
| Videos | videos.rec.test | 404 | No additional probe |
| WWW | www.rec.test | 404 | GET /privacy → 404 |

See [all 689 registrations](compat/routes-0.11.0.md), [machine-readable probes](compat/routes-0.11.0.json), [wire contract](DISCOVERY-PROTOCOL.md) and [native failure analysis](ROOT-CAUSE-ANALYSIS.md). The previous [0.10.9 comparison](RECNET-COMPATIBILITY.md) remains available for context.
