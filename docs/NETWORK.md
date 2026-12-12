# Networking in 0.10.7

## Direct HTTP and WS for isolated tests

KromaRec serves HTTP directly. No local certificates, Caddy or tunnel are required.
Use a fresh extracted directory, a clean shell without exported KROMAREC variables,
a disposable database and unique test credentials. HTTP exposes passwords and
bearer tickets to observers on the network. Never reuse production accounts.

Run from the package root on a test host with ports 8080 and 8081 free.

```sh
(
  set -euC
  set +x
  umask 077
  test ! -e development.sqlite3
  jwt=$(openssl rand -hex 32)
  key=$(openssl rand -hex 32)
  while IFS= read -r line; do
    case "$line" in
      KROMAREC_JWT_SECRET=*) printf 'KROMAREC_JWT_SECRET=%s\n' "$jwt" ;;
      KROMAREC_PHOTON_GATE_KEY=*) printf 'KROMAREC_PHOTON_GATE_KEY=%s\n' "$key" ;;
      *) printf '%s\n' "$line" ;;
    esac
  done <config/local-http.env.example >local.env
  ./bin/kromarec check-config --config ./local.env
  exec ./bin/kromarec start --config ./local.env
)
```

In another terminal run `curl --noproxy '*' -H 'Host: ns.rec.test' http://127.0.0.1:8080/`.
Expect 33 HTTP origins. Use ws://notify.rec.test:8080/hub/v1 for SignalR.
Signup is off by default. Allow temporary signup only in this isolated test environment.

For a separate HTTP test PC, stop the test process and set KROMAREC_BIND=192.168.1.219:8080
and KROMAREC_HTTP_CLIENT to the actual single RFC1918 IPv4 address of the PC in local.env.
Restart using the last start command only. The server also allows its own IP for diagnostics.
Restrict TCP 8080 to that PC at the firewall. Use private DNS for rec.test and *.rec.test,
including ns and all 33 origins. Never forward this port or attach a tunnel to this mode.
HTTP requests with standard proxy forwarding headers are refused. IP filtering does not encrypt traffic.

KromaRec-Patch 0.5.4 EU still checks for HTTPS origins. Use HTTPS for that client.
Direct HTTP support covers compatible test tools and does not change Windows validation.

## HTTPS and WSS for clients

Use config/server.env.example and the installation instructions. Set KROMAREC_NETWORK_MODE=https-proxy,
KROMAREC_BIND=127.0.0.1:8080, your own DNS suffix and external KROMAREC_HTTPS_PORT (default 443).
The proxy on the same trusted machine must terminate TLS, reject plaintext before login,
preserve Host and WebSocket upgrades, and overwrite X-Forwarded-Proto with the actual protocol.
Exactly one https value is required. Forwarded host and client IP assertions never control
routing, identity or permissions. Do not share the machine with untrusted local processes.
Existing loopback configs without a mode still advertise HTTPS and accept absent protocol
headers for old direct probes. Select strict https-proxy explicitly before publishing.

Choose one proxy. Caddy is optional. For Caddy internal TLS see TROUBLESHOOTING.md.
For a public domain use a trusted certificate covering every hostname.
For optional Cloudflare Tunnel, adapt packaging/cloudflared.yml.example, configure DNS
for the apex and wildcard or each service, enable HTTPS-only access and WebSockets,
disable caching of API/auth responses, and leave the origin Host unchanged.
Validate with `cloudflared tunnel --config /etc/cloudflared/config.yml ingress validate`.
Verify discovery, signup with a test identity and WSS before allowing other users.
Do not log authorization, query strings, cookies or bodies. Never proxy TCP 8081.

## Luxon 1.5

Keep region eu and matching app IDs. The LAN example advertises 192.168.1.219 on
UDP 5058 (Name), 5055 (Master) and 5056 (Game). Update every external_address and
the client NameServer together if changing host or ports. Share only the matching
private gate key and loopback address with the patched Luxon process.

An HTTP tunnel does not publish native Photon UDP. A Cloudflare TCP application
requires client-side tooling and does not establish native Photon TCP support.
Prefer a private VPN with reachable advertised IPs. Public access would require a
separate reachable UDP path, firewall and NAT configuration for all three ports,
and validation of client transport encryption and admission before deployment.
Neither public UDP nor native Photon TCP has been verified.

[Published application protocols](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/routing-to-tunnel/protocols/) · [WebSockets](https://developers.cloudflare.com/network/websockets/)
