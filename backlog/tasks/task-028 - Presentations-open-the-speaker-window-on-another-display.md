---
id: TASK-028
title: 'Presentations: open the speaker window on another display'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:41Z'
labels:
  - noteliner
dependencies:
  - TASK-010
documentation:
  - docs/plans/plan-noteliner-present-display.md
priority: low
type: enhancement
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The speaker view opens wherever the system puts it, often on the display the audience sees. Placing it needs display positions in units that differ between systems, and a wrong guess puts the window off the screen, so it waits for the trial.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With two displays the speaker view opens on the one the presentation is not on, on each system where the trial showed it can
- [ ] #2 With one display nothing changes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
