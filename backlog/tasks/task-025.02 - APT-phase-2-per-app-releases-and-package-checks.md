---
id: TASK-025.02
title: 'APT phase 2: per-app releases and package checks'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:36Z'
labels:
  - packaging
  - ci
  - shared
dependencies:
  - TASK-025.01
documentation:
  - docs/plans/plan-apt-repository.md
parent_task_id: TASK-025
priority: medium
type: feature
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The apps have their own versions, but one tag releases all of them and `scripts/set-version.sh` changes every app. The repository must never see two different packages with one version, and a broken `.deb` must not reach a release.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `scripts/set-version.sh <app> <version>` changes only that app
- [ ] #2 A tag `<app>-v<version>` builds and drafts a release of that app alone
- [ ] #3 The update check reads the newest release with the app's own tag prefix
- [ ] #4 A `test-deb` job installs each `.deb` in a `debian:13` container and checks it, and `lintian` runs on it
- [ ] #5 Publishing a release notifies the `apt` repository
- [ ] #6 `docs/packaging.md` describes per-app versions and tags
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
