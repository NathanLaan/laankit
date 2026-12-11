---
id: TASK-027.02
title: 'Presentations: HTML export, a picture per slide, and PowerPoint import'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:40Z'
labels:
  - noteliner
dependencies: []
documentation:
  - apps/noteliner/docs/plans/plan-presentations.md
parent_task_id: TASK-027
priority: low
type: feature
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Phase 4 of the plan. Save to PowerPoint is built. A self-contained HTML file, a picture of each slide, and importing a PowerPoint file as a presentation are not.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A presentation exports as one HTML file that presents in a browser
- [ ] #2 Each slide exports as a PNG
- [ ] #3 Importing a `.pptx` makes a presentation note, with slides and notes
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
