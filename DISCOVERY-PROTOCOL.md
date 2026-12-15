# RecNet discovery contract for KromaRec-Patch 0.7.1

Target client 20230414. This is a proposed integration contract tested against the available 0.7.0 managed URI validator. Native acceptance is pending.

## Wire contract

- RecNet discovery is GET / on the configured HTTPS apex or ns host. Use the same host for HTTP in an isolated .test network. The Discovery service listed inside the dictionary serves content. Its root is not the directory. Photon UDP 5058 is separate.
- Expect HTTP 200 without a redirect, application/json, UTF-8, no BOM and a top-level object with case-sensitive, unique string keys. No envelope, nested services or trailing slash on an origin. Cache-Control is no-store. Reacquire on environment change. JSON member order, Date, header case and transfer framing are not semantic.
- The [fixture](compat/recflare-ns-0.0.10.json) gives all 36 reference keys and HTTPS values for rec.example.com. The default minimal profile omits only BugReporting, DataCollection and GameLogs. The recflare profile advertises all 36 but those three names have no receivers. Do not send telemetry in either profile.
- The server constructs origins from validated aliases, configured DNS suffix and scheme. Local HTTP advertises the bind port, omitting 80. HTTPS advertises the external port, omitting 443. Preserve nondefault ports. The HTTP proxy hop on 127.0.0.1:8080 is internal. Do not derive URLs from forwarded host or client IP headers.
- Allow only approved DNS origins. Preserve HTTPS validation. In development allow HTTP only on explicitly configured local test origins. Reject userinfo, paths other than root, query, fragments and unsupported schemes in the directory. Never attach credentials to an unvalidated host.
- Parse the whole response before publishing a directory. On error identify the failed stage and fixed service label. Do not continue with a relative URI, a null map or an empty scheme. Do not infer the meaning of an obfuscated dictionary exception without a stack trace.

## Startup examples

For the isolated LAN use this Patch 0.7.0 configuration contract. Confirm the same keys in 0.7.1 before use.

```ini
[Server]
RecNet NameServer Host = http://ns.rec.test:8080
Allow Local HTTP = true
[Photon]
Region = eu
App Id Realtime = 7a6eafd9-8a49-47bd-98da-c743525a3e72
[Advanced]
Enabled Advanced Settings = true
Photon NameServer = 192.168.1.219
Photon NameServer Port = 5058
[Analytics]
Disable Telemetry = true
```

For HTTPS use https://ns.rec.test and Allow Local HTTP = false with a trusted certificate. Resolve ns and each advertised name on the client. Do not use 127.0.0.1 as the Photon address on a separate PC.

Resolve each relative path against the validated API origin, e.g. http://api.rec.test:8080. Keep the single api/ path component and preserve query encoding. Check the actual IL2CPP URI immediately before construction. Log only method, fixed service and route label, scheme, port and result.

| Method | Path | Expected response |
| --- | --- | --- |
| POST | /api/gamesight/event | 200 empty for normal input, discard locally |
| GET | /api/gameconfigs/v1/all | 200 JSON array, 455 settings |
| GET | /api/config/v1/amplitude | 200 disabled analytics keys and flags |
| GET | /api/config/v2 | 200 JSON, PhotonConfig.CloudRegion and ShareBaseUrl |
| GET | /api/versioncheck/v4?v=20230414 | 200 JSON, VersionStatus 0 |

Notifications is an HTTP(S) origin. Use POST /hub/v1/negotiate and upgrade /hub/v1 to WS(S) with authentication. Matchmaking supplies /player/connection-info with a valid bearer. The patched Luxon gate requires the signed ticket in Photon custom authentication and an authorized room reservation. The 0.7.0 Photon settings patch alone does not demonstrate ticket transmission. Keep gate and platform checks intact.

## Native comparison

1. On a private test server enable KROMAREC_TRACE_STARTUP=true temporarily. Run check-config with the same environment as the service. Confirm the displayed profile, API and ns addresses before starting.
2. On the Windows PC run `curl.exe --noproxy "*" -i http://ns.rec.test:8080/` for the HTTP profile. For trusted HTTPS use `curl.exe --noproxy "*" -i https://ns.rec.test/`. Check status, content type, API key and port. Curl success does not prove BestHTTP success.
3. Start the authorized client normally. Correlate the fixed startup ns GET discovery 200 line with a client completion callback. Verify JSON parsing and API resolution before looking for the three API calls. If the callback never receives the response, check DNS, proxy, trust, and TCP reachability first.
4. To isolate the key-count hypothesis, change only KROMAREC_DISCOVERY_PROFILE from minimal to recflare in the test config. Ensure the three extra local hostnames resolve under the same test zone. Restart the test backend and client. Compare the first failed stage. Restore minimal and turn off traces after testing.
5. Record timestamps, fixed route names, statuses and sanitized exceptions. Never log bodies, full query strings, account identifiers, access tokens, tickets or cookies.
