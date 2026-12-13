---
id: TASK-025.06
title: 'APT phase 6: arm64 and key rotation'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:37Z'
labels:
  - packaging
dependencies:
  - TASK-025.05
documentation:
  - docs/plans/plan-apt-repository.md
parent_task_id: TASK-025
priority: low
type: task
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The repository starts with amd64 only, and the signing subkey expires after 2 years. Both are left for later in the plan.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arm64 packages are built and published, or a decision record says they are not wanted
- [ ] #2 The subkey's expiry has been extended once, following written steps
<!-- AC:END -->
