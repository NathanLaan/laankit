---
id: TASK-012
title: MCP server on Windows
status: To Do
assignee: []
created_date: '2026-12-11T22:53:32Z'
labels:
  - noteliner
dependencies: []
priority: high
type: feature
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
NoteLiner's MCP server listens on a Unix socket, so on Windows it reports that it is not available. Windows users cannot connect an MCP client at all.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On Windows the server starts, and `noteliner --mcp-bridge` connects to it
- [ ] #2 The runtime file and the bridge protocol are the same on every system
- [ ] #3 Linux and macOS behave as before
- [ ] #4 The MCP help page and README no longer say Windows is unsupported
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo fmt --all leaves no changes
- [ ] #2 cargo clippy on the crates touched, with --all-targets, prints no warnings
- [ ] #3 cargo test on the crates touched passes
- [ ] #4 Help pages and READMEs describe the change
- [ ] #5 The version bump has been asked about
<!-- DOD:END -->
