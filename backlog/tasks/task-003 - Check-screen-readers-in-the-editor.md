---
id: TASK-003
title: Check screen readers in the editor
status: To Do
assignee: []
created_date: '2026-12-11T22:53:30Z'
labels:
  - noteliner
  - shared
  - hand-check
dependencies: []
priority: high
type: task
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This needs a real desktop, real hardware, or an account, so it cannot be automated or done by Claude. The editor draws its own text and reports it to screen readers through AccessKit. Nobody has listened to it with a real screen reader. The TextEdit fallback engine is kept until this passes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Orca: the visible lines are read, and the caret and selection are announced
- [ ] #2 NVDA: the same
- [ ] #3 VoiceOver: the same
- [ ] #4 Reading still works after scrolling a long note
- [ ] #5 BlockLiner: the shapes and connectors on the canvas are announced with their labels
- [ ] #6 MediaLiner and PrintLiner: the grid of photos and the printer cards are announced
<!-- AC:END -->
