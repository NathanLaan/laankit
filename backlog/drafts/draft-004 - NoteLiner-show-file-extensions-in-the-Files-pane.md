---
id: DRAFT-004
title: 'NoteLiner: show file extensions in the Files pane'
status: Draft
assignee: []
created_date: '2026-12-11T22:53:43Z'
labels:
  - noteliner
dependencies: []
documentation:
  - docs/plans/plan-noteliner-show-file-extensions.md
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Files pane shows names without extensions, so `.mmd` and `.mermaid` look the same. The plan adds a setting, off by default. The plan is for review, with questions to answer: promote this draft when it is accepted.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
