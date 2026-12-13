---
id: TASK-018
title: 'ThreadLiner: Help in its own window'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:34Z'
labels:
  - threadliner
dependencies: []
priority: low
type: enhancement
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ThreadLiner's Help is a full-size dialog, so you cannot read it beside the article list. NoteLiner's Help is a window of its own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Help opens in a separate window that can sit beside the main one
- [ ] #2 The main window stays usable while Help is open
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
