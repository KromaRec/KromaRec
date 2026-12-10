# Verified recovery bundle

For the manual Alpine deployment run as the database owner from the original installation directory. Set NEW to the absolute path of the staged, checksum-verified 0.10.6 directory. Confirm KROMAREC_DB resolves to your existing database and no stale exports override the file. For OpenRC use /var/lib/kromarec as working directory and /etc/kromarec/server.env as cfg. Use the actual installed executable path. Preserve Caddy, OpenRC, assets and Luxon configuration separately. Avoid copying a live SQLite file directly.

```sh
cfg=/home/server/KromaRec/server.env
"$NEW/bin/kromarec" check-config --config "$cfg"
"$NEW/bin/kromarec" backup --config "$cfg"
```

Set b to the absolute backup directory printed by the successful command. The SQLite backup includes committed WAL data. Before upgrading, finish this bundle using a final snapshot after stopping writers.

```sh
(
  set -eu
  umask 077
  cd "$b"
  sha256sum -c SHA256SUMS
  test ! -e server.env
  cp "$cfg" server.env
  cp /usr/local/bin/kromarec kromarec.previous
  chmod 600 server.env
  cmp "$cfg" server.env
  sha256sum server.env snapshot.sqlite3 kromarec.previous >SHA256SUMS
  sha256sum -c SHA256SUMS
)
```

Keep this directory private, off the public CDN and outside the repository. Retain an independent secure copy before changing a production host.
