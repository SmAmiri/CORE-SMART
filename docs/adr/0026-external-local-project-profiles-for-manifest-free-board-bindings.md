# ADR-0026: External local project profiles for manifest-free board bindings

- Status: Accepted (2026-12-06, maintainer)
- Date: 2026-12-06
- Basis: ADR-0005, ADR-0006, ADR-0008, ADR-0010, ADR-0014, ADR-0020 (Project Advancement System and v0.2 ordering) decision 5, ADR-0021, ADR-0024, ADR-0025
- Maintainer decision 2026-12-06: clauses 2 to 12 accepted as written; clause 1 accepted with amendment (the existing saved-manifest format, with one additive fingerprint section per table binding).

## Context

A workspace becomes a board only when `Manifest::try_load(root)` finds an
in-project `coresmart.toml` with a `table` binding whose `columns` map contains
`status` (`crates/coresmart-core/src/manifest.rs`, `board.rs`). CLI
`propose-status` and the M9.3 desktop flow both call
`resolve_bindings(root, &manifest)` and look up a binding id
(`crates/coresmart-cli/src/workflow.rs`, `apps/desktop/src-tauri/src/decision.rs`).
MCP `workspace_inspect` and `create_proposal` require the same manifest. A
folder without one gets `manifest: null`, `board: state=missing-binding` and no
proposal path at all.

Read-only validation on a real folder confirmed the product gap: useful
Markdown status tables exist, but there is no manifest and no board binding, so
the completed M9 status-change flow cannot be reached. No project content is
recorded here; only the structural shape is relevant.

There is already a safe application-data mechanism: generated manifests are
saved under `CORE-SMART Data/manifests/<workspace-hash>.toml` and the desktop
hub falls back to it (`apps/desktop/src-tauri/src/wizard.rs`, `workspace.rs`).
The workspace hash is SHA-256 of the canonical root path, also used for
proposals, audit and the full-text index (`proposal.rs::workspace_dir`). That
mechanism is desktop-only today and is not consulted by CLI, kernel board or
MCP. `onboard_scan` already discovers candidate tables read-only with relative
paths, ordinals, headers and stable diagnostics (`onboard.rs`), and
`build_selection` already projects a human table selection through the same
board code (`board.rs`). This ADR decides how to turn a human selection into a
persistent, manifest-free binding without writing into the opened folder.

End-to-end data flow proposed here: folder open → canonical root hashed →
existing in-project manifest tried first → if absent, external profile loaded
from the hash-named application-data folder → profile fingerprint checked
against the opened files → kernel `Binding` (unchanged struct) reconstructed →
`resolve_bindings` → `board::build` → M9.3 board card → `status_preview` →
`propose_status` (structured `SetCell` edit plus reason) → review queue →
explicit `apply` or `reject` on the unchanged M2 path. At no point is a file
written inside the opened project.

## Decision

1. **Storage location.**
   - Options: (a) an external profile under CORE-SMART application data;
     (b) a generated `coresmart.toml` inside the project; (c) a session-only
     binding with no persistence.
   - Recommendation: (a), amended. Reuse the saved-manifest mechanism the
     desktop already uses: `CORE-SMART Data/manifests/<workspace-hash>.toml`.
     The file keeps the same schema as an in-project `coresmart.toml` and gains
     one additive fingerprint section per table binding. One format only; there
     is no separate `board-profile.toml`. CLI and desktop load it through the
     same kernel function and the same canonical-root hash. (b) violates zero
     footprint unless explicitly exported; (c) loses the selection on restart.
   - Cost: a kernel profile module plus CLI and desktop calls to it; no change
     to the `Binding` or `Manifest` structs, and old saved manifests without a
     fingerprint section still load unchanged.
   - Maintainer decision 2026-12-06: Accepted with amendment; one format only, the saved-manifest mechanism with one additive fingerprint section per table binding.

2. **Project identity.**
   - Options: (a) SHA-256 of the canonical root path; (b) a random local UUID;
     (c) a hash of project file contents.
   - Recommendation: (a). It is already the identity for proposals, audit,
     recent workspaces and the search index. Only the 64-hex hash is stored
     locally (as a directory name); no absolute path is written into the
     profile, proposal JSON, audit event, UI diagnostic, fixture or exported
     report. Public artifacts expose the stable binding id, edit kind and
     status labels only. A random UUID would orphan existing artifacts; a
     content hash changes whenever the project is edited.
   - Cost: moving or renaming the folder changes the identity, so a profile
     must be reselected there (decision 7).
   - Maintainer decision 2026-12-06: Accepted as written.

