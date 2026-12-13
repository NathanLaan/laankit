---
id: TASK-025.04
title: 'APT phase 4: client install and docs'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:37Z'
labels:
  - packaging
  - docs
dependencies:
  - TASK-025.03
documentation:
  - docs/plans/plan-apt-repository.md
parent_task_id: TASK-025
priority: medium
type: task
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
People need the two commands that add the key and the source, and the apps' update check should not tell an APT user to download a package by hand.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The README and each app's README give the install commands
- [ ] #2 The update check behaves as the plan's Update check section says
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
