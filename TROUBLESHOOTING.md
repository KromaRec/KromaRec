# LAN, Tailscale and startup diagnostics

The following instructions cover HTTPS. For HTTP development or another proxy see [Networking](docs/NETWORK.md).

For server1 at 192.168.1.219 use private DNS mapping rec.test and *.rec.test to that address. Windows hosts files need individual names including ns.rec.test and the 33 advertised origins. For Tailscale, use private split DNS pointing to a reachable tailnet address, or a private subnet route for the LAN. Advertise a Photon address reachable from every client. Allow only the authorized LAN or tailnet peers on TCP 443 and UDP 5058, 5055 and 5056. Keep TCP 8080 and 8081 on loopback. Public forwarding is unnecessary.

Review packaging/Caddyfile.example and merge the site into your existing Caddy configuration. Validate it with `doas caddy validate --config /etc/caddy/Caddyfile` before reloading. A wildcard covers one DNS label. Keep the original Host and WebSocket upgrade. Install the verified public root certificate of your own Caddy authority in the client trust store after checking its fingerprint out of band. Its private key belongs only on the server.

On Alpine check `kromarec doctor`, `doas netstat -lntup` and the following from the server.

```sh
curl -fsS -H 'Host: ns.rec.test' http://127.0.0.1:8080/kromarec/status
doas curl --cacert /var/lib/caddy/.local/share/caddy/pki/authorities/local/root.crt --resolve ns.rec.test:443:192.168.1.219 https://ns.rec.test/kromarec/status
```

From Windows PowerShell with normal trust validation run

```powershell
Resolve-DnsName ns.rec.test
Test-NetConnection ns.rec.test -Port 443
curl.exe --resolve ns.rec.test:443:192.168.1.219 https://ns.rec.test/kromarec/status
$directory = Invoke-RestMethod https://ns.rec.test/
Invoke-RestMethod "$($directory.API)/api/versioncheck/v4?v=20230414"
Invoke-RestMethod "$($directory.Rooms)/rooms/13"
```

A successful forced address with failed normal lookup points to DNS. A certificate error precedes HTTP. Compare the exact path and Host directly and through Caddy for 404s. A root 404 can be expected. A 401 requires fresh local credentials, 403 indicates denied access, and 405 indicates an unsupported method on a recognized route. Check the negotiated SignalR URL on notify. A TCP test cannot verify UDP traffic. Use the authenticated Photon protocol or normal game startup, recording only time, hostname, method, sanitized route, status and stage. Avoid auth payloads and query strings. An earlier game run rejected the discovery certificate. Native trust and login still need retesting.
