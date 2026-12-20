# KromaRec 0.11.0 · First failed startup stage

**Windows PC 20230414, Patch 0.7.6.** The first documented failure occurs while the native HTTPS client handles the certificate for Discovery. The client never accepts a directory in that attempt. The precise rejection condition remains unknown. Updating Axum cannot change an earlier certificate decision at the TLS endpoint.

## Sequence from the supplied native capture

Line numbers are local to each source log. The release excludes raw logs, user data and certificates.

| Evidence | What it establishes | What remains open |
|---|---|---|
| Loader 14–19 | Plugin loaded. The Discovery request carries LJBCIDKNONH at dispatch and completion. The manager has a separate TimeValidVerifyer. | Which policy actually decided the connection and why |
| Loader 20–21 and Unity 700–702 | Transport failure, directory rejected, BouncyCastle handshake and certificate processing with user_canceled(90). No native HTTP status or JSON response is established. | Certificate chain delivered for that SNI, trust inputs and exact decision in the request verifier |
| Unity 727–1009 and 1040 | Invalid scheme, request construction failures, then notebook. | An unavailable directory can leave a relative URI unresolved. An independent URI defect requires a successful native directory first. No HTTP 404 is recorded for these attempts. |
| Unity 1089 | Another alert 90 accompanies summer. | The label alone cannot identify a backend endpoint. |
| Unity 1103–1203 | Shutdown begins before Voice and PUN disconnect errors and null references at 1105 and 1133. | Cleanup errors are secondary in this trace. The trigger for exit and any earlier null references need separate evidence. |

The supplied managed HTTPS, TLS 1.2 and CRL checks passed previously. They exercise a different verification path. [TLS alert 90](https://datatracker.ietf.org/doc/html/rfc5246#section-7.2.2) does not identify a missing root, revocation failure, hostname mismatch or pinning rule. No evidence proves an exclusively client-side fault. The included backend fixes reproduce independently after HTTP becomes available.

## Next supported client test

1. Keep the existing Easy-RSA deployment and current platform, account, anti-cheat and trust policies. Point the RecNet NameServer at https://ns.rec.test with Allow Local HTTP false. Use the existing HTTPS port if different. Ensure Caddy serves that SNI and the intended leaf and intermediate chain. The wildcard covers one service label. Use the apex only with explicit certificate coverage.
2. Launch one authorized Windows installation normally. Compare the native request's origin and certificate chain with the already successful managed request. Correlate timestamps with the proxy and the backend's fixed startup labels. Record only the stage, scheme, port, path template, status and sanitized decision category. Avoid bodies, headers, query strings, account IDs and credentials.
3. If the handshake still aborts, identify the supported trust configuration and rejection category of the actual request verifier. A manager-level setting alone has no demonstrated effect. No supported way to extend this verifier's trust roots was established. Stop there if the policy rejects the deployment. Never substitute an accept-all callback, suppress revocation or downgrade authenticated traffic.
4. Only after a native GET / on ns returns a validated directory, measure absolute API URI construction and the three startup requests. On failure the patch should stop dependent requests until a validated directory exists. Make cleanup safe for uninitialized Voice and PUN objects. These are client requirements, not changes made here.
5. Next verify native login, Orientation, Dorm, admission and movement on two machines using [the acceptance procedure](compat/multiplayer.md). Keep this run distinct from synthetic traffic.

No changes to Windows code, certificates or the deployed host were made.
