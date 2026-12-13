---
id: TASK-033
title: Check that updating the agent instructions keeps LaanKit's rules
status: Done
assignee: []
created_date: '2026-12-11T22:53:42Z'
updated_date: '2026-12-11T22:58:32Z'
labels:
  - docs
  - hand-check
dependencies: []
priority: low
type: task
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This needs a real desktop, real hardware, or an account, so it cannot be automated or done by Claude. `CLAUDE.md` holds the Backlog.md note between markers, and LaanKit's rules below them. `backlog agents --update-instructions` rewrites the note, and it asks its questions in a terminal, so Claude could not run it to see that the rules survive.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After `backlog agents --update-instructions`, `git diff CLAUDE.md` shows the LaanKit rules section unchanged
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The user ran `backlog agents --update-instructions` in a terminal and reported the check complete. `CLAUDE.md` afterwards still holds the Backlog.md note between its markers (instructions version 1.57.4) and the LaanKit rules section below them with all nine rules.
<!-- SECTION:FINAL_SUMMARY:END -->
