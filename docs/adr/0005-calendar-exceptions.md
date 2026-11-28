# ADR 0005: Calendar exceptions

Status: accepted
Date: 2026-11-28

## Context

A job's working calendar has a weekly pattern plus dated non-working days
(holidays, weather closures). The weekly pattern is cheap to compute in closed
form. Exceptions break that, so the scheduler corrects the closed form with a
bounded list of exceptions. Exceptions also have to be stored in exactly one
place and bounded at every entry point.

`docs/SCHEDULING.md`, "Dated calendar exceptions", states the scheduling
semantics, the validation limits, and the pre-start behavior. `docs/DATA_MODEL.md`,
"Calendar (implemented)", states the storage split. This ADR records the rules
behind those sections.

## Decision

Semantics (`src-tauri/src/scheduling.rs`):

- `WorkingCalendar::exceptions` holds dated non-working civil days. Every
  traversal treats each one exactly like a weekly non-working day. The field is
  serialized only when non-empty, so a calendar without exceptions stays
  byte-identical to the weekly-only form. Persisted exceptions live in the
  `calendar_exceptions` table, not in `calendar_json`.
- `MAX_CALENDAR_EXCEPTIONS` (4000) bounds every day scan and every
  exception-correction loop. The cap number is in `docs/SCHEDULING.md`; the
  reason is recorded here.
- `CalendarMath::new` precomputes the sorted weekly offsets of every exception
  that lands on a working weekday, relative to the first working date (offset
  0). Exceptions before that date get negative offsets, so backward
  normalization and negative-offset traversal agree with the forward direction.
- `CalendarMath::working_date_after` maps a 0-based working-day offset to a
  civil date. It uses the weekly closed form as a lower bound, then corrects over
  the exception list. Output is byte-identical when no exception lands on a
  working weekday.
- In the negative regime, `working_date_after` counts exceptions against the
  zero boundary. The correction list can hold negative offsets, so the count in
  `[0, weekly)` or `[weekly, 0)` is measured from zero.
- In the positive regime, each working exception in `[0, answer)` pushes the
  answer one weekly slot later. The fixpoint is monotone and bounded by the
  exception count.
- `CalendarMath::working_offset_for_date` takes a working date, so no exception
  equals its offset. At or after the first working date it subtracts the working
  exceptions in `[0, weekly)`. Before it, it adds back the pre-start exceptions
  in `[weekly, 0)`. This keeps the negative regime consistent with
  `working_date_after`. `docs/SCHEDULING.md` states that the two regimes agree;
  the formulas are recorded here.
- An exception before the schedule start does not move the forward schedule, but
  backward and negative-offset normalization still honor it. Test:
  `an_exception_before_the_schedule_start_leaves_the_forward_schedule_unchanged`
  in `src-tauri/tests/calendar_exceptions.rs`. Stated in `docs/SCHEDULING.md`.

Storage and validation (`src-tauri/src/storage.rs`, `application.rs`):

- The v9 `calendar_exceptions` table is one row per (job, civil date) and is the
  single source of truth. Every scheduler-input loader merges its rows into the
  `WorkingCalendar`. It is kept out of `calendar_json` so rows written before v9
  stay valid under serde defaults.
- `update_schedule` strips any exceptions the client attached before validating
  and serializing the calendar, so `calendar_json` never becomes a second,
  unvalidated source. `validate_proposed_schedule` merges the persisted
  exceptions back in: the sorted canonical dates of the table, plus or minus the
  candidate date for a `CalendarException` edit. Test:
  `src-tauri/tests/calendar_exception_persistence.rs` checks that `calendar_json`
  carries no exceptions.
- `add_calendar_exception` in `storage.rs` enforces the per-job cap inside the
  transaction. It must hold even when the schedule cannot compute (for example a
  job with no start), where the scheduler's own cap is never reached.
- `add_calendar_exception` in `application.rs` enforces the 2000-2100 year range
  at the boundary, whether or not the schedule can compute. An out-of-range date
  must never be staged, because it would later fail backup verification for the
  whole database.
- `src/App.tsx` sends only the weekly-calendar fields when saving schedule
  settings. Dated exceptions belong to the add and remove commands, so the UI
  omits them instead of relying on the server to strip them. See ADR 0013.

## Consequences

- Exceptions have one write path (the audited add/remove commands) and one read
  path (the loaders that merge the table).
- The cap and the year range exist in two places (the scheduler and the
  command boundary). They must change together.
- Any new calendar traversal must go through `is_working_date` or the corrected
  offset helpers, never the bare weekly closed form.
