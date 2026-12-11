---
id: TASK-031
title: Decide whether the focus hand-over to the presentation window is needed
status: To Do
assignee: []
created_date: '2026-12-11T22:53:42Z'
labels:
  - noteliner
  - hand-check
dependencies: []
priority: low
type: chore
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
`hand_over_focus` in NoteLiner's `app.rs` asks the desktop for an activation token before the presentation window opens. It was added while chasing a keyboard bug whose real cause was elsewhere, and there is no evidence that it does anything. It delays the window by up to 0.3 seconds.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On GNOME Wayland the presentation window is tried with and without the hand-over: does it get the keyboard when it opens?
- [ ] #2 The hand-over is removed if it makes no difference, or a comment records what it fixes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
