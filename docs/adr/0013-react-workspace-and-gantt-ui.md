# ADR 0013: React workspace state, focus, and Gantt rendering rules

Status: accepted
Date: 2026-11-28

## Context

`src/App.tsx` holds the contractor workspace: job list, schedule settings,
baselines, calendar exceptions, and the Gantt. Rust owns every schedule fact
(ADR 0002, ADR 0010), so the UI's job is to keep drafts, focus, and scroll
steady while versions change, and to paint facts without color-only signals.

`docs/GANTT_TREEGRID.md` states the treegrid contract and the draft-rebase
behavior. `docs/GANTT_TIMELINE.md` states the timeline and shading contract.
`docs/DESIGN.md` section 184 states the shading look. This ADR records the rules
those docs leave out, grouped by area.

## Decision

### Workspace state and drafts

- After a job is created, `App` loads its hierarchy directly. The new record is
  authoritative even before the list query has seen it, so the first workspace
  opens.
- The schedule-load effect keeps the current projection mounted while a
  hierarchy or version refresh asks Rust for the next one. The active row and
  timeline position then do not jump.
- A successful command advanced the job version. The `applied` helper in the
  baseline and calendar-exception panel reloads the canonical snapshot, so the
  Gantt and list rebase onto it and no phantom conflict is left.
- A committed baseline create or switch is never reported as failed because the
  follow-up reload failed. The create handler clears the name field only after
  the reload succeeds.
- When `ScheduleSettings` saves, the job version advances. The save then
  re-baselines the dirty schedule draft, the persisted refs (`scheduleBaseRef`),
  and the data-date draft (`dataDateBaseVersion`). Missing any of them raises a
  phantom conflict banner on the fresh version, rebases against stale values, or
  wedges the banner until the component remounts. Draft rebasing for sibling
  commands is stated in `docs/GANTT_TREEGRID.md`, "Schedule-settings drafts and
  calendar exceptions".
- The schedule-settings save sends only the weekly-calendar fields. Dated
  exceptions belong to the add and remove commands (ADR 0005).

### Input handling

- The progress submit handler rejects a non-integer percent in the client, so a
  decimal never reaches Rust and comes back as an opaque serialization error.
- The add-dependency handler uses `parseSignedWorkingDayLag` to reject a
  non-integer lag, or a bare `-` that would coerce to NaN, before it reaches the
  store. Lag is signed working minutes. The store bounds the magnitude (ADR 0007).
- `workingDays` allows only floating-point residue when a stored integer minute
  value is shown as days and parsed again. Real fractional minutes cannot be
  stored, so they are rejected.
- The backup button's focus effect waits for React to re-enable the button before
  it restores focus to the native dialog's opener.
- `scheduleExport.ts` defers `URL.revokeObjectURL` by one turn. WebKit can consume
  an object URL after `click` returns. Cleanup is still guaranteed after a
  successful download.
- `visibleRows.ts` applies status filters to leaves only. A summary's status is a
  derived rollup, and including it would double-count or make a parent look like
  independently observed work. Search and filter behavior is in
  `docs/GANTT_TREEGRID.md`.

### Treegrid focus

- `GanttTreegrid`'s initial scroll uses a 28px fallback row height before CSS is
  measured. It repositions after measurement, so an offscreen selected task gets
  the mounted roving tab stop without taking document focus. Stated in
  `docs/GANTT_TREEGRID.md`.
- `onActiveTaskChange` follows the focused task id, including collapse-driven
  recovery to the nearest visible ancestor. It only notifies a sibling surface
  such as the explanation panel, and leaves the grid markup alone. The callback
  is held in a ref and the effect depends only on the focused id, so an inline
  lambda cannot re-fire or loop. Stated in `docs/GANTT_TREEGRID.md`,
  "Focus-follow explanation panel".
- `formatLocalDateTime` is shared with the explanation panel. The lockstep
  instant format between them is a contract.

### Timeline rendering

- Variance is elapsed time, not working time. `formatSignedCalendarDays` and the
  baseline start/finish variance label in `GanttTreegrid` express it in calendar
  days. Duration variance uses working days. Stated in `docs/GANTT_TREEGRID.md`,
  "Semantic contract".
- Dependency link nodes in `GanttTimeline` carry the type in their id (`pairId`),
  so different-type links between the same pair are addressable. Critical
  highlighting stays keyed by pair, because `criticalPath` carries no type. The
  critical-link rule is in `docs/GANTT_TIMELINE.md`, "Rendering contract".
- The timeline domain is anchored to civil-day boundaries: start floored to
  midnight, finish ceiled to the next midnight. Ruler ticks, grid rules, and
  shading then sit on the same columns. Bars keep their exact instant x and
  shift uniformly. Stated in `docs/GANTT_TIMELINE.md`, "Non-working-time shading".
- `MIN_SHADE_DAY_WIDTH` limits shading to zooms where a civil day is at least a
  set pixel width. Day, week, and month qualify, quarter does not. Adjacent
  non-working days always merge into one rect. Below the threshold, the
  non-working-run `useMemo` skips the civil-day scan over the whole domain.
  Stated in `docs/GANTT_TIMELINE.md`, "Zoom threshold".
