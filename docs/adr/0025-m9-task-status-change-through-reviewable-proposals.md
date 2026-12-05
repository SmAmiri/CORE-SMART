# ADR-0025: M9 task status change through reviewable proposals

- Status: Accepted (2026-12-05, maintainer)
- Date: 2026-12-05
- Basis: ADR-0005, ADR-0006, ADR-0008, ADR-0014, ADR-0021, ADR-0022, ADR-0023, ADR-0024
- Maintainer decision 2026-12-05: clauses 1 to 8 accepted as written; clause 9
  accepted with amendment (four cards instead of six). No Accepted ADR text is
  changed by this decision.

## Context

The M2 write path records proposals as one JSON file each, verifies a SHA-256
base hash, writes the target region atomically, rejects stale hashes and
appends an audit event (ADR-0014). Today it supports exactly two write types: a
`field` value replacement and an appended Markdown table row
(`crates/coresmart-core/src/writer.rs`, `Edit` and `render`). A proposal carries
a binding id plus one `content` string
(`crates/coresmart-core/src/proposal.rs`, `Proposal`); the binding decides
whether that string is a field value or a new row
(`crates/coresmart-cli/src/workflow.rs`, `edit_for`). There is no write type for
changing one cell of an existing row.

The table board is a read-only projection: each card carries a source file, a
one-based data-row offset, a title and a status
(`crates/coresmart-core/src/board.rs`, `BoardCard`); the folder-backed board
derives status from the first path segment under the binding root
(`crates/coresmart-core/src/folder_board.rs`, `status_segment`). Neither board
is connected to the write path. The desktop review queue lists proposals and
audit events and approves pending proposals, while the decision form renders a
line diff before proposing (`apps/desktop/src/App.tsx`). MCP exposes
`create_proposal` with `Origin::Ai` and no apply tool
(`crates/coresmart-mcp/src/tools.rs`).

M9 should let a user change a task status from a board, record that change as a
reviewable proposal with a diff and a reason, and write the Markdown file only
after a human approves it, through the same M2 path. This document decides the
design before implementation. It is Proposed and authorises no code.

All examples use synthetic fixtures only, for example a bound table with the
headers `Task` and `Status` and the rows `Alpha` and `Beta`.

## Decision

1. **New write type: set one cell in an existing table row.**
   - Options: (a) add a third writer edit variant, for example `SetCell`, that
     replaces the bytes of one status cell only; (b) reuse the existing
     `field` edit with a synthetic label; (c) parse the table and rewrite the
     whole file.
   - Recommendation: (a). Resolve the target column from the existing
     `columns.status` mapping in the binding, replace only that cell, and keep
     every other byte of the file, including line endings, table spacing and
     trailing content, unchanged. This adds a write type inside the existing
     `table` binding kind; it adds no new binding kind and no manifest schema
     version.
   - Cost: one new writer branch, one new workflow encoder, one desktop target
     projection and tests for byte preservation. Option (b) would match the
     wrong region; option (c) would silently reformat the project file.
   - Maintainer decision 2026-12-05: Accepted as written.
2. **Row identity and ambiguity.**
   - Options: (a) an entity id column added to the existing `columns` map plus
     a hash of the exact source row; (b) a hash of the full row text plus the
     table ordinal, with no id column; (c) the one-based row number already
     present on `BoardCard`; (d) a line number plus a row hash.
   - Recommendation: (a) when the project maps an `id` column, otherwise (b).
     Always include the binding id, the table ordinal (`index`), the resolved
     status header and a hash of the exact source row bytes. The proposal is
     stale if the file hash differs, as in ADR-0014 decision 6; it is ambiguous
     if zero or more than one row matches the key. Never guess and never edit a
     different row. Reordering rows therefore does not silently retarget a
     proposal.
   - Cost: the board projection must expose the stable key and row hash, and
     the proposal must carry a structured edit instead of a bare `content`
     string; older proposals without that field must still decode. Options
     (c) and (d) are cheap but break under reordering or insertion.
   - Maintainer decision 2026-12-05: Accepted as written.
3. **M9 scope: table-backed board only.**
   - Options: (a) only the table-backed board; (b) both boards in one
     milestone; (c) only the folder-backed board.
   - Recommendation: (a). The inventory shows that folder-backed status is a
     path segment, so a change becomes a file move or rename, which the M2
     writer does not perform and which needs collision and rollback rules.
     The folder-backed board moves to a later card with its own ADR. This is
     the default proposed in the card; the inventory supports it.
   - Cost: users of the folder-backed board still cannot change status in M9.
     The safer scope keeps each card to one session and avoids an irreversible
     filesystem operation.
   - Maintainer decision 2026-12-05: Accepted as written.
4. **Proposal origin: human and AI.**
   - Options: (a) human only, from the board; (b) human from the board and AI
     through the existing MCP proposal tool; (c) AI only.
   - Recommendation: (b). Both origins use the same review page and the same
     write path. An AI origin never reaches apply directly, and the existing
     MCP server still exposes no apply tool (ADR-0008, ADR-0019 decision 8).
   - Cost: the MCP proposal payload needs the structured edit from clause 2,
     and the review page must label origin. No new transport or permission is
     introduced.
   - Maintainer decision 2026-12-05: Accepted as written.
