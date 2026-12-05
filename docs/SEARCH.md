# Local search and indexing (M8)

CORE-SMART search is local, offline and disposable. Its scope is the whole
project folder with exclusions (ADR-0024). It never writes into the
opened project, never calls a cloud service, model or embedding API, and
never sends file content or queries anywhere (ADR-0023, Proposed).

## Engine and dependency decision

The engine is SQLite FTS5 with its native bm25() ranking, accessed through
rusqlite 0.32.1 (bundled, MIT/Apache-2.0 dual licence). It was already
added in M8.1 for the first index prototype, is embedded, needs no daemon,
and provides BM25 out of the box. Tantivy was evaluated but deferred: it
would add a large dependency tree and grow the AppImage and deb artifacts
without a functional gain for this milestone. The desktop UI never touches
the engine; it calls one typed read-only command through the kernel.

## Where the index lives

Each workspace gets one database named fulltext-index.sqlite3 under
CORE-SMART Data / <sha256 of the canonical workspace path> / . The hash
is internal only. No absolute path, cache key or hash is displayed in the
UI, CLI output, logs, snapshots or error messages.

## What is discovered

Markdown files (.md and .markdown) are discovered below the canonical
project root. Excluded: symlinks of any kind, dot-directories, .git,
node_modules, target, dist, build, vendor, __pycache__, coverage, paths
listed in a root .gitignore (basic exact or directory-prefix patterns,
negations ignored), files above 2 MiB and files that are not valid UTF-8.
Skipped files get a diagnostic with a relative path. JSON Canvas is not
indexed: the repository has no Canvas text parser or contract, so adding
one would be a new kernel contract outside this milestone.

## Document model

Every Markdown file becomes section-scoped documents with one-based
line_start and line_end, a title (front matter title, first H1 or file
stem), headings, body, task text, section name and a content hash.
Checkbox items become task documents with task:open / task:done state.
Code fences are indexed as ordinary text, but a checkbox inside a fence
is never a task. Front matter supplies a title and is excluded from body.

## BM25 field weights

title and file name have the highest weight, then headings, then task
text and section name, then relative path, with body as the base. These
are fixed by behavioural tests (a matching title outranks a scattered
body match), not by score snapshots.

## Query syntax

- Plain words are ANDed: authentication failure
- Quoted phrase: "reviewable proposal"
- Path filter: path:docs or path:"architecture decisions"
- Section filter: section:decision or section:"open questions"
- Task filter: task:any, task:open, task:done
- Negation: -path:archive, -"deprecated flow"
- Explicit OR: auth OR authentication

Parentheses are not supported in this version and produce a clear error.
An unknown operator is an error, never silently ignored. An empty query
returns no results and a help state. Invalid queries return a non-zero
exit code in the CLI and an error state in the UI.

مثال فارسی: section:تصمیم task:open احراز-هویت

## Tokenisation and fuzzy fallback

Tokens are Unicode-aware and lowercased; Persian ZWNJ and ZWJ are removed.
There is no Persian stemming: a simple deterministic rule is safer than
an unreliable analyser. Exact tokens and BM25 run first. Fuzzy matching
with edit distance 1 (2 for tokens of eight characters or more) runs only
when fewer than three exact hits exist, only for tokens of at least five
characters, never for paths, operators or task values. Fuzzy hits rank
below exact hits and are labelled in the UI. The query is never rewritten.

## Lifecycle and status

An explicit rebuild creates a temporary database and publishes it with an
atomic rename, so a crash or corruption never leaves a half-written index.
Incremental update adds changed files, removes deleted ones and keeps
counters for scanned, indexed, skipped, errored and removed files. Status
is ready, building, stale, failed or missing; a cheap metadata freshness
check runs before search. Cancellation is an atomic flag, since the
workspace has no other cancellation infrastructure.

To rebuild: coresmart search-build [project-path]
To clear: delete the hashed workspace folder under CORE-SMART Data.

## CLI

coresmart search "<query>" [project-path] [--json]
coresmart search-build [project-path]

Default output is human-readable and shows relative path, line, section,
kind and a short escaped snippet. Exit code 0 means a successful search,
including zero results; invalid query, invalid project or index failure
return non-zero. --json follows the existing inspect JSON contract.

## Known limitations

- No semantic search, embeddings, vector database, AI answer or cloud index.
- No parentheses, regex, Datalog or property queries.
- No editing from results; opening a result is read-only and focuses the line.
- No JSON Canvas indexing and no Persian stemming.
- .gitignore handling is basic: exact names and directory prefixes at the root.
- Large files above 2 MiB and non-UTF-8 files are skipped with diagnostics.
