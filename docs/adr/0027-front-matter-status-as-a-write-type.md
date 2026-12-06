# ADR-0027: Front-matter status as a reviewable write type

- Status: Accepted (2026-12-06, maintainer)
- Date: 2026-12-06
- Basis: ADR-0005, ADR-0006, ADR-0008, ADR-0010, ADR-0014, ADR-0020 decision 5, ADR-0021, ADR-0025, ADR-0026
- Maintainer decision: all twelve clauses decided on 2026-12-06; clause 12 amended. See each clause and the checklist below.

## Context

The read-only front-matter parser accepts only a leading `---` block with
top-level `key: value` scalars, plain or quoted; it ignores comments, blank
lines, nested maps and lists, and returns `UnclosedFrontMatter` for an
unclosed block (`crates/coresmart-core/src/frontmatter.rs`). The manifest
already knows a `frontmatter` binding kind with a `keys` list
(`crates/coresmart-core/src/manifest.rs`), but no board, proposal or write path
uses it. The M2 writer has exactly `Field`, `AppendRow` and `SetCell`
(`crates/coresmart-core/src/writer.rs`); the proposal carries an optional
structured `ProposedEdit::SetCell` next to the legacy `content` string
(`crates/coresmart-core/src/proposal.rs`); the board projects table rows into
`BoardCard` (`board.rs`); and external profiles store a table binding with an
additive fingerprint (`profile.rs`, ADR-0026).

Real projects use front matter as a second status form: read-only validation
saw `status:` keys in many Markdown files. M9 can only change a table cell, so
those files cannot be tracked or updated. This ADR decides how a front-matter
status change goes through the same proposal, diff, reason, review, approve
and reject loop. It is Proposed and authorises no code.

## Decision

1. **Binding kind.**
   - Options: (a) extend the existing `frontmatter` binding kind with an
     optional board mapping (`status` and `title` keys); (b) add a new
     `frontmatter-board` kind; (c) reuse `table` with a synthetic header.
   - Recommendation: (a). The kind and its `keys` list already exist, so the
     manifest schema does not change; a board mapping is additive and old
     manifests keep their meaning. (b) duplicates a kind, and (c) would lie
     about the file format.
   - Cost: one board projection branch keyed by binding kind; no schema bump.
   - Maintainer decision (2026-12-06): accepted as written.

2. **Which files qualify.**
   - Options: (a) only files whose first line is `---` and whose block is
     closed by `---` or `...`, parsed by the existing strict subset; (b) any
     file containing a `status:` line anywhere; (c) a full YAML parse.
   - Recommendation: (a). No closing delimiter, indented or nested content,
     duplicate keys or a non-scalar value produce an explicit state instead of
     a guess. A `status:` key in the body is never a front-matter card. Full
     YAML (c) would add a dependency and accept shapes the parser cannot safely
     rewrite.
   - Cost: explicit states `missing-front-matter`, `unclosed-front-matter`,
     `missing-key` and `ambiguous-key`.
   - Maintainer decision (2026-12-06): accepted as written.

3. **Key identity.**
   - Options: (a) exact key name after NFC normalisation, first matching
     top-level line only; (b) case-insensitive match; (c) prefix match.
   - Recommendation: (a). Two lines with the same normalised key are
     `ambiguous-key`, never a guess; case-insensitive or prefix matching would
     silently hit `Status` or `status-note`.
   - Cost: one duplicate scan and a stable diagnostic.
   - Maintainer decision (2026-12-06): accepted as written.

4. **Value replacement.**
   - Options: (a) byte-level replacement of the scalar on exactly one line,
     keeping the key text, colon spacing, quoting style, inline comment, line
     ending and every other byte; (b) parse YAML, change the map and
     re-serialise; (c) rewrite the whole front-matter block.
   - Recommendation: (a). Only the bytes between the opening quote (or first
     non-space character) and the closing quote (or trailing whitespace or
     comment) are replaced. (b) and (c) would reformat comments, quoting and
     key order, which ADR-0014 decision 10 forbids for the target region.
   - Cost: one scalar-span scanner plus byte-preservation tests with CRLF.
   - Maintainer decision (2026-12-06): accepted as written.

5. **Board projection.**
   - Options: (a) one card per file, status = mapped key value, title = mapped
     title key or file stem, reusing `BoardCard` with `row = 0` and
     `row_hash` = SHA-256 of the exact value line; (b) a new card type;
     (c) no board, proposal only.
   - Recommendation: (a). The existing desktop and CLI board, selection and
     status form then work unchanged, and the empty row key mirrors the
     folder-backed board's `row = 0`. (b) duplicates model and IPC types.
   - Cost: a projection branch and one generated type update, if any.
   - Maintainer decision (2026-12-06): accepted as written.

6. **Row identity, stale and ambiguous.**
   - Options: (a) relative file path plus key plus hash of the exact value
     line, with the file hash as the proposal base; (b) file path only;
     (c) line number only.
   - Recommendation: (a), following ADR-0025 clause 2. A changed file hash is
     `stale`; a missing key, a duplicated key or a value line whose hash no
     longer matches is `ambiguous` or `stale` respectively, never a guess.
     Reordering keys in the front matter must not retarget the proposal.
   - Cost: reuse the existing `StaleHash` and `AmbiguousRow` handling.
   - Maintainer decision (2026-12-06): accepted as written.

