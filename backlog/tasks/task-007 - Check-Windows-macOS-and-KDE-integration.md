---
id: TASK-007
title: Check Windows, macOS, and KDE integration
status: To Do
assignee: []
created_date: '2026-12-11T22:53:31Z'
labels:
  - noteliner
  - pageliner
  - threadliner
  - blockliner
  - medialiner
  - printliner
  - hand-check
dependencies: []
priority: medium
type: task
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This needs a real desktop, real hardware, or an account, so it cannot be automated or done by Claude. The apps are built on Windows and macOS by CI, and are developed on GNOME. The parts that talk to the desktop have not been tried anywhere else.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Clipboard image paste works in NoteLiner on each system
- [ ] #2 File dialogs, and drag-and-drop from the file manager, work on each system
- [ ] #3 Notifications show on each system
- [ ] #4 The custom title bar moves, resizes, snaps, and maximizes the window on each system
- [ ] #5 Shortcuts work on a non-US keyboard layout
- [ ] #6 Trackpad scrolling and zoom work, including on BlockLiner's canvas and MediaLiner's grid
- [ ] #7 Alt+drag rectangular selection works where Alt+drag moves windows, or the docs say what to use
- [ ] #8 BlockLiner: opening a `.mmd` file from the file manager opens it in BlockLiner
- [ ] #9 MediaLiner: plugged-in drives and media devices are listed on Windows
- [ ] #10 PrintLiner: the sign-in token is kept in the system keychain on each system
<!-- AC:END -->
