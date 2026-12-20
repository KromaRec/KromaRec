# Configuration in 0.11.0

Start with `kromarec` or `kromarec start`. One file is read. An explicit `--config FILE` wins and must exist. Otherwise the first existing file wins in this order.

1. `/etc/kromarec/server.env`
2. `./config/server.env`
3. `./server.env` (legacy manual installation)

Process environment variables override individual file values, even with empty strings. With no file, a complete environment still works. Use a fresh shell after an old manual export. Run from a trusted directory. All relative paths, including the config filename, database and assets, use the **process working directory**. The OpenRC example uses /var/lib/kromarec. Use absolute database and assets paths on servers. A wrong database path can create a fresh installation. Check the existing path and account counts before starting.

## Format

Use a regular UTF-8 file of at most 64 KiB. Accepts blank lines, CRLF, whole-line comments, optional `export `, uppercase KROMAREC_ keys, literal unquoted values and single or double quotes. A space before # begins a trailing comment. Single quotes keep dollar signs literal. Nested quoting, backslash escapes, multiline statements, command substitution, variable expansion, duplicate keys and shell programs are unsupported. Replace old expressions such as `$PWD/db` with an absolute path. Replace old `${...:?...}` guards with the actual existing saved literals in a private editor. Never regenerate the signing secret during an upgrade. The loader never runs the file. Protect it with 0600, or 0640 root:kromarec for OpenRC. Unknown KROMAREC_ variables are ignored.

| Setting | Default and use |
|---|---|
| KROMAREC_DOMAIN | rec.test, DNS suffix without scheme or port |
| KROMAREC_SUBDOMAINS | Optional single-quoted JSON, e.g. '{"discovery":"browse"}'. Keys are existing subdomains. Existing DNS and certificates must cover aliases. Patch 0.7.6 requires one label per alias and a multi-label domain. Only Moderation may share the effective API alias. |
| KROMAREC_HTTPS_PORT | 443. Set the actual external HTTPS port to advertise a non-default port in all service and ShareBaseUrl links. Ignored for local HTTP. |
| KROMAREC_NETWORK_MODE | local-http or https-proxy. See [Networking](docs/NETWORK.md) for legacy defaults and trust rules. |
| KROMAREC_DISCOVERY_PROFILE | minimal (33, default) or recflare (36, controlled comparison). See [protocol](DISCOVERY-PROTOCOL.md). |
| KROMAREC_BIND | 127.0.0.1:8080. Public and wildcard addresses are rejected. |
| KROMAREC_HTTP_CLIENT | Only for a private IPv4 LAN bind in local-http. Set one separate private test PC IP. Omit on loopback. |
| KROMAREC_DB | kromarec.sqlite3, parent directory must exist |
| KROMAREC_ASSETS | assets, must exist |
| KROMAREC_JWT_SECRET | Required. Keep at least 32 bytes of private signing material. |
| KROMAREC_PASSWORD_SIGNUP | false. Enable only during controlled local registration. |
| KROMAREC_TRACE_STARTUP | false. Fixed-label diagnostics. |
| KROMAREC_MAX_CONNECTIONS | 128, valid range 1–4096 |
| KROMAREC_PHOTON_GATE_ADDR | Absent disables transport authorization listener. Multiplayer requires 127.0.0.1:8081 and patched Luxon. |
| KROMAREC_PHOTON_GATE_KEY | Required with gate. Independent 64 hex characters shared only with patched Luxon. |
| KROMAREC_PHOTON_REALTIME_APP_ID | Required with gate. Use the same identifier in both client configurations. |
| KROMAREC_PHOTON_REGION | eu. Match Luxon's region. |
| KROMAREC_PHOTON_VOICE_APP_ID, KROMAREC_PHOTON_CHAT_APP_ID | Optional metadata. An ID alone supplies no service. |
| KROMAREC_QOS_ADDR | Optional IP:port of an operator-run latency responder. Leave unset unless one exists. The gate and Luxon ports are not QoS responders. |

## New manual installation only

From the extracted directory, use a private account with write access. This creates a fresh local file and refuses to overwrite either local configuration. Use the explicit path if a system configuration exists.

```sh
(
  set -euC
  set +x
  umask 077
  test ! -e server.env
  test ! -e config/server.env
  test ! -e kromarec.sqlite3
  jwt=$(openssl rand -hex 32)
  gate=$(openssl rand -hex 32)
  while IFS= read -r line; do
    case "$line" in
      KROMAREC_JWT_SECRET=*) printf 'KROMAREC_JWT_SECRET=%s\n' "$jwt" ;;
      KROMAREC_PHOTON_GATE_KEY=*) printf 'KROMAREC_PHOTON_GATE_KEY=%s\n' "$gate" ;;
      KROMAREC_DB=*) printf 'KROMAREC_DB=%s/kromarec.sqlite3\n' "$PWD" ;;
      KROMAREC_ASSETS=*) printf 'KROMAREC_ASSETS=%s/assets\n' "$PWD" ;;
      *) printf '%s\n' "$line" ;;
    esac
  done < config/server.env.example >config/server.env
)
./bin/kromarec check-config --config config/server.env
```

For a new system installation use the installed example and the same two-secret procedure, retaining the absolute paths in the example. The [installation guide](docs/INSTALL.md) covers service startup.
## Photon defaults for this and all future releases

Keep Europe (`eu`) as the permanent default. Use `KROMAREC_PHOTON_REGION=eu`,
Luxon 1.5 `Regions: [eu]` and KromaRec-Patch 0.7.6 `Region = eu` together.
The local client uses `NameServerHost = 192.168.1.219` and `NameServerPort = 5058`.
For a different LAN address, edit all three Luxon `external_address` entries
(UDP 5058, 5055, 5056) and the client host. Keep Photon Gate on 127.0.0.1:8081.
Existing explicit settings take precedence. Edit only the relevant lines in
server.env and config.yml, then restart KromaRec followed by Luxon.
Keep the existing RealtimeAppId, database and secrets unchanged.

