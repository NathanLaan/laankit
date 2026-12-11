---
id: TASK-026.06
title: 'PrintLiner P9: release 1.0.0'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:39Z'
labels:
  - printliner
  - packaging
  - docs
dependencies:
  - TASK-026.05
documentation:
  - docs/plans/plan-printliner.md
parent_task_id: TASK-026
priority: medium
type: task
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Docs, the security notes, and packages for Linux, Windows, and macOS.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `SECURITY.md` covers PrintLiner's token and PIN
- [ ] #2 A draft GitHub release holds PrintLiner 1.0.0 packages for the three systems
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
