# ADR-0033: Ideation resources, images and documents linked to idea cards

- Status: Proposed
- Date: 2026-12-11
- Basis: the maintainer's brief of 2026-12-11 ("بررسی و تکمیل قابلیت تصاویر و منابع در فضای ایده‌پردازی CORE-SMART"), ADR-0006, ADR-0031, ADR-0032 (proposed)

## Context

ADR-0032 lets the user copy an image (png, jpg, gif, webp, up to 10 MB) into
`ایده‌پردازی/الهامات و منابع/` and place it on the board as a small picture.
The maintainer now asks for images, PDF, text, Markdown, Word, HTML and other
common files that the user can add, view large, read, open in the system's
own application, attach to one or more cards, annotate, find, replace and
delete, without leaving the ideation space and without putting the
project's own files at risk. AI features are out of scope.

## Decision (proposed)

1. **Where resources live.** A resource is an ordinary file in
   `ایده‌پردازی/الهامات و منابع/` (sub-folders allowed). Adding copies the
   chosen file there under a free name (`name (2).ext` when taken); the
   source is never moved or changed and an existing file is never replaced.
   A file that already lies inside `ایده‌پردازی/` is referred to where it is.
   Names keep their Persian letters. Files up to 100 MB. Program files
   (exe, sh, bat, msi, jar, py, …) are neither added nor opened.
2. **How the board refers to them.** By the path relative to the project
   root, so moving the whole project keeps every link. In the JSON Canvas
   board (ADR-0032):
   - a resource card is a `file` node (any kind, not only images);
   - resources attached to a text card are listed in the card's
     `coresmartResources` array; one resource may be attached to any number
     of cards and also appear as its own card;
   - the user's note about a resource is in the top-level
     `coresmartResourceNotes` object, keyed by path.
   Other canvas tools keep these fields. Every saved path must stay inside
   `ایده‌پردازی/` (checked on save).
3. **Viewing inside the application.** Images in a viewer with fit, 100 %
   and zoom steps (25 to 400 %); PDF in the webview's built-in viewer (paging
   and zoom; no new dependency); text and Markdown as text (Markdown headings
   and lists recognised, never rendered as HTML); Word (.docx) as its
   paragraph text, extracted in Rust with the `flate2` crate that was already
   in the dependency tree; HTML in a sandboxed frame with no scripts and a
   content policy that blocks every network load. Other files (.doc, .odt,
   .xlsx, …) and anything too long or damaged offer "Open with system
   application" and "Show in folder". Only files inside `ایده‌پردازی/` are
   read, never through a link; a damaged file shows a message, never breaks
   the board.
4. **Managing.** A "Resources" tab beside "Suggestions" lists every file and
   every missing file the board still refers to, with kind, size and number
   of uses, and can be searched by name or note. "Replace with another file"
   adds the new file and moves every reference to it; the old file stays.
   "Choose the file again" re-links a missing file the same way.
5. **Removing.** Removing a resource from a card or deleting its card never
   deletes the file. Deleting the file itself is a separate, explicit action
   that always asks for confirmation and says how many places use it; the
   references are removed from the board first, and the backend refuses to
   delete a file the board on disk still uses unless the user confirmed.
   Only regular files inside `الهامات و منابع` can be deleted; never the
   board, never anything outside it. Deletion is final (no recycle bin).

## Amends (if accepted)

- ADR-0032 decision 5 (narrow write path): it also covers copying any
  supported file (not only images) into `الهامات و منابع`, and deleting a
  file there on the user's explicit confirmation.
- ADR-0031 decision 5: CORE-SMART now lists and reads files in
  `ایده‌پردازی/` for viewing, and may delete a file in `الهامات و منابع` only
  on that explicit request.

## Open questions for the maintainer

1. Accept deletion of resource files from inside CORE-SMART (decision 5), or
   only remove references and leave deleting to the file manager?
2. Should deletion move the file to the system's recycle bin instead (needs
   a new dependency or per-OS code)?
3. Are 100 MB per file and the program-file block list right?
4. Should resource text (Word, Markdown, PDF) become searchable in the
   search screen (a later change to ADR-0023)?

## Alternatives considered

Linking files where they are instead of copying (rejected: links break when
the source moves and the project stops being self-contained); a sidecar
index file for notes and links (rejected: a second source of truth next to
the board); pdf.js or a docx library as new dependencies (rejected: the
webview already shows PDF and a .docx body is a small XML part).
