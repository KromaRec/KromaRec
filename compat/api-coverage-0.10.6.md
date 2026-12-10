# KromaRec 0.10.6 API coverage

The pinned RecFlare registration count remains 689. Reference commit 86bdd02063629677f120916d5d419440e0aeee71. Compared with the verified 0.10.5 ZIP, implemented entries rose from 110 to 113, partial from 37 to 40, missing fell from 524 to 518. Four telemetry exclusions and fourteen upstream mounts remain. No previously partial entry was promoted to complete. The local ns status extension is outside this inventory.

| Origin | Implemented | Partial | Missing | Excluded | Mounts | Observed 404 |
|---|---:|---:|---:|---:|---:|---:|
| accounts | 13 | 2 | 10 | 0 | 0 | 11 |
| ai | 2 | 0 | 7 | 0 | 0 | 7 |
| api | 37 | 0 | 146 | 0 | 12 | 146 |
| auth | 1 | 3 | 15 | 0 | 0 | 15 |
| cards | 2 | 0 | 0 | 0 | 0 | 0 |
| cdn | 9 | 0 | 5 | 0 | 0 | 12 |
| chat | 1 | 0 | 27 | 0 | 0 | 27 |
| clubs | 1 | 0 | 39 | 0 | 0 | 40 |
| commerce | 2 | 0 | 8 | 0 | 0 | 8 |
| datacollection | 0 | 0 | 0 | 4 | 0 | 0 |
| discovery | 2 | 0 | 2 | 0 | 0 | 2 |
| econ | 8 | 0 | 91 | 0 | 0 | 91 |
| img | 1 | 0 | 2 | 0 | 0 | 2 |
| leaderboard | 1 | 0 | 5 | 0 | 0 | 5 |
| link | 1 | 0 | 1 | 0 | 0 | 1 |
| lists | 2 | 0 | 6 | 0 | 0 | 6 |
| match | 9 | 17 | 14 | 0 | 0 | 0 |
| moderation | 2 | 0 | 0 | 0 | 0 | 0 |
| notify | 1 | 1 | 6 | 0 | 0 | 6 |
| ns | 1 | 0 | 0 | 0 | 0 | 0 |
| platformnotifications | 1 | 0 | 4 | 0 | 0 | 4 |
| playersettings | 4 | 0 | 1 | 0 | 0 | 1 |
| roomcomments | 2 | 0 | 2 | 0 | 0 | 2 |
| rooms | 7 | 17 | 60 | 0 | 0 | 29 |
| storage | 1 | 0 | 4 | 0 | 0 | 4 |
| studio | 2 | 0 | 19 | 0 | 2 | 19 |
| www | 0 | 0 | 44 | 0 | 0 | 44 |

## Error investigation

671 anonymous probes gave 57 × 200, 3 × 400, 127 × 401, 1 × 403, 482 × 404, 1 × 415 and zero 5xx. The other 18 entries were skipped. Among the missing registrations, 472 returned 404 and 46 met an authentication gate. A 401 alone cannot prove dispatch. The remaining ten 404s hit lookup paths on a fresh database. The placeholders select absent usernames, clubs, rooms or CDN keys. No fallback success handler was added. Source line, probe method, path, MIME and sanitized errors are in [JSON](routes-0.10.6.json). [All registrations](routes-0.10.6.md) include 40 explicit sample assertions in the sweep. Broader authentication and stateful checks run separately.

| Existing path with an absent sample | Probe |
|---|---|
| accounts /account/username/:name | GET /account/username/1 |
| cdn /roomunityasset/:filename{.+} | GET /roomunityasset/1 |
| cdn /avatar/:asset{.+} | GET /avatar/1 |
| cdn /data/:id{.+} | GET /data/1 |
| cdn /invention/:dataBlob{.+} | GET /invention/1 |
| cdn /room/:dataBlob{.+} | GET /room/1 |
| cdn /sigs/:sigName | GET /sigs/1 |
| cdn /config/:name | GET /config/1 |
| clubs /club/:clubId{[0-9]+} | GET /club/1 |
| rooms /rooms/:roomId{[0-9]+} | GET /rooms/1 |

## New contracts

- Accounts PUT /account/me/profileimage and /account/me/bannerimage take imageName after bearer validation. Persist a relative image key, up to 512 bytes. Reject blank, traversal, URI and ambiguous escaped input. File upload, existence and ownership of external image files remain outside this contract.
- Match GET /player/qos returns an array of configured id and address pairs, empty without an operator probe. The pinned public external targets are omitted to avoid sending clients to third parties.
- Match POST /matchmake/v2/room/:roomId, /matchmake/v2/room/:roomId/:subRoomId and /matchmake/v2/player/:playerId share bans, capacity, visibility, reservations and invite handling. They accept typed JSON and return ErrorCode, CorrelationId and RoomInstance. One default entrance per local room. RecFlare documents v2 as a later client contract. No 20230414 trace requires it.
- The local ns GET /kromarec/status extension provides launcher-readable version information. Changing the configured HTTPS port affects advertised URLs, independently of the backend listener.

The source of truth for the tests is the packaged Rust and test code. The 33-host local routing comparison found no Caddy Host loss. Actual client failures still require the failing method, origin, path, status and sanitized timestamp.

