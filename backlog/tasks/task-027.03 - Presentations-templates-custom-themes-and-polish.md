---
id: TASK-027.03
title: 'Presentations: templates, custom themes, and polish'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:40Z'
labels:
  - noteliner
dependencies: []
documentation:
  - apps/noteliner/docs/plans/plan-presentations.md
parent_task_id: TASK-027
priority: low
type: enhancement
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Phase 5 of the plan: starter presentation templates and slide snippets, themes of your own, transitions, and top-aligned `split` and `grid` slides that leave empty space at the bottom.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new project has starter presentation templates
- [ ] #2 A project can hold its own slide themes
- [ ] #3 A sparse `split` or `grid` slide is balanced on the slide
- [ ] #4 The help pages describe each
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
