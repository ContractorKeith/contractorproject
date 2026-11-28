# ADR 0009: Baselines

Status: accepted
Date: 2026-11-28

## Context

A baseline is an immutable named snapshot of a job's leaf schedule. One baseline
per job is the comparison default that the Gantt compares against. Jobs keep
changing after a snapshot: leaves gain children, tasks are deleted, and a
database can be edited by hand.

`docs/DATA_MODEL.md`, "`baselines` and `baseline_tasks`", states the model:
immutable rows, one default per job enforced by a partial unique index, the
first baseline becoming the default. `docs/GANTT_READ_MODEL.md` states the
comparison rules. This ADR records the rules that are not there.

## Decision

- `domain::Baseline` is an immutable named snapshot. Task rows live in
  `baseline_tasks`, and exactly one baseline per job may be the comparison
  default.
- `create_baseline` in `storage.rs` auto-defaults the new baseline whenever the
  job has no current default, not only for the first baseline. A hand-edited,
  default-less state then repairs itself on the next create.
- `set_baseline_comparison_default` in `storage.rs` clears the other defaults
  first, so the single-default index never sees two set.
- Re-selecting the baseline that is already the default is a legal, audited
  command. It changes nothing in the snapshot but still bumps the job version.
  Test: the comparison-default test in `src-tauri/tests/baseline_persistence.rs`.
- `get_schedule` in `application.rs` loads the default baseline and compares only
  against leaves that are currently non-summary. A baseline row whose task later
  became a summary (children were added) or was deleted is dropped before the
  join, so `join_baseline`'s `UnknownBaselineTask` stays a defensive invariant.
  Summaries stay derived-only, and a newly added child absent from the snapshot
  reports a null comparison. Test:
  `get_schedule_drops_a_baseline_row_for_a_task_that_became_a_summary`. Stated in
  `docs/GANTT_READ_MODEL.md` (baseline comparison).

## Consequences

- A baseline never changes after creation, so a stale row is dropped at read
  time, never repaired in place.
- Any new reader of baseline rows must apply the same non-summary filter or
  expect `UnknownBaselineTask`.
