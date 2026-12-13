---
id: TASK-017
title: More code-fence languages
status: To Do
assignee: []
created_date: '2026-12-11T22:53:34Z'
labels:
  - noteliner
  - shared
dependencies: []
priority: low
type: enhancement
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Code fences are highlighted with syntect's bundled set, which has no TypeScript, TOML, Svelte, or PowerShell. A larger set, such as `two-face`, was put off because of its size.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 TypeScript, TOML, Svelte, and PowerShell fences are highlighted in the editor and the preview
- [ ] #2 The growth of the binary and of the start-up time is measured and recorded in the task
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