5. **User experience and explicit approval.**
   - Options: (a) choose a new status on a board card, preview the diff, then
     approve or reject in the existing review page; (b) write immediately and
     show an undo button; (c) reuse only the current decision form.
   - Recommendation: (a), with a required reason stored on the proposal so
     that the change carries a diff and a rationale. The reason is additive to
     the JSON artifact and old proposals decode with an empty value. Approve
     and reject are both explicit human actions in the existing review page;
     nothing is written before approval. Option (c) alone cannot review AI
     proposals from MCP.
   - Cost: one board control, a reason field, a diff preview for cell edits,
     a reject action and new en/fa strings with exact parity. No write occurs
     on selection, preview or proposal creation.
   - Maintainer decision 2026-12-05: Accepted as written.
6. **Git after apply.**
   - Options: (a) reuse `git.commit_on_apply` unchanged; (b) add a separate
     status-change git setting; (c) never commit status changes.
   - Recommendation: (a). The approved write goes through the same
     single-file commit path as any other M2 apply. No push, tag or release is
     added.
   - Cost: when the setting is enabled, each accepted status change creates
     one commit of the bound file. Option (b) adds configuration for no
     behavioural gain; option (c) makes git history inconsistent.
   - Maintainer decision 2026-12-05: Accepted as written.
7. **Audit events.**
   - Options: (a) add an `ambiguous` event kind and start emitting the
     already-declared `rejected` kind when a human rejects a proposal; (b)
     report ambiguity as `stale`; (c) add no event kind.
   - Recommendation: (a). Keep `proposed`, `applied` and `stale` as they are.
     Use `ambiguous` only for a row that cannot be identified uniquely, and
     `rejected` for explicit human rejection. Event details may carry binding
     ids, edit kind and status labels, never local paths or personal data.
   - Cost: one enum addition, one desktop locale key per event kind and tests.
     Option (b) would hide a different failure behind the stale diagnostic.
   - Maintainer decision 2026-12-05: Accepted as written.
8. **Relation to ADR-0014.**
   - Options: (a) additive write type, no decision superseded; (b) amend
     decision 3, which names `field` and table row append as writable kinds.
   - Recommendation: (a). ADR-0014 remains Accepted and immutable. ADR-0025
     adds one write type within the existing `table` kind; no numbered
     decision of ADR-0014, ADR-0021, ADR-0022, ADR-0023 or ADR-0024 is
     replaced. If the maintainer requires an amendment, the exact clause to
     supersede is ADR-0014 decision 3, and this ADR becomes its replacement;
     no Accepted ADR text is edited either way.
   - Cost: none for (a). Option (b) changes the authority for writable kinds
     and needs explicit maintainer confirmation.
   - Maintainer decision 2026-12-05: Accepted as written.
9. **Acceptance criteria and card slicing.**
   - Options: (a) four cards - M9.2 kernel writer `SetCell`, row identity,
     structured edit in the proposal and workflow/CLI payload; M9.3 board
     control, reason field, diff preview, Reject action and audit kinds in the
     desktop review queue; M9.4 AI origin through MCP `create_proposal`; M9.5
     acceptance evidence and the M9 gate; (b) one large implementation card;
     (c) ship the desktop card without kernel tests.
   - Recommendation: (a). Each card is one session with raw output from the
     five standard checks. Mandatory tests cover a stale file hash, a missing
     row, multiple matching rows, byte-for-byte preservation of the rest of
     the file including CRLF and table spacing, Persian and RTL status values
     and file names, no absolute paths in proposal/audit/UI output, and an
     unchanged workspace hash before approval. The M9 gate stays pending until
     M9.5; no gate field is filled before then.
   - Cost: four small cards instead of six or one large one, with a short
     checkpoint between each. Option (b) makes the write path hard to review;
     option (c) removes the safety evidence.
   - Maintainer decision 2026-12-05: Accepted with amendment; the four-card
     slicing above replaces the earlier six-card option.

## Consequences

The board remains a projection until a human approves, so opening or browsing
a workspace still writes nothing into it (ADR-0006). An approved change goes
through the existing hash-checked, atomic, audited path (ADR-0014). A stale
file or an unidentifiable row stops the write instead of guessing. Folder-backed
status changes remain out of scope until their own decision. This ADR was
Accepted on 2026-12-05; each clause records its own maintainer decision above.

## Alternatives considered

- Direct write from the board without a proposal (rejected: violates ADR-0008
  and ADR-0014).
- Rewriting the whole Markdown file from a parsed table (rejected: loses bytes
  and formatting outside the edited cell).
- Row number as the only row key (rejected: changes when rows are reordered).
- Folder move or rename in M9 (deferred: needs collision and rollback rules).
- AI auto-apply (rejected: ADR-0008 and ADR-0019 decision 8).

## Maintainer decision

On 2026-12-05 the maintainer accepted clauses 1 to 8 as written and clause 9
with the four-card amendment. All nine clauses are now active.

- [x] Clause 1: new `set cell` write type
- [x] Clause 2: row identity, stale and ambiguous behaviour
- [x] Clause 3: table-backed board scope only
- [x] Clause 4: human and AI proposal origins
- [x] Clause 5: board selection, reason, diff and explicit approve/reject
- [x] Clause 6: reuse `git.commit_on_apply`
- [x] Clause 7: audit event kinds
- [x] Clause 8: additive relation to ADR-0014
- [x] Clause 9: acceptance criteria and card slicing (four cards)
