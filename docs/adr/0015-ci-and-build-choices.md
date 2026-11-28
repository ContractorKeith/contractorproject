# ADR 0015: CI cost, docs sync, and local build signing

Status: accepted
Date: 2026-11-28

## Context

CI minutes on macOS and Windows runners cost 10x and 2x a Linux minute. The docs
live in a separate website repo. The Pilot app is built from source on a
developer machine that may sit in a synced folder. Each of these choices was a
comment at the top of a workflow or script.

## Decision

- The `rust` job in `.github/workflows/quality.yml` runs on Linux only (1x
  billing). Mac and Windows builds and the Gantt performance benchmark are
  covered by the on-demand `native-verification` workflow and local batch testing.
- `.github/workflows/native-verification.yml` is on demand. It runs the mac and
  Windows quality run plus the macOS Gantt performance benchmark. Trigger it
  before a release or when batching platform testing:
  `gh workflow run native-verification.yml`.
- `.github/workflows/docs-sync-trigger.yml` runs on push to `main` and asks
  `ContractorKeith/opencontractoros` to rebuild the docs site through
  `repository_dispatch`. Docs content lives in the website repo, so this is a
  "rebuild anyway" safety net (a fresh deploy after app releases), not the
  primary publish path. It skips without failing when `DOCS_SYNC_TOKEN` is absent.
  Where docs live is stated in `AGENTS.md`, "Documentation".
- `scripts/build-pilot.mjs` copies only bundle contents into a local staging
  directory before `codesign`. File-provider metadata in a synced workspace
  invalidates code signing. It signs with a consistent ad-hoc signature
  (`codesign --force --deep`) after bundling the helpers, because a local source
  build needs one. This is not Developer ID signing or notarization, as
  `docs/features/developer-pilot/PLAN.md` says.

## Consequences

- A change that only passes on macOS or Windows is not caught on every push. Run
  `native-verification` before release.
- A missing `DOCS_SYNC_TOKEN` is silent in CI, so check the website repo when
  docs look stale.
- The staging copy must exclude anything the file provider adds, or signing
  breaks again.
