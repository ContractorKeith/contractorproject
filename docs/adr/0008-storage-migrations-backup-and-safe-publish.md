# ADR 0008: Storage migrations, backups, and safe publishing

Status: accepted
Date: 2026-11-28

## Context

`src-tauri/src/storage.rs` owns the SQLite file. Users hand it files it did
not create (a backup picked from disk, a database for an import tool), and it
writes files other tools read. Two risks follow: migrating or overwriting a
file that is not ours, and trusting stored text that was edited by hand.

`docs/DATA_MODEL.md`, "Verified local backups" and "Clean-directory restore
verification", and `docs/LOCAL_RECOVERY_MILESTONE.md` sections 2 and 3, state
the backup and restore contract. This ADR records the rules behind them and the
other storage rules the comments carried.

## Decision

Migrations:

- The `migrate` function adds the data-date and progress columns as nullable. A
  NULL percent means unstatused (0 with no actuals). Canonical `YYYY-MM-DD` text
  is validated on write.
- The v9 calendar-exceptions table is described in ADR 0005.
- `verify_backup` requires the base tables at every version. The baseline tables
  are required only from v7, so exact v4-v6 snapshots still verify unchanged.

Read-only preflight:

- `verify_backup` opens a completed snapshot read-only and never runs the
  migration path, so verification cannot change a user-selected backup.
- Preflight of an untrusted file uses a read-only connection and happens before
  any target or staging directory exists, so the input is never migrated or
  activated. This applies to `restore_verified_backup_into_fresh_app_data`.
- `verify_existing_project_database` is the read-only check for operator tools
  that must reject foreign databases before calling `ApplicationService::open`,
  whose normal path may migrate.
- `verify_backup` reads bounded counts from the core domain tables. They prove
  the tables are readable without putting customer or job content in the result
  or the error.
- `verify_v5_constraint_domain`: for v5, schema shape is not enough. Constraints
  are canonical inputs, so they must parse as leaf values before an untrusted
  snapshot can be copied into an owned target.

Canonical round-trips:

- `verify_v7_baseline_domain` round-trips each stored instant, so non-canonical
  text such as `2026-8-1T5:00:00` is rejected. Baseline comparison joins these
  strings against serialized instants. It uses the same canonical parser
  `get_schedule` uses.
- `load_calendar_exceptions` requires the same canonical round-trip. A
  hand-edited near-duplicate such as `2026-8-1` then surfaces as corrupt stored
  data, not as a confusing duplicate-exception error at schedule time.
- A hand-edited non-canonical baseline instant must reach the caller as typed
  invalid-stored-data from the read path, never a panic. Test:
  `get_schedule_rejects_a_corrupt_baseline_instant_without_panicking` in
  `src-tauri/tests/baseline_persistence.rs`.

No-clobber publishing:

- `create_verified_backup_with` writes to a private, unverified file that is
  never published in place. It avoids a rollback-journal sync in File
  Provider-managed folders. Durability comes from `sync_all` after the backup
  completes.
- `publish_incomplete_backup` publishes only after validation. A same-directory
  hard link is an atomic no-clobber create, so an independently created
  destination is never overwritten or removed.
- `reserve_fresh_restore_target` claims a fresh target directory atomically.
  `symlink_metadata` deliberately treats a dangling symlink as existing, and
  `create_dir` closes the check/create race without replacing a contender's
  directory.
- `cleanup_empty_restore_reservation` removes a reservation only while it is
  empty. Before publication the operation owns no canonical database names in
  that directory.
- `schedule_export::write_new_export` writes a fully staged export to a new
  path and never replaces an existing file. The staging file sits in the
  destination directory, so hard-link publication is atomic and cannot expose a
  partial export.

Audit:

- `create_verified_backup` in `application.rs` is a storage operation, not an
  audited domain command. It writes no `command_log` row. Stated in
  `docs/DATA_MODEL.md`, "Verified local backups".

## Consequences

- Every new schema version must teach `verify_backup` its tables and its domain
  checks, or exact snapshots of that version stop verifying.
- Any code that opens a file it did not create must probe it read-only first.
- Stored text that is meant to be canonical is parsed and re-serialized on load;
  loose parsing here would hide hand edits.
