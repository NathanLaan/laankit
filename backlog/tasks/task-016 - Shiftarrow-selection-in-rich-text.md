---
id: TASK-016
title: Shift+arrow selection in rich text
status: To Do
assignee: []
created_date: '2026-12-11T22:53:33Z'
labels:
  - shared
  - threadliner
  - pageliner
  - noteliner
dependencies: []
priority: medium
type: feature
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Text in the rich text view (ThreadLiner articles, PageLiner EPUB pages, and NoteLiner's preview) can be selected with the mouse only. There is no keyboard caret, so Shift+arrow does nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A click places a caret, and Shift+arrow, Shift+Home, and Shift+End extend a selection from it
- [ ] #2 Ctrl+C copies the selection
- [ ] #3 PageLiner's paging keys still turn pages when no selection is being made
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
