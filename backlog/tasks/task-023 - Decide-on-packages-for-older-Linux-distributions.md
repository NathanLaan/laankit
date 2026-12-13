---
id: TASK-023
title: Decide on packages for older Linux distributions
status: To Do
assignee: []
created_date: '2026-12-11T22:53:35Z'
labels:
  - packaging
dependencies: []
documentation:
  - docs/plans/plan-apt-repository.md
priority: low
type: task
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The `.deb` and `.rpm` packages are built on Ubuntu 24.04, so they need glibc 2.39 or newer. The APT repository plan settles on Debian 13 and newer. Nothing has been decided for older releases or for the `.rpm`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A decision record says which distributions are supported
- [ ] #2 If older ones are, the packages are built on an older image and tested there
<!-- AC:END -->
