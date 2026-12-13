---
id: TASK-025.03
title: 'APT phase 3: the apt repository''s build and publish'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:36Z'
labels:
  - packaging
  - ci
dependencies:
  - TASK-025.02
documentation:
  - docs/plans/plan-apt-repository.md
parent_task_id: TASK-025
priority: medium
type: feature
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The `NathanLaan/apt` repository holds only a placeholder after phase 1. This phase gives it the script that builds the signed repository from the published releases, and the workflow that deploys it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `build-repo.sh` and `publish.yml` exist as the plan describes
- [ ] #2 A published LaanKit release appears at `https://apt.laan.dev` with a valid signature
- [ ] #3 The newest 3 versions of each package are kept
<!-- AC:END -->
