# ADR-0037: Two themes (light/dark) with system default and manual switch

- Status: Proposed
- Date: 2026-12-17
- Basis: user request for a light/dark theme choice; existing implementation
  `apps/desktop/src/theme.ts`, `apps/desktop/src/ThemeSwitch.tsx` and their use
  in `apps/desktop/src/App.tsx`

## Context

The desktop shell needs a light and a dark theme. CORE-SMART already follows
the OS `prefers-color-scheme` through CSS, and the user asked for two themes
plus a switch in the UI that overrides the OS. No earlier ADR records this
choice. The preference is presentation state of the shell, not project data:
it must not write into a project folder or the project registry.

## Decision (proposed clauses)

1. **Two themes.** The app has exactly `light` and `dark`. There is no third
   "system" value stored: the default follows the OS until the user makes an
   explicit choice.
2. **Default from the system.** With no saved choice, `data-theme` is absent
   from the document root, so the CSS follows `prefers-color-scheme` live;
   `systemTheme()` maps the OS preference to one of the two themes.
3. **Manual selection.** `ThemeSwitch` offers the two themes side by side
   (`aria-pressed` marks the active one). Choosing one applies
   `data-theme="light"` or `data-theme="dark"` to the document root, which
   wins over the OS, and the app stops following OS changes.
4. **Storage.** The explicit choice is saved in `localStorage` under the key
   `coresmart-theme`, with only the values `"light"` or `"dark"`. Unknown
   values are ignored (treated as no saved choice); blocked or full storage
   is non-fatal and the theme still applies for the current run.
5. **Placement.** The switch is reachable from the start page header and from
   the home's collapsed Tools panel while a project is open. Selecting a
   theme touches no project file, outline, workshop or registry entry.

## Consequences

The app opens on the OS theme on a fresh machine and remembers a manual
choice for the next run. Storing the preference in `localStorage` keeps it
per shell installation rather than per project, and it never enters Git or
project folders.
