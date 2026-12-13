---
id: TASK-021
title: Code signing for Windows and macOS
status: To Do
assignee: []
created_date: '2026-12-11T22:53:35Z'
labels:
  - packaging
  - ci
  - hand-check
dependencies: []
documentation:
  - docs/packaging.md
priority: medium
type: task
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Windows installer and the macOS app are unsigned, so Windows SmartScreen and macOS Gatekeeper warn about them or refuse to open them. This is needed before a public release. Buying the certificates and adding the secrets to GitHub are yours to do. See `docs/packaging.md`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Windows: the installer and the executables are signed with Authenticode in the release workflow
- [ ] #2 macOS: the app is signed and notarized in the release workflow
- [ ] #3 A release built without the secrets still builds, unsigned
- [ ] #4 `docs/packaging.md` lists the secrets and how to renew them
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