3. **Table identity.**
   - Options: (a) relative file path plus table ordinal plus normalised
     header fingerprint; (b) header text alone; (c) line number alone.
   - Recommendation: (a). Validate the relative path with `ensure_entity_path`,
     compare headers in NFC form, and store the ordinal produced by
     `onboard_scan`/`parse_all`. A zero-or-multiple match is ambiguous and
     never auto-resolved. The per-row hash already carried by M9 proposals
     detects row-level retargeting at apply time.
   - Cost: a small fingerprint helper and a stale-profile diagnostic.
   - Maintainer decision 2026-12-06: Accepted as written.

4. **Column mapping.**
   - Options: (a) reuse `Binding.columns` with `status` and `title` required
     and optional `id`; (b) a new profile-only schema; (c) infer columns.
   - Recommendation: (a). `title`, `status` and `id` are canonical field names
     already used by `board.rs`; a BTreeMap of canonical field → exact header
     text works for any language, including RTL text, because comparison is
     exact after NFC normalisation. A header must resolve to exactly one
     column; duplicates produce `AmbiguousStatusMapping`, as today. Inference
     is a suggestion from discovery, never an automatic mapping.
   - Cost: mapping validation is shared with the existing board states.
   - Maintainer decision 2026-12-06: Accepted as written.

5. **Discovery.**
   - Options: (a) reuse `onboard_scan` candidates and require a human choice;
     (b) auto-select the first header resembling status; (c) ask the user for a
     file path manually.
   - Recommendation: (a). Discovery is read-only, bounded and already lists
     relative path, table number, headers, row count and stable reasons. A
     status-like header is only a hint; `status_hint` and `usable` are advisory
     and never select the table. (b) would guess, which ADR-0005 and ADR-0025
     forbid; (c) adds work and path-escapes risk.
   - Cost: an explicit “Set up a board” step in CLI and desktop.
   - Maintainer decision 2026-12-06: Accepted as written.

6. **Coexistence and precedence.**
   - Options: (a) in-project manifest wins; external profile only when no
     usable manifest table binding exists; (b) merge both; (c) external profile
     wins.
   - Recommendation: (a). If `coresmart.toml` has a table binding that maps
     `status`, the external profile is reported as shadowed and is never
     merged. If no manifest exists, or its bindings cannot form a board, the
     profile supplies exactly one synthetic binding id (`board`). Merging would
     create two sources of truth for status; external precedence would silently
     ignore a deliberate in-project contract.
   - Cost: one precedence check in the shared workspace loader.
   - Maintainer decision 2026-12-06: Accepted as written.

7. **Staleness, movement and symlinks.**
   - Options: (a) revalidate the fingerprint on every open and refuse writes
     while stale; (b) refresh silently; (c) ignore changes.
   - Recommendation: (a). If the file moves, the header row changes, the table
     ordinal changes, the column layout changes, the selected table disappears,
     or the profile points outside the opened root, the board is `stale` with a
     diagnostic and no proposal can be created or applied until the human
     reconfirms. Canonicalising the opened root means a symlink to the same
     folder keeps the same identity; a moved or renamed folder gets a new hash
     and simply has no profile until one is created. Discovery never follows
     symlinks. Silent refresh would retarget a pending proposal, which ADR-0025
     clause 2 forbids.
   - Cost: a recompute on open and a reject path for pending proposals.
   - Maintainer decision 2026-12-06: Accepted as written.

8. **Lifecycle.**
   - Options: (a) create, update, disable and delete the profile in data dir;
     (b) create-only; (c) delete profile also deletes proposals and audit.
   - Recommendation: (a), with deletion affecting only the binding. Proposals
     and audit are append-only artifacts of the workspace hash and survive a
     profile delete; they still decode and can be listed. Update revalidates
     the mapping before overwriting the profile. Disable keeps the file but
     makes the board `missing-binding` without deleting history.
   - Cost: four small data-dir operations and tests.
   - Maintainer decision 2026-12-06: Accepted as written.

9. **CLI and desktop scope.**
   - Options: (a) shared kernel profile logic with thin CLI and typed desktop
     commands; (b) duplicate detection in TypeScript; (c) CLI only.
   - Recommendation: (a). Add `board-profile list/select/clear` to the CLI,
     reuse the existing `onboard` report for candidates, and add typed desktop
     commands that call the same kernel functions. The existing M9.3 controls,
     review queue, reason, diff, approve and reject are reused unchanged once
     a profile yields a `table` binding. No new UI write path is introduced.
   - Cost: one CLI module and a few desktop commands; no new TS detection code.
   - Maintainer decision 2026-12-06: Accepted as written.

