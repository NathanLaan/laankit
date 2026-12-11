---
id: TASK-005
title: Check sync against the real git remote
status: To Do
assignee: []
created_date: '2026-12-11T22:53:31Z'
labels:
  - threadliner
  - pageliner
  - hand-check
dependencies: []
priority: medium
type: task
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This needs a real desktop, real hardware, or an account, so it cannot be automated or done by Claude. ThreadLiner and PageLiner sync their data through git. The sync has been tested against local repositories only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 ThreadLiner: Sync Now pushes and pulls against the real remote
- [ ] #2 PageLiner: the same
- [ ] #3 A change made on a second machine arrives, and a conflict is reported and not lost
<!-- AC:END -->
