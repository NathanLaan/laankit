---
id: TASK-014
title: Enter in a list is slow in a very large note
status: To Do
assignee: []
created_date: '2026-12-11T22:53:33Z'
labels:
  - noteliner
  - shared
dependencies: []
priority: low
type: enhancement
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
List continuation scans the whole note on Enter. At 50,000 lines it takes 8.8 ms at the 95th percentile, which is over half a frame.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Enter inside a list in a 50,000-line note takes about as long as Enter outside one
- [ ] #2 The benchmark or test that measured it records the new figure
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
