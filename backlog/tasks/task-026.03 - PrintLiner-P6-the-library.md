---
id: TASK-026.03
title: 'PrintLiner P6: the library'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:38Z'
labels:
  - printliner
dependencies:
  - TASK-026.02
documentation:
  - docs/plans/plan-printliner.md
parent_task_id: TASK-026
priority: medium
type: feature
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The kiosk offers a curated set of prints. This phase reads sliced 3MF files, keeps the library, and adds the controls that P5 allows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An unsliced or mismatched 3MF is refused with a reason
- [ ] #2 A published item shows its preview and its printer's live state
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
