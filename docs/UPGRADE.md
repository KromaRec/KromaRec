# Upgrade and rollback for 0.11.0

From 0.10.9, 0.10.8, 0.10.7 or 0.10.6 EU, SQLite stays at schema 11. Use steps 1–4 below. Review [network mode](NETWORK.md) before switching. Replace wildcard binds with loopback. Keep the existing environment, database and secrets. For rollback to your previous schema 11 version stop both processes, restore the verified original binary and original protected configuration, keep the current schema 11 database and start KromaRec before Luxon. Database snapshot recovery below is only for an incompatible schema or data loss.

## Procedure for schema 10 or 11

Only for 0.10.5, the first configured start migrates SQLite from 10 to 11 in one transaction. Migration 011 adds two image key columns with legacy defaults. Existing avatars, outfits and rooms remain in the same tables. The older binary cannot open schema 11.

1. Extract to a fresh directory. Set NEW to its absolute path. Run `(cd "$NEW" && sha256sum -c SHA256SUMS)`. Read [CONFIGURATION](../CONFIGURATION.md). Preserve the original secrets and replace any shell expressions with resolved literals in a protected copy. Ensure the existing DB and assets paths point to the intended installation, especially after changing working directory. A configured database and JWT are required for normal service.
2. Make a verified [backup](BACKUP.md). Stop Luxon, then KromaRec, via OpenRC or the original foreground sessions. Check for other writers and take a final quiesced backup bundle. Keep the recovery path in b. The upgrade script targets /usr/local/bin/kromarec and checks the exact three-file manifest and previous executable. It does not change configuration or start services.
3. Run `doas sh "$NEW/packaging/upgrade-alpine.sh" "$b"`. If your old service used /usr/local/libexec/kromarec, preserve its script and binary, use that actual path for backup and replace that binary manually after checking hashes. To migrate to the new OpenRC layout, explicitly install the new binary under /usr/local/bin, copy the reviewed init script to /etc/init.d/kromarec and migrate private settings to /etc/kromarec/server.env first. Retire duplicate exports from the old conf.d file after verifying the new configuration.
4. For manual use in /home/server/KromaRec, run `kromarec check-config --config ./server.env` then `kromarec --config ./server.env`. Bare `kromarec` is sufficient when that file wins discovery. For OpenRC run `doas rc-service kromarec start`. Check status, doctor, existing records and trusted HTTPS. Start the matching patched Luxon last.

## Rollback from 0.11.0 to 0.10.9

For the default binary path, after stopping Luxon and KromaRec, use the protected backup directory b from BACKUP.md. Check the original is 0.10.9. Keep the current schema 11 database. Restore the original environment if you changed it. The upgrade script only swaps the binary.

```sh
(
  set -eu
  (cd "$b" && sha256sum -c SHA256SUMS)
  if pidof kromarec >/dev/null; then exit 1; fi
  stage=$(doas mktemp /usr/local/bin/kromarec.rollback.XXXXXX)
  doas install -m 0755 "$b/kromarec.previous" "$stage"
  doas "$stage" --version | grep -Fx 'KromaRec 0.10.9'
  doas mv -f "$stage" /usr/local/bin/kromarec
)
```

Return to step 4 using the original settings. Never restore an old snapshot merely to roll back a schema 11 executable.

## Snapshot recovery for data loss or incompatible schema only

Stop all writers. Set db to the absolute live database filename and b to the verified pre-upgrade bundle. The following commands assume the manual deployment, original server user and unchanged configuration. Preserve all subsequent writes for review. Restoring an earlier snapshot reverts later changes.

```sh
(
  set -eu
  umask 077
  (cd "$b" && sha256sum -c SHA256SUMS)
  test -f "$db"
  test "$(sqlite3 -batch -noheader -readonly "$b/snapshot.sqlite3" 'PRAGMA integrity_check;')" = ok
  test -z "$(sqlite3 -batch -noheader -readonly "$b/snapshot.sqlite3" 'PRAGMA foreign_key_check;')"
  saved=$(mktemp -d "$(dirname "$db")/kromarec-salvage-XXXXXX")
  for f in "$db" "$db-wal" "$db-shm" "$db-journal"; do
    if test -e "$f"; then mv "$f" "$saved/"; fi
  done
  cp "$b/snapshot.sqlite3" "$db"
  cmp "$db" "$b/snapshot.sqlite3"
  doas install -m 0755 "$b/kromarec.previous" /usr/local/bin/kromarec
)
```

Verify ownership, permissions and record counts. Restore the earlier service configuration from its private backup if changed. Restart with the previous version's original environment and service method, then Luxon. Keep the salvage directory until recovery is confirmed.
