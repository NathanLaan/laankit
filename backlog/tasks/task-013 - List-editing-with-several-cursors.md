---
id: TASK-013
title: List editing with several cursors
status: To Do
assignee: []
created_date: '2026-12-11T22:53:33Z'
labels:
  - noteliner
  - shared
dependencies: []
priority: medium
type: enhancement
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With more than one cursor, list continuation on Enter, Tab, and the list buttons act on the primary cursor only. The other cursors get a plain edit, so the lines end up different.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Enter continues the list at every cursor
- [ ] #2 Tab and Shift+Tab indent and outdent at every cursor
- [ ] #3 The ordered and unordered list buttons act on every cursor's lines
- [ ] #4 Ordered lists are renumbered once, after all the edits
- [ ] #5 One undo step undoes the whole edit
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
