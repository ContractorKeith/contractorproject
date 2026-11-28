# ADR 0003: No code comments

Status: accepted
Date: 2026-11-28

## Context

Most comments in this repository repeated the code, described an earlier slice
of it, or excused a shortcut that then spread. The few that recorded a real
decision were hard to find and drifted from the code they described.

## Decision

Code carries no comments. A reason goes into a name, a type, a test, or an ADR
in `docs/adr/`.

`npm run lint:comments` (`scripts/lint-comments.mjs`) enforces this in the
Quality workflow for Rust, TypeScript, JavaScript, CSS, HTML, YAML, and TOML
outside `docs/`. It is a ratchet: `scripts/comment-baseline.json` caps each
file at its current count, a file not in the baseline is capped at zero, and
the check fails when a file drops below its cap until
`npm run lint:comments -- --update` records the lower number. `--update` never
raises a cap.

Allowed, because tools read them: `# vN` version tags after pinned action
SHAs, `@ts-expect-error`/`@ts-ignore`/`@ts-nocheck`, `/// <reference>`, lint
and formatter pragmas, and a first-line shebang.

The `delete-comment` skill (`.agents/skills/delete-comment/`) repeats the
cleanup: classify each comment as tautology, stale, excuse, or decision record;
delete the first three, file an issue per excuse, and move decision records
into an ADR.

## Consequences

- Rust public items lose their `///` docs; the canonical behavior contract is
  in `docs/` and the tests.
- New comments fail CI. Removing one requires a baseline update in the same
  change, so the count only goes down.
