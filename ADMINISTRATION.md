# Administration

Run as the service account, from the deployment working directory. Use the same configuration and environment for all checks. Commands require access only to the selected files and local sockets. No administrative network listener is added.

| Command | Meaning |
|---|---|
| kromarec or kromarec start | Foreground. SIGINT and SIGTERM request graceful stop. |
| kromarec --config /etc/kromarec/server.env check-config | Validate syntax, bind, gate, secret, paths, limits and discovery mappings without opening SQLite or listening. This cannot establish that keys match Luxon. |
| kromarec status | Two-second local HTTP socket timeouts. Checks the running server's status JSON and version on the configured ns host. Fails for a stopped server, older version lacking the route, or unrelated HTTP service. |
| kromarec doctor | Adds read-only SQLite integrity and foreign-key checks, gate TCP reachability and Linux local sockets for the configured web port and UDP. Missing optional sockets are advisory. Socket presence cannot establish external connectivity or authentication. |
| kromarec backup | Uses the SQLite online backup API. Creates a unique 0700 sibling directory, reopens and checks the snapshot and verifies SHA-256. A failed run can leave an incomplete directory. Use only successfully verified snapshots. The snapshot contains user data. Back up configuration and keys separately. |
| kromarec routes | Embedded list of implemented and partial reference templates plus the local status route. The full classification is in compat. |
| kromarec --version | Backend version. Use file bin/kromarec and SHA256SUMS to identify the target and exact build. |
| kromarec --help | Usage and search order. |

## Launcher contract

At the configured ns origin, GET / returns 33 named service URLs by default or 36 with the recflare comparison profile using the configured scheme. GET /kromarec/status is a public KromaRec extension with service, version, client and database-enabled boolean. Status reveals no credentials or private database paths. GET on the API origin at /api/versioncheck/v4?v=20230414 returns VersionStatus 0 for the supported build. For HTTPS check certificate trust on each origin.

Use Auth POST /connect/token with form fields grant_type=password, account_id and password or grant_type=refresh_token and refresh_token. Rotate the stored refresh token after each successful grant. Accounts GET /account/me takes Authorization Bearer and returns accountId. Matchmaking GET /player/connection-info requires the same identity and supplies value.photonAuthToken, photonRealtimeAppId and photonRegion. Keep credentials out of URLs, screenshots and diagnostic logs. A revoked account cannot use an earlier access token to request a ticket.

See [multiplayer](compat/multiplayer.md) and [troubleshooting](TROUBLESHOOTING.md). Launcher 0.3.0 uses the service directory and version check. It can opt into the new version route independently. Client installers and Quest still require independent acceptance.
