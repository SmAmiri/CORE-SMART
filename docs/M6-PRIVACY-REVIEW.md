# M6 privacy review — full history

> Historical (2026-12-03). The blocker and "no release tag" findings below
> were resolved before v0.1.0: the history was rewritten with the noreply
> identity, the tag v0.1.0 was created at df2edd5 and the repository is
> public. See [M6-ACCEPTANCE.md](M6-ACCEPTANCE.md) for the release record.

Status 2026-12-03: **review complete; publication blocked pending maintainer
remediation**. Scope: all `30 commits in `HEAD` and every tracked file.

## Method

```bash
git rev-list --count HEAD
git log --format='%an <%ae>' | sort -u
git log --all --format='%H %an <%ae> %s' | rg -i '(sadegh|mohsen|amiri|@gmail|/home/)'
git ls-files | xargs rg -n -i '(<personal markers>)'
git tag -l
node scripts/check-privacy-m5.mjs
node scripts/check-shell.mjs
```

## Findings

| Area | Finding | Action |
| --- | --- | --- |
| Commit authors | All 30 commits carry the maintainer's personal email in the author field. | **Blocker.** The maintainer must rewrite author metadata and force-push before the repository becomes public. AI must not rewrite history or force-push (ADR-0011, ADR-0012). |
| MIT attribution | `LICENSE` and the workspace `authors` field use the contributor's legal name. | Intentional MIT attribution (ADR-0009). The maintainer decides whether to keep the canonical name or use the public handle before release. |
| Documentation | Legacy service and folder names remain in accepted ADR-0012 and ADR-0016; the local checkout path was removed from `HANDOFF.md` in this card. | Accepted ADRs are immutable. Any change needs a superseding ADR and a maintainer decision. |
| Code and fixtures | No credentials, absolute home paths, private project content or personal names in M5 paths and shell sources; the synthetic fixtures use invented values. | Verified by `scripts/check-privacy-m5.mjs`, `scripts/check-shell.mjs` and the onboarding guard test. No action. |
| Tags | No release tag exists. | Tag `v0.1.0` only after the blocker above is cleared; maintainer-only. |

## Gate

Publication requires: author-metadata remediation across the full history, a
clean-machine build from the public repository, and a fresh review of the
author fields. Until then the repository stays private (ADR-0011).
