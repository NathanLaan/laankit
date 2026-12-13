---
id: TASK-020
title: 'PageLiner: arrow keys may turn EPUB pages while a dialog is open'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:34Z'
labels:
  - pageliner
dependencies: []
priority: low
type: bug
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With a dialog open that has no text field, the arrow keys may still reach the EPUB view behind it and turn pages. This was suspected and never tested.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A UI test opens a dialog over an EPUB and presses the paging keys
- [ ] #2 The page does not turn while any dialog is open
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
