#!/bin/sh
# Stage a fresh installation. Upgrades require the explicit upgrade command.
set -eu
umask 077
cd "$(dirname "$0")/.."
test "$(id -u)" = 0 || { echo 'Run with doas' >&2; exit 1; }
test "$(uname -m)" = x86_64
test -f /etc/alpine-release
sha256sum -c SHA256SUMS >/dev/null
bin/kromarec --version
dest=/usr/local/bin/kromarec
if test -e "$dest" || test -e /usr/local/libexec/kromarec || test -e /etc/init.d/kromarec; then
    echo 'Existing installation found. Use packaging/upgrade-alpine.sh after backup.' >&2
    exit 1
fi
if ! id kromarec >/dev/null 2>&1; then
    addgroup -S kromarec
    adduser -S -D -H -G kromarec -h /var/lib/kromarec -s /sbin/nologin kromarec
fi
for d in /var/lib/kromarec /var/log/kromarec; do
    if ! test -d "$d"; then install -d -m 0750 -o kromarec -g kromarec "$d"; fi
done
install -d -m 0755 /usr/local/bin /usr/local/share/kromarec /etc/init.d /etc/conf.d
if ! test -d /etc/kromarec; then install -d -m 0750 -g kromarec /etc/kromarec; fi
install -m 0644 config/server.env.example config/local-http.env.example config/loopback.env.example packaging/cloudflared.yml.example packaging/Caddyfile.example packaging/Caddyfile.easyrsa.example /usr/local/share/kromarec/
install -m 0644 packaging/luxon.config.example.yml /usr/local/share/kromarec/
install -d -m 0755 /usr/local/share/kromarec/assets /usr/local/share/kromarec/assets/config
for src in assets/config/* assets/loading-screen-tip-data.json; do
    target=/usr/local/share/kromarec/$src
    if ! test -e "$target"; then install -D -m 0644 "$src" "$target"; fi
done
if ! test -e /etc/conf.d/kromarec; then install -m 0600 packaging/kromarec.confd /etc/conf.d/kromarec; fi
install -m 0755 packaging/kromarec.initd /etc/init.d/kromarec
install -m 0755 bin/kromarec "$dest"
echo 'Configure /etc/kromarec/server.env before starting. See CONFIGURATION.md.'
