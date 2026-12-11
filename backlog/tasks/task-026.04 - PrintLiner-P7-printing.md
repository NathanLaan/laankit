---
id: TASK-026.04
title: 'PrintLiner P7: printing'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:39Z'
labels:
  - printliner
dependencies:
  - TASK-026.03
documentation:
  - docs/plans/plan-printliner.md
parent_task_id: TASK-026
priority: medium
type: feature
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Sending a print, and following it to the end: the hand-off chosen in P5, the confirm dialog, and the Jobs view that matches a sent print to the printer's task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One real print on each lab model is sent and tracked to finished
- [ ] #2 A failed print shows its reason
- [ ] #3 The matching tests pass
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
