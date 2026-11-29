# KromaRec 0.10.5 service compatibility

Local Caddy TLS used a trusted temporary CA and the service hostname for SNI and Host. The test overrode the TCP destination. The DNS column reports the resolver on the test host. The operator’s LAN and Windows certificate store remain untested. Each HTTPS root matched direct HTTP in status, content type and body. A missing public root can coexist with working API paths.

| Host | TLS and routing | Local DNS | GET / | MIME | Path sample |
|---|---|---|---:|---|---|
| ai.rec.test | PASS | unresolved | 200 | application/json | GET /gameai/user/access → 401 |
| api.rec.test | PASS | unresolved | 404 | application/json | GET /api/versioncheck/v4?v=20230414 → 200 |
| accounts.rec.test | PASS | unresolved | 200 | application/json | GET /account/me → 401 |
| auth.rec.test | PASS | unresolved | 404 | application/json | POST /connect/token → 415 |
| cdn.rec.test | PASS | unresolved | 200 | application/json | GET /config/LoadingScreenTipData → 200 |
| cms.rec.test | PASS | unresolved | 404 | application/json | No non-root route in pinned inventory |
| cards.rec.test | PASS | unresolved | 200 | text/plain; charset=utf-8 | GET /iam/me/channels/Announcements → 401 |
| chat.rec.test | PASS | unresolved | 200 | application/json | GET /thread/1/message → 404 |
| clubs.rec.test | PASS | unresolved | 404 | application/json | GET /club/1 → 404 |
| commerce.rec.test | PASS | unresolved | 200 | application/json | GET /purchase/v1/hasspentmoney → 200 |
| data.rec.test | PASS | unresolved | 404 | application/json | No non-root route in pinned inventory |
| discovery.rec.test | PASS | unresolved | 200 | application/json | GET /sections/bulk → 200 |
| econ.rec.test | PASS | unresolved | 404 | application/json | GET /api/influencerpartnerprogram/influencers → 404 |
| geo.rec.test | PASS | unresolved | 404 | application/json | No non-root route in pinned inventory |
| img.rec.test | PASS | unresolved | 200 | application/json | GET /openapi.json → 404 |
| leaderboard.rec.test | PASS | unresolved | 200 | text/plain; charset=utf-8 | GET /openapi.json → 404 |
| link.rec.test | PASS | unresolved | 200 | text/plain; charset=utf-8 | POST /actionlink → 404 |
| lists.rec.test | PASS | unresolved | 200 | text/plain; charset=utf-8 | GET /curatedlists → 200 |
| match.rec.test | PASS | unresolved | 401 | absent | GET /player/connection-info → 401 |
| moderation.rec.test | PASS | unresolved | 200 | text/plain; charset=utf-8 | GET /voice/config → 200 |
| notify.rec.test | PASS | unresolved | 404 | application/json | POST /hub/v1/negotiate?negotiateVersion=1 → 200 |
| platformnotifications.rec.test | PASS | unresolved | 200 | text/plain; charset=utf-8 | GET /preferences → 404 |
| playersettings.rec.test | PASS | unresolved | 200 | application/json | GET /playersettings → 401 |
| roomcomments.rec.test | PASS | unresolved | 200 | application/json | GET /comments/get/1 → 200 |
| roomieintegrations.rec.test | PASS | unresolved | 404 | application/json | No non-root route in pinned inventory |
| rooms.rec.test | PASS | unresolved | 200 | application/json | GET /rooms/13 → 200 |
| storage.rec.test | PASS | unresolved | 200 | text/plain; charset=utf-8 | GET /openapi.json → 404 |
| strings.rec.test | PASS | unresolved | 404 | application/json | No non-root route in pinned inventory |
| strings-cdn.rec.test | PASS | unresolved | 404 | application/json | No non-root route in pinned inventory |
| studio.rec.test | PASS | unresolved | 200 | text/plain; charset=utf-8 | GET /cloud-builds → 400 |
| thorn.rec.test | PASS | unresolved | 404 | application/json | No non-root route in pinned inventory |
| videos.rec.test | PASS | unresolved | 404 | application/json | No non-root route in pinned inventory |
| www.rec.test | PASS | unresolved | 404 | application/json | GET /privacy → 404 |
| ns.rec.test | PASS | NOT TESTED | 200 | application/json | GET / returned 33 distinct HTTPS origins |

Additional direct/proxy comparisons passed for account search, the default-unlocked inventory, authenticated wardrobe reads and the current-outfit route. The route inventory gives individual inputs, status codes, media types and failure bodies for all anonymous probes. Credentialed writes and per-account isolation are checked in the HTTP and room suites. [Route inventory](routes-0.10.5.md)
