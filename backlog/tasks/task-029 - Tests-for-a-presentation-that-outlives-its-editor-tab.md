---
id: TASK-029
title: Tests for a presentation that outlives its editor tab
status: To Do
assignee: []
created_date: '2026-12-11T22:53:41Z'
labels:
  - noteliner
dependencies: []
priority: medium
type: task
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A presentation keeps running when you open another note, and follows edits made to its note. Three cases have no test: an edit to the presented note while its tab is in the background, deleting the presented note, and closing the project.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test edits the presented note in a background tab and sees the slide change
- [ ] #2 A test deletes the presented note and sees the presentation stop
- [ ] #3 A test closes the project and sees the presentation stop
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
