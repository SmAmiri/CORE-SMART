# ADR-0018: M6 release and privacy decisions

- Status: Accepted (2026-12-04, maintainer)
- Date: 2026-12-03

## Context

M0-M5 and M6.1 are implemented; all milestone gates still await the
maintainer (ADR-0012). ADR-0011 keeps the repository private until v0.1.
M6.1's full-history privacy review found a personal email address in the
`author` and `committer` fields of every commit, which blocks publication
under the no-personal-data rule. The maintainer answered sixteen questions in
the 2026-12-03 M6 decision form and then renamed the GitHub account from
`hldvd` to `SmAmiri`. The identity choice recorded here reflects that
rename and supersedes the form's earlier default.

## Decision

1. **Identity.** All rewritten commits use
   `SmAmiri <1016343+SmAmiri@users.noreply.github.com>`. The numeric GitHub
   account id keeps the address associated with the account across renames;
   no personal address appears in any commit.
2. **Rewrite scope.** Both `author` and `committer` name and email are
   rewritten on every commit of `refs/heads/main` (31 commits). Commit
   messages, dates and trees are unchanged.
3. **Backup.** A full `git bundle` and a local lightweight tag
   `pre-rewrite` are created before the rewrite. Neither is pushed.
4. **Force-push.** Allowed after the backup, with `git push
   --force-with-lease`. Later force-pushes remain maintainer-only.
5. **Attribution.** The legal name stays in `LICENSE` as MIT attribution.
   Accepted ADRs (0012, 0016) are not edited; this ADR records the new
   decisions instead.
6. **Screenshots.** The maintainer adds README screenshots before
   publication. AI does not invent or embed images.
7. **Linux package.** v0.1 ships AppImage and deb artifacts.
8. **Clean-machine build.** AI simulates the clean build in a local clone;
   the maintainer also confirms it separately.
9. **Tag.** `v0.1.0` is created only after the privacy blocker is resolved
   and all milestone gates are approved.
10. **Card order.** identity rewrite + ADR-0018 -> Linux package -> release
    evidence -> publication.
11. **Acceptance.** Five checks (`cargo test --workspace`, `cargo fmt --all
    -- --check`, `cargo clippy --all-targets -- -D warnings`,
    `node scripts/i18n-check.mjs`, `node scripts/check-links.mjs`), the
    existing test suites and acceptance scripts, a clean `git log`, and a
    clean build.
12. **Gates.** Every gate is approved by the maintainer before publication.
13. **Status.** This ADR is Proposed; the maintainer accepts or supersedes
    it. The public flip happens only after full maintainer approval.

## Consequences

Published history carries no personal email in either identity field, so the
privacy condition for v0.1 is met. GitHub can still associate the commits
with the account because the noreply address includes the stable account id.
The rewritten commit hashes differ from the originals; the local
`pre-rewrite` tag and the bundle are the only way back and must not be
pushed. Accepted ADRs stay immutable, so earlier decisions remain auditable
while this ADR carries the M6 choices. Publication remains maintainer-only
(ADR-0011, ADR-0012).

## Alternatives considered

Keeping `hldvd <hldvd@users.noreply.github.com>` (rejected: the old username
no longer identifies the account after the rename); rewriting only the email
(rejected: the form asked for both fields); rewriting without a backup
(rejected: the rewrite is irreversible); force-pushing without
`--force-with-lease` (rejected: unsafe against concurrent remote changes);
editing accepted ADRs in place (rejected: ADR-0001 requires superseding);
tagging or flipping the repository to public before gate approval
(rejected: ADR-0011).
