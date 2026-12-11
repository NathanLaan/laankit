---
id: TASK-008
title: 'Check unusual content: PDFs, EPUBs, and math'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:31Z'
labels:
  - pageliner
  - noteliner
  - hand-check
dependencies: []
priority: low
type: task
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This needs a real desktop, real hardware, or an account, so it cannot be automated or done by Claude. The tests use well-formed samples. Real documents are less tidy.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 PageLiner: PDFs with unusual outlines, and encrypted PDFs, open or fail with a clear message
- [ ] #2 PageLiner: heavily styled and fixed-layout EPUBs are readable
- [ ] #3 NoteLiner: math is sharp on a HiDPI display, and the first formula after launch does not stall the window
- [ ] #4 MediaLiner: RAW files, very large photos, and photos with broken EXIF data show or fail with a clear message
<!-- AC:END -->
