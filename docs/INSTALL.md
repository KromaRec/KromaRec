# Linux x86-64 installation

Extract into a fresh trusted directory and run `sha256sum -c SHA256SUMS`. For existing installations follow [UPGRADE](UPGRADE.md). The package provides the static PIE musl backend in bin/kromarec and the glibc build in bin/kromarec-x86_64-linux-gnu.

Choose [direct local HTTP or external HTTPS](NETWORK.md) before starting. The OpenRC installation below uses the HTTPS proxy example by default.

For manual use follow [CONFIGURATION](../CONFIGURATION.md) then run `./bin/kromarec`. The current directory must be the one used for relative settings. Run a single backend instance.

## Existing Easy-RSA and Caddy

Keep the existing PKI. Compare packaging/Caddyfile.easyrsa.example with your current virtual host. Do not copy tls internal over an Easy-RSA site. Validate the existing file with `doas caddy validate --config /etc/caddy/Caddyfile` before an intentional change. No Caddy restart is needed for an unchanged upstream. The gate stays on 127.0.0.1:8081. For a trusted workstation run `python3 tools/https_preflight.py https://ns.rec.test --match-url https://match.rec.test` with the existing trust store. The optional --ca flag takes only a trusted public CA certificate. See [verification](../compat/verification-0.11.0.md) for all test commands.

## Alpine and OpenRC

On a new host with OpenRC, doas and openssl, run from the extracted directory.

```sh
doas sh packaging/install-alpine.sh
```

This installs the static backend, service account, assets, examples and service files. Existing backend installations are refused. It leaves the service stopped. For a new installation only, create a protected configuration with independent random secrets.

```sh
doas sh -euC <<'SH'
set +x
umask 077
test ! -e /etc/kromarec/server.env
test ! -e /var/lib/kromarec/kromarec.sqlite3
jwt=$(openssl rand -hex 32)
gate=$(openssl rand -hex 32)
while IFS= read -r line; do
    case "$line" in
      KROMAREC_JWT_SECRET=*) printf 'KROMAREC_JWT_SECRET=%s\n' "$jwt" ;;
      KROMAREC_PHOTON_GATE_KEY=*) printf 'KROMAREC_PHOTON_GATE_KEY=%s\n' "$gate" ;;
      *) printf '%s\n' "$line" ;;
    esac
done </usr/local/share/kromarec/server.env.example >/etc/kromarec/server.env
chgrp kromarec /etc/kromarec/server.env
chmod 0640 /etc/kromarec/server.env
SH
doas -u kromarec kromarec check-config --config /etc/kromarec/server.env
doas rc-service kromarec start
doas rc-service kromarec status
doas rc-update add kromarec default
```

Use `doas rc-service kromarec stop` and `doas rc-service kromarec restart` for maintenance. The service uses /var/lib/kromarec and logs to /var/log/kromarec/server.log. Keep the existing environment when upgrading. Review the [Caddy and LAN instructions](../TROUBLESHOOTING.md) and [Luxon setup](../compat/multiplayer.md) before connecting clients. The included Luxon binary targets glibc. The source build instructions for Alpine require a separate toolchain.
