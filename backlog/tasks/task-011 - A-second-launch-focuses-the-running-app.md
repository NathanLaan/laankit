---
id: TASK-011
title: A second launch focuses the running app
status: To Do
assignee: []
created_date: '2026-12-11T22:53:32Z'
labels:
  - shared
  - noteliner
  - pageliner
  - threadliner
  - blockliner
  - medialiner
  - printliner
dependencies: []
priority: high
type: feature
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Starting an app that is already running opens a second copy, with its own window on the same data. It is the most noticeable gap next to other desktop apps, and two copies writing the same files can lose changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Starting an app that is already running brings its window forward, and the second process exits
- [ ] #2 A file or project given to the second launch is opened by the running app
- [ ] #3 Each app is its own instance: NoteLiner running does not stop PageLiner starting
- [ ] #4 It works on Linux, Windows, and macOS
- [ ] #5 The docs describe it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