7. **Proposal JSON.**
   - Options: (a) an additive variant `ProposedEdit::SetFrontMatter { binding,
     key, line_hash, value }` beside `SetCell`; (b) a separate proposal file
     format; (c) overloading `SetCell` with a synthetic header.
   - Recommendation: (a). Old proposals without `edit` still decode, and
     `content` keeps the new value for the review preview. (b) would fork the
     store, and (c) would hide the file format from the writer.
   - Cost: one enum variant and decode tests for old JSON.
   - Maintainer decision (2026-12-06): accepted as written.

8. **CLI, desktop and MCP surfaces.**
   - Options: (a) reuse `propose-status`, the review queue, approve and reject
     for every binding kind; (b) new commands per format.
   - Recommendation: (a). The command already takes a binding id, row and
     value; for front matter `--row` selects the board card ordinal (or is
     omitted when one card exists), and the stored key is the value-line hash.
     Desktop and MCP reuse the same kernel call, so no new transport or apply
     tool appears.
   - Cost: argument semantics documented once; no new command family.
   - Maintainer decision (2026-12-06): accepted as written.

9. **Onboarding through profiles.**
   - Options: (a) the same saved-manifest mechanism as ADR-0026, with a
     front-matter binding whose fingerprint records the relative file path,
     the mapped keys and a hash of the header-independent key set; (b) a
     separate profile format; (c) no onboarding.
   - Recommendation: (a). A human selects files (or a glob within the root)
     and maps `status`, optional `title` and optional `id`. The fingerprint
     revalidates on every open; a missing file or key set change makes the
     board stale. (b) violates the one-format decision, and (c) would leave
     the feature unreachable on manifest-free projects.
   - Cost: one fingerprint shape in the existing `binding.extra` section.
   - Maintainer decision (2026-12-06): accepted as written.

10. **Relation to accepted ADRs.**
    - Options: (a) additive; (b) supersede an exact clause.
    - Recommendation: (a). This ADR adds one write type and one board
      projection inside the existing `frontmatter` binding kind. It supersedes
      no numbered decision of ADR-0014, ADR-0021, ADR-0025 or ADR-0026.
      ADR-0014 decision 3 names `field` and `table` as the first writable
      kinds; if the maintainer prefers that this ADR replace that clause
      instead of extending it, the exact clause to supersede is ADR-0014
      decision 3, decided in a new ADR. Accepted ADR text is never edited.
    - Cost: none for (a).
   - Maintainer decision (2026-12-06): accepted as written.

11. **Folder-backed status (deferred alternative).**
    - Options: (a) front matter first; (b) folder move/rename first.
    - Recommendation: (a). Folder-backed status is a path segment
      (`folder_board.rs`), so a change is a filesystem move with collision,
      rollback and cross-device rules that the M2 writer does not perform. It
      also needs its own ADR. Front matter is a single-line byte edit on the
      already audited write path, so it is first.
    - Cost: folder-backed users wait one card.
   - Maintainer decision (2026-12-06): accepted as written.

12. **Card slicing and acceptance.**
    - Options: (a) four cards; (b) one large card; (c) desktop only.
    - Recommendation: (a), amended by the maintainer on 2026-12-06: the four
      cards are implemented as sub-cards of one combined card, each with its
      own commit and CI run. M10.1 kernel: front-matter board projection,
      `SetFrontMatter` writer variant, proposal variant and stale/ambiguous
      tests. M10.2 CLI: `propose-status`/`apply`/`reject` on a front-matter
      binding plus profile onboarding. M10.3 desktop: status control and
      review reuse. M10.4 acceptance evidence and the M10 gate. Mandatory
      synthetic tests: CRLF, quoted and unquoted values, Persian values and
      file names, a file without front matter, duplicate key, unclosed block,
      value line changed between propose and apply, no absolute path,
      workspace hash unchanged before approval, and exactly one scalar
      changed after approval.
    - Cost: four sessions; the CLI path is usable after M10.2.
    - Maintainer decision (2026-12-06): accepted with amendment - the four
      cards are sub-cards of one combined card, each with its own commit and
      CI run.

## Consequences

A project that records status in front matter becomes trackable and writable
through the same reviewable loop as a table, without a new dependency, schema
version or command family. Malformed or ambiguous front matter stops the write
instead of guessing. Folder-backed status stays deferred with its own future
decision.

## Alternatives considered

- Full YAML round trip (rejected: reformats and needs a dependency).
- Rewriting the whole front-matter block (rejected: loses comments and quoting).
- Line number as identity (rejected: breaks when keys are inserted).
- Folder move in the same milestone (deferred: irreversible filesystem rules).
- A separate front-matter proposal store (rejected: forks the M2 path).

## Maintainer decision

All twelve clauses were decided by the maintainer on 2026-12-06: clauses 1 to
11 accepted as written and clause 12 accepted with the sub-card amendment
recorded above.

- [x] Clause 1: extend the existing `frontmatter` binding kind
- [x] Clause 2: strict opening block only, explicit states
- [x] Clause 3: exact NFC key, duplicate is ambiguous
- [x] Clause 4: byte-level scalar replacement only
- [x] Clause 5: one file per card, reuse `BoardCard`
- [x] Clause 6: path + key + value-line hash identity
- [x] Clause 7: additive `SetFrontMatter` proposal variant
- [x] Clause 8: reuse `propose-status`, review, approve and reject
- [x] Clause 9: onboarding through the ADR-0026 profile mechanism
- [x] Clause 10: additive, no accepted decision superseded
- [x] Clause 11: front matter before folder-backed status
- [x] Clause 12: four cards with the listed mandatory tests
