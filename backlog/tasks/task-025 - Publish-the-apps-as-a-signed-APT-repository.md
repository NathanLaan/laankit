---
id: TASK-025
title: Publish the apps as a signed APT repository
status: To Do
assignee: []
created_date: '2026-12-11T22:53:36Z'
labels:
  - packaging
  - ci
dependencies: []
documentation:
  - docs/plans/plan-apt-repository.md
priority: medium
type: feature
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Installing and updating the apps on Debian means downloading a `.deb` by hand for each release. The plan publishes them at `https://apt.laan.dev`, so `apt install` and `apt upgrade` work. The decisions are made, and the phases are the sub-tasks.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every phase's sub-task is Done
- [ ] #2 `apt install noteliner` works on a clean Debian 13
<!-- AC:END -->
