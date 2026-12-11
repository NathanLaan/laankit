---
id: TASK-025.05
title: 'APT phase 5: end-to-end validation'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:37Z'
labels:
  - packaging
  - hand-check
dependencies:
  - TASK-025.04
documentation:
  - docs/plans/plan-apt-repository.md
parent_task_id: TASK-025
priority: medium
type: task
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This needs a real desktop, real hardware, or an account, so it cannot be automated or done by Claude. The whole path, from a tag to `apt upgrade` on a clean machine, has to be run once for real before the repository is announced.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every check in the plan's phase 5 passes on a clean Debian 13
<!-- AC:END -->
