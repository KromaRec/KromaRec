#!/bin/sh
# Supply a verified recovery bundle as described in docs/UPGRADE.md.
set -eu
umask 077
test "$(id -u)" = 0 || exit 1
test "$#" = 1 || { echo 'Expected absolute recovery directory' >&2; exit 1; }
case "$1" in /*) ;; *) exit 1;; esac
b=$1
cd "$(dirname "$0")/.."
dest=/usr/local/bin/kromarec
if pidof kromarec >/dev/null; then echo 'Stop KromaRec and Luxon first' >&2; exit 1; fi
sha256sum -c SHA256SUMS >/dev/null
# Verify the three fixed files, ignoring any unrelated paths in the bundle.
(cd "$b" && sha256sum server.env snapshot.sqlite3 kromarec.previous | cmp - SHA256SUMS)
cmp "$dest" "$b/kromarec.previous"
bin/kromarec --version
stage=$(mktemp /usr/local/bin/kromarec.XXXXXX)
trap 'rm -f "$stage"' EXIT
install -m 0755 bin/kromarec "$stage"
cmp bin/kromarec "$stage"
mv -f "$stage" "$dest"
echo 'Binary upgraded. Check configuration before starting.'
