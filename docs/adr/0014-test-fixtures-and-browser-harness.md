# ADR 0014: Test fixtures and browser-test harness

Status: accepted
Date: 2026-11-28

## Context

Several tests depend on limits of their tools: macro recursion depth, jsdom's
missing dialog behavior, how a browser reports wrapped text, and how many
mounted nodes the Gantt may use. These rules were comments next to the tests.
Without them, a test that looks loose or odd gets "simplified" into one that no
longer fails when it should.

## Decision

Rust tests:

- `src-tauri/tests/gantt_read_model.rs` sets `#![recursion_limit = "256"]`. The
  exact-contract fixtures build deeply nested `json!` trees, and the explanation
  facts push them past the default macro recursion budget.
- `explanation_chain_timing` in `src-tauri/tests/scheduling.rs` times the
  explanation post-pass on a synthetic 1,000-leaf FS chain. It stays `#[ignore]`.
  Run it with
  `cargo test --release -- --ignored explanation_chain_timing`.

UI unit tests:

- The jsdom `HTMLDialogElement` shim in `src/test/setup.ts` fakes only what
  jsdom lacks. jsdom has no native modal behavior, so inertness and Escape are
  covered by the browser tests, not the unit tests.

Browser tests (`tests/browser/`):

- The node budget in `ganttTimeline.perf.ts` counts mounted rows and per-row
  timeline marks: row groups, task, baseline, and progress bars, dependency
  paths, and the non-working shading rects (one per merged run over the domain).
  It does not count the per-cell text spans inside the treegrid. Stacked baseline
  facts add text spans, not counted nodes, so the budget tracks the DOM rows and
  marks that drive scroll and paint cost. The budget itself is set in ADR 0002.
- The `measure` helper in `ganttTreegrid.pw.ts` reports line-box geometry under
  forced `system-ui`.
  - Wrapping text fills its width, so `scrollWidth == clientWidth` says nothing.
    The helper measures the widest rendered line through range rects.
  - A stretched span makes `scrollHeight == clientHeight`, so scroll height
    cannot give a line count. The helper counts rendered lines by unique top.
  - Each fact stretches to its grid track, so spare vertical lines are real and
    a wrap regression overflows.
- Wrapping baseline facts must not overflow horizontally (the widest line stays
  within the cell) and must keep at least one spare vertical line, at both the
  default 720px pane and the narrow 460px capped pane. Horizontal headroom is not
  asserted on wrapping facts, because greedy wrapping fills the width by design.
  The meaningful clip guard is vertical.
- A stretched-track assertion locks the metric: the fact must fill a track of at
  least three lines. If a CSS change un-stretches the spans or drops the spare
  line, `clientHeight` collapses to the content and the test fails loudly, not
  tautologically.
- The predecessor-cell fit test uses the integer `scrollWidth` as the clip guard.
  Greedy wrapping fills the line box, so the range-rect width can round a
  sub-pixel over the floored `clientWidth` with no real overflow. For wrapping
  cells it also requires vertical spare lines.
- The same test requires two or more spare track lines locally. A wider Linux
  glyph set inflated the annotation by about one line in CI, and the margin
  keeps at least one spare line there.

## Consequences

- A fit test that starts passing for no visible reason has probably lost its
  stretch or its spare line. Check the stretched-track assertion first.
- The 1,000-leaf timing test is manual. It is not a CI gate.
- The layout figures these tests protect are in ADR 0013.
