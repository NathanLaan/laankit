---
id: DRAFT-005
title: Moving several selected diagram objects moves only the one at the back
status: Draft
assignee: []
created_date: '2026-12-11T22:53:43Z'
labels:
  - blockliner
  - noteliner
dependencies: []
type: bug
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reported for NoteLiner and BlockLiner: with several objects selected, where one is behind all the others, dragging moves only that one. It could not be reproduced with box select, Shift+click in every order, slow drags, or 150 random diagrams, and BlockLiner has a passing test for it (`a_selection_over_a_shape_behind_it_moves_together`). The one explanation found that is not a bug: the object under the pointer is not in the selection, because box select takes only shapes that are fully inside the box, and the empty corners of a shape that is not a rectangle let the press fall through to the shape behind. To go further this needs: how the objects are selected, what kinds they are, where the press lands, whether the back object shows a selection outline, and a sample `.mmd` file.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
