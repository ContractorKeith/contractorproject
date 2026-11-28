# ADR 0010: Gantt read-model facts

Status: accepted
Date: 2026-11-28

## Context

`src-tauri/src/gantt.rs` projects the schedule into the versioned read model
that React renders (`docs/GANTT_READ_MODEL.md`, `src/types/gantt.ts`). ADR 0002
says React never calculates or persists schedule truth. The read model therefore
has to carry every fact the UI paints, and the Rust side has to reject inputs
that would make those facts wrong.

## Decision

- `GanttCalendar` carries rendering-only calendar facts. `working_weekdays` is
  the weekly working set in Monday-to-Sunday order. `exception_dates` are the
  job's dated non-working civil days, sorted and de-duplicated. React paints
  non-working shading from them and derives no schedule math. Stated in
  `docs/GANTT_READ_MODEL.md`, "Calendar facts (contract v6)".
- `build_gantt_read_model` rejects leaf constraint values on summaries. The
  scheduler derives a summary's violation state from its constrained descendants.
  Stated in `docs/GANTT_READ_MODEL.md` (`gantt_summary_constraint_invalid`).
- `build_gantt_read_model` computes the signed duration difference with
  saturating arithmetic, so a hand-edited absurd stored duration cannot panic or
  wrap.
- `derive_progress_statuses` gives every task completed, in progress, or not
  started. A leaf uses its own percent and actuals. A summary aggregates its
  direct children, so started work is never announced as "not started" when the
  duration-weighted percent floors to zero (partially started milestones, for
  example). Test:
  `summary_status_reflects_started_descendants_when_percent_floors_to_zero` in
  `src-tauri/tests/gantt_read_model.rs`. Stated in `docs/GANTT_READ_MODEL.md`,
  row contract.
- `derive_progress_statuses` iterates the tasks in reverse. Tasks are in
  deterministic hierarchy pre-order, so reverse order visits every descendant
  before its summary parent.
- `join_explanations` treats an explanation for a task outside the projection as
  unmatchable to a row. It can only appear as another task's missing
  explanation. A repeated id is the deterministic duplicate error. Stated in
  `docs/GANTT_READ_MODEL.md` (`gantt_explanation_missing`,
  `gantt_explanation_duplicate`).
- `join_predecessors` treats links as unique on (predecessor, type). Links of
  different types between the same pair are legal, matching the scheduler's
  dependency uniqueness. Links are emitted sorted by predecessor id, then
  `DependencyType` order (FS, SS, FF, SF). Stated in `docs/GANTT_READ_MODEL.md`
  (`gantt_predecessor_duplicate`).
- `GanttCalendarGap` in `src/types/gantt.ts` is a run of non-working civil days
  between a driver's reference date and the leaf's arrival date. Endpoints
  ascend, the count covers `[fromDate, toDate)`, and Rust serializes it as a
  plain untagged struct. Stated in `docs/GANTT_READ_MODEL.md` and
  `docs/SCHEDULING.md`, "Calendar gap".

## Consequences

- A new rendered fact needs a field in the read model and a Rust test. It does
  not get computed in TypeScript.
- Reordering the hierarchy projection away from pre-order breaks the reverse
  rollup in `derive_progress_statuses`.
- The read-model version in `docs/GANTT_READ_MODEL.md` is bumped for any shape
  change to these facts.
