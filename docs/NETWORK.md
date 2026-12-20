# Networking in 0.11.0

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
  done <config/loopback.env.example >local.env
  ./bin/kromarec check-config --config ./local.env
  exec ./bin/kromarec start --config ./local.env
)
```

In another terminal run `curl --noproxy '*' -H 'Host: ns.rec.test' http://127.0.0.1:8080/`.
Expect 33 HTTP origins. Use ws://notify.rec.test:8080/hub/v1 for SignalR.
Signup is off by default. Allow temporary signup only in this isolated test environment.

For the isolated LAN install use config/local-http.env.example in place of
config/loopback.env.example above. Run from /home/server/KromaRec and ensure
development.sqlite3 is a fresh disposable database. Do not overwrite any existing
configuration or copy production credentials. The example uses these values.

```ini
KROMAREC_NETWORK_MODE=local-http
KROMAREC_DOMAIN=rec.test
KROMAREC_BIND=192.168.1.219:8080
KROMAREC_HTTP_CLIENT=192.168.1.206
KROMAREC_DB=/home/server/KromaRec/development.sqlite3
KROMAREC_ASSETS=/home/server/KromaRec/assets
KROMAREC_PHOTON_REGION=eu
KROMAREC_PHOTON_GATE_ADDR=127.0.0.1:8081
```

Restrict TCP 8080 at the firewall to that one PC. Local diagnostics can use the
server's own IP. Never forward port 8080 or expose the gate. Use private DNS
for ns.rec.test and the 33 origins. From the test PC check
`curl.exe --noproxy "*" http://ns.rec.test:8080/`. On loopback omit KROMAREC_HTTP_CLIENT.

Patch 0.7.6 ships with HTTPS by default. For this isolated test only set
`RecNet NameServer Host = http://ns.rec.test:8080` and `Allow Local HTTP = true` under [Server].
Keep Disable Telemetry enabled. Use the normal authorized startup sequence.
Set KROMAREC_TRACE_STARTUP=true temporarily on the backend to record fixed
labels (gameconfigs, amplitude, gamesight) and statuses. Disable after testing.
An absent trace can mean a failure before HTTP. Capture the first sanitized
client error and time. Managed tests cannot prove native request construction.

## HTTPS and WSS for clients

Use config/server.env.example and the installation instructions. Set KROMAREC_NETWORK_MODE=https-proxy,
KROMAREC_BIND=127.0.0.1:8080, your own DNS suffix and external KROMAREC_HTTPS_PORT (default 443).
The proxy on the same trusted machine must terminate TLS, reject plaintext before login,
preserve Host and WebSocket upgrades, and overwrite X-Forwarded-Proto with the actual protocol.
Exactly one https value is required. Forwarded host and client IP assertions never control
routing, identity or permissions. Do not share the machine with untrusted local processes.
Existing loopback configs without a mode still advertise HTTPS and accept absent protocol
headers for old direct probes. Select strict https-proxy explicitly before publishing.

For existing Easy-RSA deployments see [the Caddy example](../packaging/Caddyfile.easyrsa.example). Match the current leaf chain and key paths. Keep Caddy's existing trust model. Ensure ns and every advertised service resolve on the client and are covered by the certificate. For the full profile this includes all 36 labels. See the [native limitation](../ROOT-CAUSE-ANALYSIS.md).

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
