---
name: delete-comment
description: Classify and delete code comments in ContractorProject, file an issue for each one that excused a hack, move real decisions into an ADR, and tighten the comment ratchet. Use for '/delete-comment', 'delete comments in <path>', 'burn down the comment baseline', or when lint:comments fails on an existing file.
---

# Delete comments

ADR 0003 bans code comments. `npm run lint:comments` holds every file at or
below its count in `scripts/comment-baseline.json`. This skill lowers it.

## 1. Pick the scope

- Given paths: use them.
- Given nothing: `scripts/comment-baseline.json`, highest counts first. Take
  what one change can review (roughly 300 comments).

List them: `node scripts/lint-comments.mjs --list <file>...`

## 2. Classify every comment

Read each comment with the code around it and give it exactly one class:

| class | test | action |
|---|---|---|
| Tautology | Says what the next line already says (names, types, `/// Returns the id`). | Delete. |
| Stale | Describes an earlier slice, a removed field, a TODO that is done, a doc or issue that no longer matches, or "for now / compatibility" with nothing left to be compatible with. | Delete. |
| Excuse | Explains why the code is wrong, partial, duplicated, slow, or worked around ("hack", "workaround", "for now", "until", "we silently", "best effort", "temporary", a second copy kept in sync by hand). | Delete, and record an issue (step 4). |
| Decision record | States a non-obvious, still-true reason the code must stay this way: an invariant, an ordering or tie-break rule, a platform quirk, a compatibility contract with persisted data, a deliberate trade-off. Check it against the code first; if it is false, it is Stale. | Delete, and record it for an ADR (step 3). |

When a comment is both an excuse and a decision, it is an Excuse. Section
banners (`// ---- Helpers ----`) and commented-out code are Tautology.

Keep a comment only when deleting it would break a tool (the allowed
directives in ADR 0003). Never rename, refactor, or "fix" code while deleting;
the issue carries the fix. Keep a leftover blank line only where rustfmt or the
file's style needs one.

## 3. Move decision records into ADRs

Group related records by topic (scheduler tie-breaks, storage migrations,
treegrid focus, and so on). For each topic, add to the existing ADR in
`docs/adr/` that covers it, or write a new `docs/adr/NNNN-<slug>.md` with the
next number in the format of the existing ADRs (Status, Date, Context,
Decision, Consequences). Cite the file and symbol each decision applies to, not
line numbers. If a canonical doc already states the decision (`docs/SCHEDULING.md`,
`docs/GANTT_READ_MODEL.md`, `docs/LOCAL_API.md`, ...), point to it instead of
copying it.

## 4. File one issue per excuse

Group excuses that describe the same shortcut. For each, open an issue on
ContractorKeith/contractorproject with the label `comment-excuse` (create the
label once if missing): title `<area>: <the hack, in plain words>`, body with
the file and symbol, the deleted comment quoted, what the right fix is, and
"Found by /delete-comment." Search open issues first so you do not file a
duplicate. Write the body to a file and pass it with `--body-file`.

## 5. Tighten and verify

```bash
npm run lint:comments -- --update
npm run lint:comments
npm run typecheck && npm test
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --all-targets
```

Run the Rust checks only when Rust files changed. Commit as
`refactor: delete comments in <area>` with the ADR and baseline in the same
commit; the PR body lists counts per class and the issues filed, and checks
`docs-n/a`.
