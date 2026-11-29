# Continuing from KromaRec 0.10.5

Start from the verified Linux ZIP. The backend and the Windows patch have independent versions. Build tools for the patch are test dependencies only. Read docs/verification-0.10.5.md for the exact input artifact, compiler, results and resource measurements.

## Where the changes live

- src/avatar.rs and migrations/010.sql implement the legacy worn-avatar and saved-slot contracts. Keep the public render projection to its four documented keys. Do not expose the full account document to other players. Preserve JSON-in-string fields when changing the wardrobe code.
- compat/avatar contains the pinned public JSON metadata and its upstream MIT notice. The binary serves the default inventory without a DB read or decoding the full catalog per request.
- src/accounts.rs handles literal-prefix username search, multipart bulk IDs and self-profile mutations. src/notify.rs sends the owner DTO only to its account. Other connected accounts receive the public projection.
- tools/release_checks.py and tools/rooms_smoke.py cover owner isolation, overwrite, limits, live delivery and restart. tools/route_audit.py checks reference anchors and records separate per-route implementation, sample and native statuses. Keep the historical TSV entries and pinned reference.
- SQLite schema 10 requires a schema 9 snapshot for rollback to 0.10.4. Follow docs/BACKUP.md and docs/UPGRADE.md.

## Next acceptance evidence

1. Recheck normal Steam launch and trust for discovery on the authorized Windows PC. Use the 0.3.2 preflight, actual service names, local public CA and matching region / Realtime AppId. Retain the original security and certificate checks.
2. Record the first failing native host, method, path template and status, or the TLS stage if HTTP was never reached. Redact account identifiers, credentials, cookies and tickets. The native device-ID contract is still unresolved.
3. After login, capture which avatar generation, catalog and wardrobe requests the 20230414 client actually uses. Preserve version distinctions. The bare outfits read endpoints also appear in documentation for later clients. Owned purchases, gifts, broader inventory grants and the newer outfit write/perk model need separate evidence and implementations.
4. Check scene rendering in Orientation and each private dorm, then put two accounts in the same RecCenter instance. Verify that each screen shows the other player, both directions of movement and a supported interaction, and that a rejoin preserves the session. Retain timestamps and sanitized results. Prior transport tests do not establish any of these native outcomes.
