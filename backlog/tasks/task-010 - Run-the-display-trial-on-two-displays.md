---
id: TASK-010
title: Run the display trial on two displays
status: To Do
assignee: []
created_date: '2026-12-11T22:53:32Z'
labels:
  - noteliner
  - hand-check
dependencies: []
documentation:
  - docs/plans/plan-noteliner-present-display.md
priority: medium
type: task
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This needs a real desktop, real hardware, or an account, so it cannot be automated or done by Claude. Choosing the display to present on was built without the trial the plan asked for, so questions U1 to U7 in the plan are still open. The trial program is `cargo run -p noteliner-slides --example displays`. Since then the presentation became a window of its own, which also needs a run on two displays.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 U1 to U7 each have a written answer in the plan for GNOME Wayland, KDE Wayland, X11, Windows, and macOS, where a machine is at hand
- [ ] #2 A presentation with the speaker view is run on two displays: it opens on the display NoteLiner is not on, Next display moves it, and F11 leaves and enters full screen
- [ ] #3 Swap displays is tried on X11, Windows, and macOS
<!-- AC:END -->
