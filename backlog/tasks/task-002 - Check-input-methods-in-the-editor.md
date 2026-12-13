---
id: TASK-002
title: Check input methods in the editor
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
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This needs a real desktop, real hardware, or an account, so it cannot be automated or done by Claude. The Markdown editor (`laankit-editor`) has its own text engine, and composing text with an input method has only been tested headless. The TextEdit fallback engine is kept until this passes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 IBus or Fcitx on Wayland: inline composition, the candidate window's position, commit, and cancel all work in a NoteLiner note
- [ ] #2 IBus or Fcitx on X11: the same
- [ ] #3 Windows TSF: the same
- [ ] #4 macOS: the same
- [ ] #5 Enter and Backspace while composing go to the input method, not to the list editing
- [ ] #6 BlockLiner: a shape's label can be typed with an input method
- [ ] #7 MediaLiner and PrintLiner: text fields (folder names, sign-in) take composed text
<!-- AC:END -->
