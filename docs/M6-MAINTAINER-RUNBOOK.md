# M6.5 maintainer runbook

> Historical checklist. Every step below was completed on explicit
> maintainer instruction for v0.1.0; see
> [M6-ACCEPTANCE.md](M6-ACCEPTANCE.md). It is retained only as a record and
> must not be treated as pending work.

These were the remaining release actions. They are maintainer-only under
ADR-0011, ADR-0012 and [ADR-0018](adr/0018-m6-release-and-privacy-decisions.md).
The AI has not tagged the release, pushed the pending commits, changed
visibility, published artifacts or retired the legacy dashboard.

## Preconditions

- The M6 gate decision in [M6-ACCEPTANCE.md](M6-ACCEPTANCE.md) is filled in,
  and every gate from M1 to M5 is approved.
- README screenshots are added by the maintainer.
- Local `main` contains the M6.3 and M6.4 commits; the private remote is
  still behind until the maintainer pushes.

## Steps

1. Review the evidence once more:

   ```bash
   bash scripts/acceptance-m6.sh
   ```

2. Push the pending commits to the private remote:

   ```bash
   git push origin main
   ```

3. Add the screenshots, commit them and push.

4. Create and push the release tag with the noreply identity so the tag object
   carries no personal data. Do **not** push the local `pre-rewrite` tag:

   ```bash
   git -c user.name="SmAmiri" -c user.email="1016343+SmAmiri@users.noreply.github.com" \
     tag -a v0.1.0 -m "v0.1.0"
   git push origin v0.1.0
   ```

5. Flip the repository to public only after the gate is approved:

   ```bash
   gh repo edit SmAmiri/CORE-SMART --visibility public \
     --accept-visibility-change-consequences
   ```

6. Attach the Linux artifacts to the release:

   ```bash
   gh release create v0.1.0 \
     target/release/bundle/appimage/CORE-SMART_0.1.0_amd64.AppImage \
     target/release/bundle/deb/CORE-SMART_0.1.0_amd64.deb \
     --title "v0.1.0" \
     --notes "v0.1.0: local-first CORE-SMART with AppImage and deb packages."
   ```

7. Retire the legacy dashboard service and archive its files (ADR-0012).

## Verification

```bash
git ls-remote --tags origin
gh repo view SmAmiri/CORE-SMART --json visibility
gh release view v0.1.0
```
