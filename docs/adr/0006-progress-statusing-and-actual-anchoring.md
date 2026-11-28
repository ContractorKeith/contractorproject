# ADR 0006: Progress statusing and actual-instant anchoring

Status: accepted
Date: 2026-11-28

## Context

Progress statusing adds a data date, per-leaf percent complete, and actual
start and finish dates. A started leaf's start and a complete leaf's dates are
facts, not plans. Day-boundary offsets cannot represent them reliably, because
an offset at a day boundary can mean either the end of one working day or the
start of the next.

`docs/SCHEDULING.md`, "Data date and progress", states the validation and
normalization rules and the retained-work rules. This ADR records the reasons
behind the anchoring choices and the code they govern.

## Decision

- `derive_task_instants` (the `Complete` arm) and the `directly_violated` loop
  in `calculate_schedule_with_progress` anchor a complete leaf on its stored
  actual instants. They do not re-derive from offsets: offsets are ambiguous at
  day boundaries and are not clamped to schedule start. `docs/SCHEDULING.md`
  states that actuals may fall before schedule start; the anchoring reason is
  recorded here.
- In the backward pass of `calculate_schedule_with_progress`, a started
  predecessor imposes no late bound through SS or SF edges. Its start is an
  immovable actual, which mirrors the retained anchor in the forward pass.
  Stated in `docs/SCHEDULING.md`, "Data date and progress".
- `ProgressSet::new` compares normalized civil instants when it checks that an
  actual start does not follow an actual finish. A start that rolls forward past
  a finish that rolls back (weekend actuals, for example) is an inversion the
  raw-date check cannot see. Stated in `docs/SCHEDULING.md`, "Data date and
  progress".
- Tests in `src-tauri/tests/scheduling.rs` pin the consequences:
  - Actuals on the working day before schedule start are anchored on the stored
    actual instant, not on an offset that lands on the wrong day.
  - An in-progress leaf with an SS successor under a tight FNLT keeps the same
    float as the no-link control and is not critical.
  - A complete successor imposes no late bound, so the predecessor falls back to
    the project-finish anchor.
  - An in-progress leaf with a tight-deadline SS successor has the project
    finish as its limit. Switching the same edge to FS names the successor.

## Consequences

- Anything that reads dates for a started or complete leaf must use the
  anchored instants, not offsets.
- New dependency types or anchors have to say how they treat a started
  predecessor, and add a test next to the ones above.
