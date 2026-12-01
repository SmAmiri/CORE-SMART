# Vision

## Problem

Serious projects — hardware, software, research, a business — are steered by a
handful of living documents: where we are going, what the current plan is,
what blocks us, what we decided and why, what we do next. Today these live in
note apps that do not understand them, task apps that flatten them into to-dos,
and AI chats that forget them.

## Goal

CORE-SMART is a command center that **understands the structure of a project
written in plain files**, applies **proven methods of strategic and structured
thinking** to it, and brings **AI models and tools** to bear on it — while the
human stays the decision-maker and the files stay the record.

## Principles

1. **Files are the truth.** Markdown, JSON Canvas and Git are the record. Any
   index or cache can be deleted and rebuilt.
2. **Zero footprint by default.** Opening a project must not create, rename or
   modify anything inside it. Writing happens only on an explicit user action.
3. **Memory lives in the project, not in a model.** The state recorded in the
   project must be enough to resume work — with any model, or none.
4. **AI proposes, the human decides.** No AI-originated change reaches a file
   without an approval path the user configured. Every change is attributable.
5. **Methods are data.** Thinking methods ship as declarative packs that users
   can read, fork and share. The kernel knows no specific method.
6. **Open standards over private formats.** Markdown, JSON Canvas, MCP, Agent
   Skills, Fluent, JSON Schema.
7. **Small kernel, stable contracts.** Extension points are versioned and
   tested; features are built on them, including our own.
8. **Bidirectional and multilingual from day one.** RTL layout and non-Latin
   paths are first-class, not an afterthought.

## Who it is for

- An individual or small team running long, multi-discipline projects.
- People who already keep project knowledge in Markdown (Obsidian, Git).
- People who use several AI models and agents and want one controlled place to
  point them at their project.

## Non-goals (for v0.x)

- A general note-taking app or Obsidian replacement (editing is basic; deep
  editing stays in your editor of choice).
- A time tracker, habit tracker or personal to-do app.
- Cloud sync or multi-user real-time collaboration (Git remains the sync
  layer).
- Mobile apps.
- Hosting or training models.

## Success at v0.1

A real project such as a G&G^SMART-style control folder opens in CORE-SMART
with no file written to it, its current plan, current point, problems and
decisions are shown correctly, a decision can be recorded through a reviewed
proposal, and an external AI agent can read the project through MCP.
