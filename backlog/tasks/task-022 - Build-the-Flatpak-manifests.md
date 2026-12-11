---
id: TASK-022
title: Build the Flatpak manifests
status: To Do
assignee: []
created_date: '2026-12-11T22:53:35Z'
labels:
  - packaging
dependencies: []
documentation:
  - docs/packaging.md
priority: medium
type: task
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The manifests in `packaging/flatpak/` have never been run through `flatpak-builder`, so nobody knows if they work. There are four (ThreadLiner, PageLiner, NoteLiner, and BlockLiner), and none for PrintLiner or MediaLiner.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each of the four manifests builds with `flatpak-builder`, and the app starts from the result
- [ ] #2 File access, the keychain, and notifications work inside the sandbox, or the manifest asks for what they need
- [ ] #3 PrintLiner and MediaLiner have manifests, or the task records why not
- [ ] #4 `docs/packaging.md` describes the build
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
