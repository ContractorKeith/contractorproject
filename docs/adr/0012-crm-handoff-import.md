# ADR 0012: CRM hand-off import

Status: accepted
Date: 2026-11-28

## Context

ContractorCRM hands an opportunity to ContractorProject as a versioned JSON
envelope. The `handoff-import` binary (`src-tauri/src/handoff_import.rs`) turns it
into a job. The envelope file is the whole interface between the two apps.
`docs/HANDOFF.md`, "ContractorCRM opportunity hand-off", and `docs/LOCAL_API.md`,
"Hand-off import (ContractorCRM envelope)", state the user-facing behavior.

## Decision

Idempotency (`storage.rs` `insert_handoff_job`, `application.rs`
`import_handoff_job`):

- A hand-off creates the job and its retry identity mapping in one transaction.
  The stable identity is the source opportunity. The fingerprint is the
  normalized content Project imports today (the opportunity name). Envelope
  timestamps and ignored fields do not affect retry matching.
- `import_handoff_job` creates the job once per source opportunity. Replaying the
  same imported name returns the existing job. Changed imported content for the
  same source identity is rejected without modifying either row. Stated in
  `docs/HANDOFF.md`.

Envelope and database safety (`handoff_import.rs`):

- ContractorProject never links against CRM code and never reads a CRM database.
  The envelope is versioned (`schemaVersion`) and additive within a major
  version. `Envelope` ignores unknown fields on purpose. Test:
  `unknown_fields_and_a_missing_kind_are_treated_per_the_contract` in
  `src-tauri/tests/handoff_import.rs`. Stated in `docs/LOCAL_API.md`.
- `guard_database` refuses to write into a database file this tool did not
  create. `--database` is "created if missing", so a path that does not exist is
  made fresh. An existing file is opened and migrated, which would stamp a
  ContractorProject schema into somebody else's SQLite file. So an existing file
  must already carry our schema at a version this build understands.
  `guard_database` opens it read-only, so a refusal never touches the file. Test:
  `a_foreign_database_is_refused_and_left_untouched`. Stated in
  `docs/LOCAL_API.md` and `docs/HANDOFF.md`.

## Consequences

- A CRM that changes the opportunity name for the same id gets a conflict, not a
  silent rename. The CRM owns resolving it.
- Adding imported fields later changes the fingerprint. Existing mappings must
  then be handled by a migration decision, recorded in a new ADR.
- The import tool shares its foreign-file check with the rules in ADR 0008.
