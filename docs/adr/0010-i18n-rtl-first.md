# ADR-0010: Fluent i18n, RTL first-class, English and Persian at v0.1

- Status: Proposed
- Date: 2026-12-01

## Decision
UI strings live in Fluent catalogues; `en` and `fa` ship at v0.1 with a test
that every key exists in both. Layout uses logical CSS properties; RTL and
Persian file paths are part of the test suite. More languages are added by
contributors.
