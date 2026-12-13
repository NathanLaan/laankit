---
id: TASK-030
title: A replaced picture stays on the slide while presenting
status: To Do
assignee: []
created_date: '2026-12-11T22:53:41Z'
labels:
  - noteliner
dependencies: []
priority: low
type: bug
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Slide pictures are cached by file name. If you replace a picture with another of the same name while a presentation is running, the slide keeps showing the old one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A picture replaced on disk under the same name shows on the slide without restarting the presentation
- [ ] #2 A test covers it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
