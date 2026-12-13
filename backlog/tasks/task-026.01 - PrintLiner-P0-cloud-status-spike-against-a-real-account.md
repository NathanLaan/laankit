---
id: TASK-026.01
title: 'PrintLiner P0: cloud status spike against a real account'
status: To Do
assignee: []
created_date: '2026-12-11T22:53:38Z'
labels:
  - printliner
  - hand-check
dependencies: []
documentation:
  - docs/plans/plan-printliner.md
parent_task_id: TASK-026
priority: high
type: task
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This needs a real desktop, real hardware, or an account, so it cannot be automated or done by Claude. The dashboard was built from Bambu Lab's documented behaviour and recorded samples from other people. It has not been run against your account and the lab printers, so decision D1 (the cloud, not the LAN) is unconfirmed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Emailed-code sign-in, the token's lifetime, the region and broker, one MQTT connection for several printers, and the report fields per model are each written up in the plan
- [ ] #2 Anonymised fixtures are recorded for the tests
- [ ] #3 D1 is confirmed or changed
<!-- AC:END -->