10. **Security and privacy.**
    - Options: (a) strict local-only profile with validation; (b) store full
      table text in the profile; (c) allow exported profiles.
    - Recommendation: (a). Store only the relative path, ordinal, normalised
      header strings, canonical field mapping and fingerprint. Never copy
      project content, status values, absolute paths, personal data or real
      emails into a profile, test, commit or report. Reject traversal and
      symlink escape with the existing path rules; discovery and profile
      creation never write into the project. No export/import in this card.
    - Cost: explicit field whitelist and path validation tests.
    - Maintainer decision 2026-12-06: Accepted as written.

11. **Relationship to accepted ADRs.**
    - Options: (a) additive; (b) supersede ADR-0025 or ADR-0021.
    - Recommendation: (a). This ADR adds a way to supply the binding that
      ADR-0025 already consumes; it supersedes no numbered decision of
      ADR-0005, ADR-0006, ADR-0014, ADR-0020, ADR-0021, ADR-0024 or ADR-0025.
      Accepted ADR text is not edited. If a maintainer later decides a profile
      must outrank an in-project manifest, the exact clause to supersede is
      decision 6 here, in a new ADR.
    - Cost: none today.
    - Maintainer decision 2026-12-06: Accepted as written.

12. **Card slicing and acceptance.**
    - Options: (a) three small cards; (b) one large onboarding wizard;
      (c) desktop only.
    - Recommendation: (a). M9.3A.1 kernel profile identity, storage, mapping
      validation and staleness; M9.3A.2 CLI `onboard` → `board-profile select`
      → existing `propose-status`/`apply` end to end; M9.3A.3 desktop typed
      commands and the “Set up a board” screen. Each card is one session with
      the five standard checks and raw output; the M9 gate stays pending.
      Mandatory synthetic tests: two tables in one file, duplicate headers,
      Persian/RTL headers, moved file, symlink outside root, stale mapping,
      manifest precedence, profile delete preserving audit, and unchanged
      workspace hash during discovery and selection.
    - Cost: three sessions instead of one large one, with a usable CLI path
      after the second card.
    - Maintainer decision 2026-12-06: Accepted as written.

## Consequences

A manifest-free folder becomes usable without modifying the project: the user
chooses a table once, CORE-SMART keeps only the mapping in its own data folder,
and the existing M9 proposal flow works from that binding. A stale or missing
profile stops the write instead of guessing. Front matter remains outside the
table-board scope in this card; changing a front-matter status value needs its
own binding and write type in a later ADR. Moving the folder loses the local
profile because identity is path-derived, but no project file is harmed and
proposals remain readable by their original workspace hash.

## Alternatives considered

- Writing `coresmart.toml` into the project (rejected: zero-footprint rule
  unless explicitly exported).
- Reusing session state only (rejected: proposals cannot survive a restart).
- Automatic status-column detection as selection (rejected: guessing).
- A new profile-only binding schema (rejected: duplicates the existing
  `Binding` contract).
- Deleting proposals on profile delete (rejected: append-only audit history).

## Validation on a real folder (read-only)

The proposed design can represent a folder with no manifest, several candidate
status tables in one or more files, localised headers and values, and no
front-matter writes. It cannot by itself select the table automatically; a
human must choose. Front-matter status fields stay a later binding/write type.
No private project name, path, header, value or count is stored in this ADR.

## Maintainer decision required

Accept, reject or amend each clause independently. No clause becomes active
before its decision is recorded by the maintainer.

- [x] Clause 1: external profile under application data
- [x] Clause 2: canonical-root hash as project identity
- [x] Clause 3: relative path + ordinal + header fingerprint as table identity
- [x] Clause 4: reuse `Binding.columns`, required title/status, optional id
- [x] Clause 5: read-only discovery with human selection
- [x] Clause 6: in-project manifest precedence, no merge
- [x] Clause 7: stale on movement/header/ordinal changes; symlink-safe
- [x] Clause 8: create/update/disable/delete without touching proposals or audit
- [x] Clause 9: shared kernel logic with thin CLI and typed desktop commands
- [x] Clause 10: strict local-only profile, no project content or paths
- [x] Clause 11: additive; no accepted decision superseded
- [x] Clause 12: three implementation cards with listed tests
