# RecNet comparison · 0.10.9

[RecFlare directory](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/ns/src/endpoints.ts) · [NS handler](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/ns/src/ns.app.ts) · [Upstream tests](https://github.com/recflare/server/blob/86bdd02063629677f120916d5d419440e0aeee71/apps/ns/src/test/integration/api.test.ts)

The 0.10.8 template already contains all 36 upstream names. Runtime discovery omitted three. Every other name and default subdomain matches. No evidence identifies a required missing key. The 0.10.9 default retains the 33-name contract. An optional full dictionary allows a controlled comparison with no external telemetry.

| Aspect | Pinned reference | KromaRec 0.10.9 |
| --- | --- | --- |
| GET / | Apex, 200 via Hono JSON | Apex and ns, 200 application/json |
| Representation | Label to absolute HTTPS origin, declaration order | Same flat types, sorted keys, equivalent decoded JSON for full HTTPS profile |
| Port | Implicit HTTPS 443 | HTTPS 443 or explicit external port, local HTTP bind port |
| Proxy headers | Worker domain configuration | Validated Host, strict HTTPS profile requires one trusted loopback X-Forwarded-Proto https |
| Cache | No explicit policy in NS handler | no-store to prevent stale discovery after profile changes |
| Overrides | Default subdomain keys, malformed values ignored | Fail closed, lowercase names, validated combined DNS length. Explicit moderation to api sharing supported. Other collisions rejected |
| Missing telemetry hosts | Three advertised | Omitted by default. In recflare mode return 404 without event handlers |

The fixture derives from the pinned mapping and upstream test domain. No live third-party edge headers were captured. The following measurements use Caddy and forced loopback routing. LAN DNS remains untested. All 33 directory entries matched. Probe outcomes reflect exact methods without credentials or optional payloads. A 404 at / does not establish a broken service. A 401 is an authentication challenge. A 400 or 415 can indicate missing input or content type.

| Label | Matched hostname | HTTPS GET / | Representative request |
| --- | --- | --- | --- |
| AI | ai.rec.test | 200 | GET /gameai/user/access → 401 |
| API | api.rec.test | 404 | GET /api/versioncheck/v4?v=20230414 → 200 |
| Accounts | accounts.rec.test | 200 | GET /account/me → 401 |
| Auth | auth.rec.test | 404 | POST /connect/token → 415 |
| CDN | cdn.rec.test | 200 | GET /config/LoadingScreenTipData → 200 |
| CMS | cms.rec.test | 404 | No non-root route in pinned inventory |
| Cards | cards.rec.test | 200 | GET /iam/me/channels/Announcements → 401 |
| Chat | chat.rec.test | 200 | GET /thread/1/message → 404 |
| Clubs | clubs.rec.test | 404 | GET /club/1 → 404 |
| Commerce | commerce.rec.test | 200 | GET /purchase/v1/hasspentmoney → 200 |
| Data | data.rec.test | 404 | No non-root route in pinned inventory |
| Discovery | discovery.rec.test | 200 | GET /sections/bulk → 200 |
| Econ | econ.rec.test | 404 | GET /api/influencerpartnerprogram/influencers → 404 |
| Geo | geo.rec.test | 404 | No non-root route in pinned inventory |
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
| RoomieIntegrations | roomieintegrations.rec.test | 404 | No non-root route in pinned inventory |
| Rooms | rooms.rec.test | 200 | GET /rooms/13 → 200 |
| Storage | storage.rec.test | 200 | GET /openapi.json → 404 |
| Strings | strings.rec.test | 404 | No non-root route in pinned inventory |
| StringsCDN | strings-cdn.rec.test | 404 | No non-root route in pinned inventory |
| Studio | studio.rec.test | 200 | GET /cloud-builds → 400 |
| Thorn | thorn.rec.test | 404 | No non-root route in pinned inventory |
| Videos | videos.rec.test | 404 | No non-root route in pinned inventory |
| WWW | www.rec.test | 404 | GET /privacy → 404 |

## Failure evidence

In the first supplied run, Patch reported the ns redirect. Unity logged a null reference, three Invalid URI scheme construction failures and notebook. A later KeyNotFoundException did not name the dictionary or key. In the other run a socket reported Connection refused. Neither excerpt shows a completed discovery response with parsed values. The redirect message only shows a URI rewrite. A refusal alone does not identify a certificate fault.

[RecFlare Patch](https://github.com/recflare/patch/blob/main/Patches/SendRequestPatch.cs) and the supplied KromaRec-Patch 0.7.0 hook operate at BestHTTP request dispatch. The latter rewrites the official ns host, scheme and port. It cannot verify that a later API request was successfully constructed before dispatch. No response handler can fix a request which was never sent. See [the protocol](DISCOVERY-PROTOCOL.md) for discriminating tests.
