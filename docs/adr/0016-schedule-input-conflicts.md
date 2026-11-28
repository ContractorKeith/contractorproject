# ADR 0016: Schedule-input conflicts are checked on the inputs, not the job version

Status: accepted
Date: 2026-11-28

## Context

The job version is one counter for the whole job. Baseline creates and
switches, calendar exceptions, and task edits all bump it. `update_schedule`
and `update_job_data_date` compared the caller's `expectedJobVersion` against
it, so an unrelated command between the start of a schedule-settings draft and
its save tripped a conflict. `ScheduleSettings` covered for that in the UI. It
kept the persisted values a dirty draft was based on (`scheduleBaseRef`,
`dataDateBaseRef`), quietly moved the draft onto each new job version when
those values had not changed, and re-based again in three more places so the
banner did not get stuck (issue #100).

## Decision

- `UpdateScheduleRequest` takes an optional `expectedScheduleInputs`
  (`scheduleStart`, `calendar`). `UpdateJobDataDateRequest` takes an optional
  `expectedDataDate`, where `null` means "I read no data date". When one is
  present, the store compares it with the persisted inputs inside the write
  transaction and ignores the job version. When it is absent, the old
  `expectedJobVersion` check applies unchanged.
- `null` is an expectation, never a stand-in for omission. Both keys of
  `expectedScheduleInputs` are required, so a payload that leaves out
  `scheduleStart` is rejected rather than read as "no schedule start".
  Omitting `expectedDataDate` keeps the job-version check; sending `null`
  asserts that no data date was read.
- The weekly calendar compares as a weekday set plus start and length.
  Calendar exceptions are not part of it: `update_schedule` never writes them
  (ADR 0005).
- A mismatch returns `ApplicationError::InputsConflict`, kind
  `version_conflict`, with the inputs that changed (`scheduleStart`,
  `calendar`, `dataDate`). It is `conflictingInputs` on the Tauri error and in
  MCP error data. Clients that already handle `version_conflict` need no
  change.
- `expectedJobVersion` stays required on both requests, so older clients and
  the MCP schema keep working. It is still checked as a positive integer.
- A successful write still bumps the job version once and writes one audit
  record. A rejected write changes nothing.
- `ScheduleSettings` keeps each draft as `{ basis, values }`. It sends the
  basis as the expected inputs and does not track job versions. The schedule
  draft and the data-date draft are stale separately: each one is stale when
  its basis no longer matches the persisted job, or when its own save was
  rejected. One banner shows while either is stale.
- "Refresh schedule" moves the basis to the reloaded values only for a draft
  that was stale when it was clicked, and keeps the pending values, so the next
  save of that draft overwrites on purpose. A draft that was not stale keeps
  its basis. If the reload shows another writer changed its inputs, the banner
  stays until a second refresh, so no draft is ever moved onto another
  writer's change without the banner having covered it.

## Consequences

- Baseline, exception, and task commands no longer block a schedule-settings
  save. Changing the same input does.
- The check compares values. If another writer changes an input and then
  changes it back (A to B to A), that is not a conflict: the persisted value
  equals what the user saw.
- A new schedule input written by these commands must be added to the
  comparison and to `conflictingInputs`. Tests:
  `src-tauri/tests/schedule_input_conflicts.rs`.
