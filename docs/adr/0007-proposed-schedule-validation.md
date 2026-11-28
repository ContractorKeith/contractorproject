# ADR 0007: Proposed-schedule validation during job setup

Status: accepted
Date: 2026-11-28

## Context

A contractor builds a job in steps: add work-breakdown rows, then durations,
then a start, a calendar, a data date, and progress. At most steps the job
cannot yet be scheduled. Validation must still reject edits that make a
schedule wrong, without blocking the normal order of setup or blaming an edit
for a gap it did not cause.

Writes go through `src-tauri/src/application.rs` and `storage.rs`.
`validate_proposed_schedule` in `storage.rs` runs the scheduler over the
inputs as they would be after the edit. `docs/SCHEDULING.md`, "Data date and
progress", states the progress rules. The setup-state rules below are not
stated there.

## Decision

- A `Schedule` edit may leave the job's schedule start unset during setup, but
  only while no data date or task progress is stranded behind it.
  (`validate_proposed_schedule`)
- Calendar exceptions may be staged during setup. With no schedule start there
  is nothing to schedule and nothing an exception could invert.
  (`validate_proposed_schedule`)
- A `Schedule` edit is not blamed for pre-existing invalidity, such as
  duration-less leaves added earlier in setup. When the current stored inputs
  already fail, a full proposed run would short-circuit on the same structural
  defect. So `validate_proposed_schedule` probes the statused leaves in
  isolation. They always have durations and stand alone, so the scheduler
  reaches its progress normalization. A progress-class failure in that probe is
  caused only by the calendar or start the edit chose, so it is still rejected.
- `update_task_duration` must not strand progress the scheduler would reject.
  Converting a task to a milestone (zero duration) is checked against persisted
  progress: a milestone accepts only 0 or 100 percent, and a complete milestone
  needs equal actual start and finish dates. (`storage.rs`)
- `update_task_progress` on a duration-less leaf returns a clear input error,
  not the scheduler's summary rejection. Clearing progress on such a task stays
  valid, because it removes progress. (`storage.rs`)
- `update_task_progress` in `application.rs` checks input shape only. The
  scheduler owns the cross-field progress rules (actuals against percent,
  milestone rules, data-date ordering), and they surface at the persistence
  boundary.
- `MAX_DEPENDENCY_LAG_MINUTES` (10,000,000) in `application.rs` is the largest
  absolute dependency lag a write may carry. Bounding it at the application side
  stops a pathological value from persisting and then failing every later
  schedule calculation with an out-of-range error. `validate_lag_bound` uses a
  range check, not `abs()`, because `i64::MIN.abs()` overflows.
- A client that omits `dependencyType` must deserialize and persist as FS
  end to end (the payload shape from before typed dependencies). Test:
  `add_dependency_request_json_defaults_missing_type_to_finish_start` in
  `src-tauri/tests/job_workflow.rs`. Stated in `docs/LOCAL_API.md`
  (`add_dependency`, `dependencyType?`).
- Schedule edits commit over pre-existing incomplete tasks. The ordinary setup
  flow adds rows before durations and keeps adjusting the schedule, so a
  duration-less leaf must not block that edit. Test:
  `schedule_edits_commit_over_pre_existing_incomplete_tasks` in
  `src-tauri/tests/progress_persistence.rs`.

## Consequences

- Setup order stays free. The cost is that a stored job can be unschedulable
  for a while, and every read path must cope with that.
- Each new setup-state rule needs a test that edits over an incomplete job.
- The lag bound is a second limit next to the scheduler's own range checks. If
  the scheduler's range changes, revisit `MAX_DEPENDENCY_LAG_MINUTES`.
