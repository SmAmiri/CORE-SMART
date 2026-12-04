# Project Advancement System - design

- Status: Accepted (2026-12-04, maintainer) - direction only; each milestone still needs an approved card
- Date: 2026-12-04
- Decisions basis: [ADR-0020](adr/0020-project-advancement-system-and-v02-ordering.md) (Accepted)

This document records direction only. It does not authorise Mission Engine,
Project Graph storage, AI Council, engineering integrations or collaboration
code. Those milestones need their own approved cards and, where foundational,
their own proposed ADRs.

## 1. Position and cycle

CORE-SMART is a local-first Project Advancement System: it helps a human
manager turn a vision into missions, execution, evidence, decisions and
learning. It is not a clone of a note vault, issue tracker or chat interface.
Project files are the source of truth; every projection is disposable.

The target cycle is Observe - Orient - Decide - Mission - Execute - Verify -
Learn - Advance. AI analyses and proposes; humans decide and approve. A
project advances when ambiguity falls, evidence appears or a decision is
made - not only when a task is closed.

## 2. Mission as the unit of controlled execution

A Mission is a proposal-first unit with a stable id, expected outcome,
purpose, scope and out-of-scope boundaries, inputs, outputs, measurable
acceptance criteria, required evidence, owner, independent reviewer, allowed
tools, write policy, budget, dependencies, status, provenance, result and
learning. Status values are proposed, approved, running, review, accepted,
rejected and blocked. No Mission may apply a change directly; a completed
Mission returns evidence and proposals to a human review queue.

Mission is a later milestone. Its schema, storage and execution contract must
be accepted in a focused ADR before implementation.

## 3. Project Graph as a disposable projection

Adapters and bindings read project files (Markdown, JSON Canvas, source, PDF,
DOCX metadata where supported) into normalised entities and relations. From
that projection we derive search indexes, evidence views, dashboards and AI
context. Deleting the projection leaves every project file untouched; the
projection is versioned and carries source pointers so it can be rebuilt.
GG-SMART is an acceptance workspace, never a hard-coded schema.

## 4. Provenance and evidence

Important data carries source, observed date, effective date, owner,
confidence level, last confirmation, freshness and confirming or conflicting
relations. Confidence levels are observed, reported, proposed, approved,
implemented, tested, validated and superseded. Being mentioned in a document
is not the same as being verified. A claim without evidence is shown as such
instead of being silently trusted.

## 5. Entity and relation extension points

The extension mechanism is declarative method packs and manifest bindings,
not kernel special cases. Candidate entity families are management and
strategy (vision, objective, plan, section, work-item, current-point, problem,
risk, decision, mission), engineering (requirement, component, interface,
bom-item, design, prototype, test, measurement, defect, experiment) and
knowledge (source, claim, evidence, assumption, constraint, learning,
report). Candidate relations include decomposes_into, contains, blocks,
resolves, realised_by, verified_by, produces, supports, advances, depends_on,
generated_by, approved_by and derived_from. New entity families require a
pack contract or an accepted ADR; none is added by the board card.

## 6. Agent roles and permission boundaries

Multi-model means role-based selection, not broadcasting every question.
Candidate roles are Strategist, Planner, Researcher, Domain Engineer,
Executor, Verifier, Critic and Synthesiser. Write permissions differ by
role: analysis and planning roles are proposal-only, Executor works in an
isolated branch or worktree and still produces proposals, Verifier produces
evidence only, Critic produces reports only. Internal model conversation is
never project memory; only explicit artifacts enter the review queue.

## 7. Integration maturity: inspect, propose, execute

Every external integration matures in three stages. Inspect reads and reports
status only. Propose produces a diff and a reason. Execute is allowed only
after a security contract and explicit human approval. Priority order for
later work is Git/CI, firmware builds, experiment data (CSV/JSON), BOM, PCB
reports, CAD metadata, research references and simulation tools. Connecting
a tool never implies sending private data to a cloud provider.

## 8. Model routing, cost and privacy controls

A future router selects a provider by mission type, reasoning need, context
length, required tools, confidentiality, cost, latency and past performance
on the same mission type. Local models are preferred for private or
repetitive work; cloud reasoning requires explicit user consent. Each agent
run declares token and cost ceilings, time and iteration limits, allowed
tools and paths, a stop condition and an escalation condition. Missing input
must produce a blocked: missing-input result, never a guess.

## 9. Collaboration direction

Collaboration is Git-based first: branches or worktrees, review assignment,
signed approvals and conflict handling. Optional encrypted sync may be added
later and is never a precondition for using the product. AI-originated writes
remain proposals and human approval remains mandatory.

## 10. GG-SMART acceptance scenarios (read-only)

GG-SMART is used only to check that the generic contracts work on a complex,
Persian, multi-discipline project. The acceptance checks are: open the folder
and read Unicode paths without changing files; show the current plan, section,
work item and current point from bindings; surface open problems and
decisions; report stale or conflicting repository names and stale claims;
flag claims without evidence; turn the water-and-mist design work into
measurable steps without inventing data; detect missing pump-selection inputs
instead of guessing; keep the folder hash unchanged; and present every
proposal with diff, reason and evidence. If no safe board-compatible table
binding exists, report the binding gap and propose a separate onboarding card
rather than rewriting prose into fake task data.

## 11. Relationship to the current card

Only V0.2.1 is in scope now: a read-only board over one table binding with a
mapped status field. Everything described above is direction, not committed
scope.
