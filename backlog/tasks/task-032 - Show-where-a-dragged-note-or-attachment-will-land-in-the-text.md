---
id: TASK-032
title: Show where a dragged note or attachment will land in the text
status: To Do
assignee: []
created_date: '2026-12-11T22:53:42Z'
labels:
  - noteliner
  - shared
dependencies: []
priority: low
type: enhancement
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dragging a note from the Files pane or an attachment from the Attachments pane onto the text inserts a link where you let go. Nothing shows that place while you drag, so the link can land a line or a word away from where you meant.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While a note or an attachment is dragged over the text, a caret shows where the link will go
- [ ] #2 The caret goes when the drag leaves the text or ends
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
