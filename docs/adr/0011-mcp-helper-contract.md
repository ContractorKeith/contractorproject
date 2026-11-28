# ADR 0011: MCP helper contract

Status: accepted
Date: 2026-11-28

## Context

`contractorproject-mcp` (`src-tauri/src/mcp/`) lets an agent client read and
change jobs over MCP on stdio. It must not become a second way to write the
database or a way to damage a file that is not a ContractorProject database.
`docs/LOCAL_API.md` states the user-facing contract: "Interface", "Tools
(shipped)", and "Error contract". This ADR records the structural rules.

## Decision

- The helper calls the same `ApplicationService` as the desktop app. It has no
  second write path and runs no SQL of its own. Read tools in `mcp/reads.rs`
  call the same reads the UI uses and compute no schedule facts. Write tools in
  `mcp/writes.rs` deserialize into the request type the Tauri command takes and
  run under a `CommandContext` with actor `agent`, the helper's client name, and
  the caller's command ID. Validation, versions, and the audit row are the
  application's. Stated in `docs/LOCAL_API.md`, "Interface".
- Tool schemas in `mcp/catalog.rs` are hints for the agent. The gate is the Rust
  application seam, which validates every field exactly as it does for the
  desktop UI. A schema may be looser than the seam; it must never be the only
  check.
- The helper never creates a database. The app owns creation, so a missing or
  foreign file is refused with nothing written. Stated in `docs/LOCAL_API.md`,
  "Interface".
- Mode is chosen at launch. Read-write is the default and lists every tool.
  `--read-only` lists the read tools only. A write attempt in read-only mode is
  refused with `read_only`, which is its own documented error kind. Stated in
  `docs/LOCAL_API.md`, "Interface" and "Error contract".
- `parse_options` refuses unknown flags, so a misspelled `--read-only` never
  silently starts a server in the wrong mode.
- `Session::open` in read-only mode never migrates: a database behind this build
  is refused, not upgraded. Read-write may migrate (the storage layer backs the
  file up first) and says so on the notices channel. Stated in
  `docs/LOCAL_API.md`, "Migration".
- `context_preview` writes mode, file, and job counts to stderr before any tool
  runs. It never prints job names. Stated in `docs/LOCAL_API.md`, "Stderr".
- Request handling wraps each tool call in `catch_unwind`. A panic in a tool is
  a bug, not a reason to drop the session. SQLite rolls back an open transaction
  as it unwinds.
- `mcp/protocol.rs` is hand-rolled on purpose, matching ContractorBooks. MCP over
  stdio is newline-delimited JSON-RPC 2.0 and the helper needs four methods. A
  small synchronous loop matches the blocking SQLite seam it wraps. The same
  structure as `contractorbooks-mcp` keeps the suite's helpers alike.
- In `Request`, an absent `id` is a notification and is answered with silence.
  `"id": null` is a request whose id is null and is answered. This is the
  JSON-RPC 2.0 rule.
- The caller supplies `commandId`, so a retry of the same change is recognized
  as a duplicate and not applied twice. Stated in `docs/LOCAL_API.md`.

## Consequences

- A new tool means a catalog entry, a dispatch arm, and a seam-level check. A
  schema change alone changes nothing the seam enforces.
- A new write path outside `ApplicationService` is a bug, not a feature.
- Staying hand-rolled means protocol additions (new methods) are written
  by hand; revisit when the method count grows.
