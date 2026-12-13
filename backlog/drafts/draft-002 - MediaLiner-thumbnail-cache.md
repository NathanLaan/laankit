---
id: DRAFT-002
title: 'MediaLiner: thumbnail cache'
status: Draft
assignee: []
created_date: '2026-12-11T22:53:43Z'
labels:
  - medialiner
dependencies: []
documentation:
  - docs/plans/plan-medialiner-thumbnail-cache.md
type: feature
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
MediaLiner feels slow, and thumbnails can take minutes to load in a large folder. The plan puts most of the wait on debug builds, then covers what the cache does not do: it only holds photos you have scrolled past, it has no size limit, and a merge throws its thumbnails away. The plan is for review: promote this draft when it is accepted.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
