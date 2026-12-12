---
name: saas-progress
description: Assess and maintain implementation progress for the SaaS starter kit using slice acceptance criteria and current evidence; use when checking progress or updating it after development work.
---

# SaaS implementation progress

Treat `docs/engineering/IMPLEMENTATION_ROADMAP.md`, relevant acceptance IDs and `docs/engineering/DEFINITION_OF_DONE.md` as the criteria; `docs/engineering/PROGRESS.md` is a summary, not proof. Inspect relevant actual files, git changes and available test results before assessing progress. A file's presence, an old passing result or compilation alone does not prove a journey works. Do not run expensive or external tests merely to report status; state what was inspected and what remains unverified.

For each affected slice, reconcile contract, database, backend, frontend, tests and operations as applicable. Use not started, in progress, awaiting verification, blocked or complete. Mark complete only with current evidence for applicable gates, including integrated real API/DB and E2E for functional journeys. Record evidence paths or commands and dates, and distinguish actual results from unrun checks; identify stale evidence after relevant changes. Do not invent completion percentages, vendor compatibility or decisions.

Update `docs/engineering/PROGRESS.md` when implementation or verification status changes: record the affected status, evidence, blockers and next useful step. Preserve unrelated entries and existing history; make concise dated entries for meaningful changes. A read-only progress question does not by itself authorize modifications. If progress cannot be determined, say so rather than guessing. Follow root AGENTS.md and applicable scoped instructions.
