---
id: TASK-026.05
title: 'PrintLiner P8: kiosk mode'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:39Z'
labels:
  - printliner
dependencies:
  - TASK-026.04
documentation:
  - docs/plans/plan-printliner.md
parent_task_id: TASK-026
priority: medium
type: feature
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The touch screen beside the printers: `--kiosk`, full screen, the admin PIN, the return to the first screen when idle, and touch-sized controls.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 UI tests cover lock, unlock, and the idle return
- [ ] #2 The team uses it for a day on the kiosk machine
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
