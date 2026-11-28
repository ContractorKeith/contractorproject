# ADR 0004: Scheduler determinism and tie-breaks

Status: accepted
Date: 2026-11-28

## Context

The scheduler in `src-tauri/src/scheduling.rs` is a pure function. The same
input must serialize to the same bytes, including the explanations. Several
places pick between equally valid answers (equal predecessors, equal critical
candidates, equal binding drivers). Each needs one fixed rule, or the output
depends on declaration order and the hash order of the day.

`docs/SCHEDULING.md` states the user-visible contract: "Dependency graph",
"Dependency types and lag", "Drivers", "Calendar gap", "Float rationale", and
"Serialization". This ADR records the rules that sit behind them and the code
each one governs.

## Decision

- `DependencyType` derives `Ord` and its declaration order is the tie-break:
  `FS`, `SS`, `FF`, `SF`. Reordering the variants changes scheduler output.
  Stated in `docs/SCHEDULING.md`, "Drivers".
- `compute_explanations` reads predecessors from the `LeafGraph` edge list
  already sorted by lexical predecessor id, then `DependencyType` order. It
  must not re-sort or iterate in another order. Stated in `docs/SCHEDULING.md`,
  "Drivers".
- `compute_explanations` pushes binding facts in this fixed order: predecessor,
  startConstraint, dataDate, scheduleStart. `binding[0]` is the primary driver.
  Stated in `docs/SCHEDULING.md`, "Drivers".
- `arrival_date` in `compute_explanations` picks the arrival primitive from the
  anchor kind of the primary reference, not from FF/SF. The per-kind rules
  (FF, FS started and not started, SF, and the start-anchored references) are
  written out in `docs/SCHEDULING.md`, "Calendar gap".
- `LeafGraph::new` accepts signed lag on all four types. The forward pass clamps
  a floored date at schedule start instead of rejecting negative lag. Stated in
  `docs/SCHEDULING.md`, "Dependency types and lag".
- `topological_order` rejects any directed cycle whatever the link types. Each
  parallel edge counts toward the in-degree, so a multigraph resolves like a
  simple graph. Ties between ready nodes break by lexical task id. Stated in
  `docs/SCHEDULING.md`, "Dependency types and lag".
- `LeafGraph::critical_path` picks the terminal driving leaf from the incomplete
  leaves that finish the project with zero float. It applies no "successors
  complete" filter, because under SS/FF/SF such a leaf can still have
  incomplete successors. Instead, a candidate that drives a deeper candidate is
  dropped so the deepest candidate wins, then lexical id breaks ties. The
  "drives" relation is acyclic, so a sink candidate exists whenever any
  candidate does. `docs/SCHEDULING.md` states the lexical rule only; the
  deepest-candidate rule is recorded here.
- Tests in `src-tauri/tests/scheduling.rs` pin the tie-breaks: two predecessors
  that both bind a task order by lexical id; one predecessor linked by FS and SS
  that binds the same instant orders FS then SS; shuffling the dependency list
  leaves the whole explanation vector byte-identical; shuffling the task list
  reorders the vector but leaves each task's explanation unchanged.

## Consequences

- Any new tie must get a fixed rule and a shuffle test before it ships.
- `DependencyType` variant order is part of the output contract. Add new types
  at the end and update `docs/SCHEDULING.md`.
- A change to the primary-driver order changes explanation bytes and needs a
  `docs/SCHEDULING.md` update in the same change.
