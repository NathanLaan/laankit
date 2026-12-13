---
id: TASK-001
title: Stop Presenting has no keyboard shortcut
status: To Do
assignee: []
created_date: '2026-12-11T22:49:40Z'
updated_date: '2026-12-11T22:49:55Z'
labels:
  - noteliner
dependencies: []
priority: low
type: enhancement
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Stop Presenting command in NoteLiner can be run from the toolbar and the Command Palette, but it has no key. Escape works only while the presentation window has the keyboard.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A key stops the presentation while the NoteLiner window has the keyboard
- [ ] #2 The key is listed on the keyboard shortcuts help page
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
