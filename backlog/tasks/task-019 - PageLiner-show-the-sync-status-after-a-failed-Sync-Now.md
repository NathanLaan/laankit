---
id: TASK-019
title: 'PageLiner: show the sync status after a failed Sync Now'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:34Z'
labels:
  - pageliner
dependencies: []
priority: low
type: enhancement
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When Sync Now fails, PageLiner shows the error and nothing else. The status does not say that the last sync failed, or when the last good one was.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a failed sync the status shows that it failed, and when the last successful sync was
- [ ] #2 The next successful sync clears it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
