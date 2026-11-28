# Architecture decision records

| ADR | Title | Summary |
|---|---|---|
| [0001](0001-application-foundation.md) | Application foundation | Tauri, React, Rust, and SQLite as one local-first desktop app. |
| [0002](0002-gantt-rendering.md) | Gantt rendering structure | A shared-scroll treegrid plus viewport-cropped SVG, with Rust owning schedule truth. |
| [0003](0003-no-code-comments.md) | No code comments | Reasons live in names, types, tests, and ADRs; a CI ratchet enforces it. |
| [0004](0004-scheduler-determinism.md) | Scheduler determinism and tie-breaks | Fixed rules for dependency order, cycles, critical-path choice, and driver precedence. |
| [0005](0005-calendar-exceptions.md) | Calendar exceptions | Exceptions stored once, bounded everywhere, and corrected in both offset regimes. |
| [0006](0006-progress-statusing-and-actual-anchoring.md) | Progress statusing and actual-instant anchoring | Started and complete leaves anchor on stored actual instants, not offsets. |
| [0007](0007-proposed-schedule-validation.md) | Proposed-schedule validation during job setup | Edits are checked as they would land, without blocking setup order or blaming the wrong edit. |
| [0008](0008-storage-migrations-backup-and-safe-publish.md) | Storage migrations, backups, and safe publishing | Read-only preflight, no-clobber publishing, and canonical round-trips for stored text. |
| [0009](0009-baselines.md) | Baselines | One default per job, self-repairing defaults, and dropped rows for tasks that became summaries. |
| [0010](0010-gantt-read-model-facts.md) | Gantt read-model facts | Rendering-only calendar facts, summary status rollup, and join rules for links and explanations. |
| [0011](0011-mcp-helper-contract.md) | MCP helper contract | One write path through the application seam; schemas are hints; read-only never migrates. |
| [0012](0012-crm-handoff-import.md) | CRM hand-off import | Idempotent import by source identity, additive envelope, and no writes into foreign databases. |
| [0013](0013-react-workspace-and-gantt-ui.md) | React workspace state, focus, and Gantt rendering rules | Schedule drafts keyed to their persisted inputs, reload-after-command, treegrid focus, and layout and shading rules. |
| [0014](0014-test-fixtures-and-browser-harness.md) | Test fixtures and browser-test harness | Why the fit and budget tests measure what they measure. |
| [0015](0015-ci-and-build-choices.md) | CI cost, docs sync, and local build signing | Linux-only quality run, on-demand native verification, docs rebuild trigger, and staged signing. |
| [0016](0016-schedule-input-conflicts.md) | Schedule-input conflicts | Schedule-settings saves conflict on the inputs they change, not on the whole-job version. |
