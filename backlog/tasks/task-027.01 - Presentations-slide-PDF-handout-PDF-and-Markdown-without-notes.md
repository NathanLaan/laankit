---
id: TASK-027.01
title: 'Presentations: slide PDF, handout PDF, and Markdown without notes'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:40Z'
labels:
  - noteliner
dependencies: []
documentation:
  - apps/noteliner/docs/plans/plan-presentations.md
parent_task_id: TASK-027
priority: medium
type: feature
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A presentation can be saved as PowerPoint, but not as a PDF of its slides, which is what you hand out or send to someone without NoteLiner. Phase 3 of the plan also has a handout PDF and a Markdown export with the speaker notes removed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Save to PDF on a presentation gives one page per slide that matches the screen
- [ ] #2 A handout PDF puts several slides on a page, with or without notes
- [ ] #3 A Markdown export leaves out the speaker notes
- [ ] #4 The help pages describe each
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
