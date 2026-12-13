---
id: TASK-015
title: Remove the TextEdit fallback editor engine
status: To Do
assignee: []
created_date: '2026-12-11T22:53:33Z'
labels:
  - noteliner
  - shared
dependencies:
  - TASK-002
  - TASK-003
priority: medium
type: chore
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The editor still carries its first engine, built on egui's TextEdit, selected with `LAANKIT_EDITOR_ENGINE=textedit`. It was kept as a way back until input methods and screen readers were checked by hand on the new engine. It is a second code path to keep working.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The TextEdit engine and `LAANKIT_EDITOR_ENGINE` are gone
- [ ] #2 The READMEs no longer mention the fallback
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
