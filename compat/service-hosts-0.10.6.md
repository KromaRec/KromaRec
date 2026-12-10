# KromaRec 0.10.6 service matrix

All 33 local directory entries were tested through Caddy with SNI and a trusted ephemeral CA. The test connected explicitly to loopback for HTTPS and compared status, content type and stable bodies against direct Host requests. System DNS lookups are recorded separately. All rec.test DNS lookups failed on this isolated worker. Operator LAN DNS is NOT TESTED. An additional ns.rec.test GET / returned the directory. The ns status extension was tested via direct HTTP.

| Service | Host | DNS | HTTPS and Host | GET / | Root MIME | API sample |
|---|---|---|---|---:|---|---|
| AI | ai.rec.test | unresolved | PASS | 200 | application/json | GET /gameai/user/access → 401 |
| API | api.rec.test | unresolved | PASS | 404 | application/json | GET /api/versioncheck/v4?v=20230414 → 200 |
| Accounts | accounts.rec.test | unresolved | PASS | 200 | application/json | GET /account/me → 401 |
| Auth | auth.rec.test | unresolved | PASS | 404 | application/json | POST /connect/token → 415 |
| CDN | cdn.rec.test | unresolved | PASS | 200 | application/json | GET /config/LoadingScreenTipData → 200 |
| CMS | cms.rec.test | unresolved | PASS | 404 | application/json | No non-root route in pinned inventory |
| Cards | cards.rec.test | unresolved | PASS | 200 | text/plain; charset=utf-8 | GET /iam/me/channels/Announcements → 401 |
| Chat | chat.rec.test | unresolved | PASS | 200 | application/json | GET /thread/1/message → 404 |
| Clubs | clubs.rec.test | unresolved | PASS | 404 | application/json | GET /club/1 → 404 |
| Commerce | commerce.rec.test | unresolved | PASS | 200 | application/json | GET /purchase/v1/hasspentmoney → 200 |
| Data | data.rec.test | unresolved | PASS | 404 | application/json | No non-root route in pinned inventory |
| Discovery | discovery.rec.test | unresolved | PASS | 200 | application/json | GET /sections/bulk → 200 |
| Econ | econ.rec.test | unresolved | PASS | 404 | application/json | GET /api/influencerpartnerprogram/influencers → 404 |
| Geo | geo.rec.test | unresolved | PASS | 404 | application/json | No non-root route in pinned inventory |
| Images | img.rec.test | unresolved | PASS | 200 | application/json | GET /openapi.json → 404 |
| Leaderboard | leaderboard.rec.test | unresolved | PASS | 200 | text/plain; charset=utf-8 | GET /openapi.json → 404 |
| Link | link.rec.test | unresolved | PASS | 200 | text/plain; charset=utf-8 | POST /actionlink → 404 |
| Lists | lists.rec.test | unresolved | PASS | 200 | text/plain; charset=utf-8 | GET /curatedlists → 200 |
| Matchmaking | match.rec.test | unresolved | PASS | 401 |  | GET /player/connection-info → 401 |
| Moderation | moderation.rec.test | unresolved | PASS | 200 | text/plain; charset=utf-8 | GET /voice/config → 200 |
| Notifications | notify.rec.test | unresolved | PASS | 404 | application/json | POST /hub/v1/negotiate?negotiateVersion=1 → 200 |
| PlatformNotifications | platformnotifications.rec.test | unresolved | PASS | 200 | text/plain; charset=utf-8 | GET /preferences → 404 |
| PlayerSettings | playersettings.rec.test | unresolved | PASS | 200 | application/json | GET /playersettings → 401 |
| RoomComments | roomcomments.rec.test | unresolved | PASS | 200 | application/json | GET /comments/get/1 → 200 |
| RoomieIntegrations | roomieintegrations.rec.test | unresolved | PASS | 404 | application/json | No non-root route in pinned inventory |
| Rooms | rooms.rec.test | unresolved | PASS | 200 | application/json | GET /rooms/13 → 200 |
| Storage | storage.rec.test | unresolved | PASS | 200 | text/plain; charset=utf-8 | GET /openapi.json → 404 |
| Strings | strings.rec.test | unresolved | PASS | 404 | application/json | No non-root route in pinned inventory |
| StringsCDN | strings-cdn.rec.test | unresolved | PASS | 404 | application/json | No non-root route in pinned inventory |
| Studio | studio.rec.test | unresolved | PASS | 200 | text/plain; charset=utf-8 | GET /cloud-builds → 400 |
| Thorn | thorn.rec.test | unresolved | PASS | 404 | application/json | No non-root route in pinned inventory |
| Videos | videos.rec.test | unresolved | PASS | 404 | application/json | No non-root route in pinned inventory |
| WWW | www.rec.test | unresolved | PASS | 404 | application/json | GET /privacy → 404 |

A 401 on match reflects its authentication gate. A 404 on an undeclared root is expected. The per-origin sample is a routing observation. Remaining contracts are listed in [the inventory](routes-0.10.6.md).