- `.gantt-timeline__nonworking-layer` sits behind the ruler, grid, and bars. It
  is a flat 50% neutral fill with no hatch, shared by weekly and exception days.
  Exception rects carry an accessible label. Stated in `docs/GANTT_TIMELINE.md`.
- Under `forced-colors` the fill is stripped. Weekly runs get gray hairlines and
  exception runs get a dashed `CanvasText` outline, mirroring the baseline dashed
  treatment, so they stay perceivable and distinct. A browser test in
  `tests/browser/ganttTreegrid.pw.ts` covers it. Stated in
  `docs/GANTT_TIMELINE.md`, "Theme and forced colors".
- No fact is color-only. The progress overlay (`.gantt-timeline__task-progress`)
  is a darker fill, and progress is also visible `% Done` text in the treegrid.
  The duration cell carries baseline duration variance as text. Milestones
  suppress that fact because their slippage already shows on Start and Finish.
  `PredecessorValue` always renders explicit per-link annotations such as
  `T2 SS +0.25 days`, so a bare id is never read as FS+0. The lag text is dropped
  at zero (`T2 FS`). Stated in `docs/GANTT_TREEGRID.md`.

### Treegrid layout (`src/gantt/ganttTreegrid.css`)

The browser fit tests (ADR 0014) enforce these. A wrap regression must overflow
visibly, not clip silently.

- `--row-h` seats the stacked detail cells: a current line, a two-line wrapping
  baseline fact in a three-line track (one spare line), and a constraint line.
  Compact row height equals the detail grid's total height, which is its floor.
  Normal height adds slack.
- The stacked detail grid uses `align-items: stretch`. Each fact fills its track,
  so the spare vertical line is measurable and a wrap regression overflows
  instead of being centered and hiding the clip.
- The Duration cell stacks only the current value and its baseline fact, so the
  wrapping baseline row gets the remaining height. Its first track matches
  Start and Finish. At the 720px pane the baseline fact stays at two lines, so a
  three-line middle track leaves one spare line.
- Column widths are sized to the facts they seat:
  - WBS: wide enough that no mounted WBS cell clips at the default layout
    (`1.10` and `1.40` style strings fit under `system-ui`).
  - Name: the primary reading column keeps a usable width. Dates are shortened
    to a civil date, because the time lives in the accessible name, to pay for it.
  - Duration: wide enough that the stacked word `Baseline` clears the cell at the
    narrow pane.
  - % Done: reserves a nonshrinking `NN%` numeral, with clearance for wider Linux
    fallback fonts. The status word may ellipsize, so narrow panes never hide the
    percent.
  - Float: 15%. The stacked `Constraint / violated` fact needs it, and 14% fails
    the fit assertion under wide fallback fonts.
  - Dates: carry the widest facts, so they keep headroom for wide fallback fonts.
  - Predecessors: widened from 5% to seat per-link annotations. Long task ids
    break within the cell so a line never overflows horizontally.
- Date cells are tightened with `td:has(.gantt-treegrid__date)` (by content
  class), so a column insertion cannot drift the rule off them. This keeps Start
  and Finish at padding parity. The predecessor cell uses the same tighter
  padding, so usable text width stays generous at the 460px minimum layout.
  Narrower date columns recover space through tighter inline padding while the
  timeline width stays fixed.
- Hierarchy emphasis (heading family and weight) stays on the summary Name cell.
  Date and number cells keep body weight, so a summary's Start and Finish hold
  their 5% width headroom at the 19.5% date columns. Weight 600 was the widest
  case and clipped the bar at the 460px minimum layout.
- `.gantt-treegrid__predecessors` flows links comma-separated and wraps them as
  one block, stretched to the row track. Inline flow, not one per line, keeps a
  two-link cell to about three lines, not four, so it holds two or more spare
  track lines at the compact 54px wide-screen row.
  - It uses the heading font family, so the wide-font stress protocol (which
    swaps `--font-heading`) actually covers the cell.
  - The 8px/9px font size keeps a two-link cell of long ids to about four wrapped
    lines and seats 6-7 track lines in the compact 54-64px rows, with margin for
    wider Linux glyph metrics at both stress layouts.
  - `overflow-wrap: anywhere` packs each line greedily, giving the fewest wrapped
    lines. Horizontal clipping is guarded by the integer `scrollWidth` in the fit
    test, not the sub-pixel range-rect width.

## Consequences

- Any new command that changes the job version must reload the snapshot through
  `applied` and re-baseline the drafts it touches.
- Draft rebasing exists because the job version is one counter for the whole job.
  A per-input conflict check in Rust would remove the need for it.
- Layout figures are only as good as the fit tests that assert them. Change a
  column width or font only with a fit-test run on both stress layouts.
- A new Gantt fact that is shown in color needs a text equivalent in the
  treegrid.
