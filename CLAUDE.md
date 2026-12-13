<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->
<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**At the beginning of each conversation in this project, run `backlog instructions overview` before answering or taking action. Re-read it only if you have not read it yet in the current conversation.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Before task lifecycle actions, read the matching detailed guide:
- `backlog instructions task-creation` before creating or splitting tasks
- `backlog instructions task-execution` before planning, changing status or assignee, adding a plan or implementation notes, or implementing task work
- `backlog instructions task-finalization` before checking acceptance criteria, writing final summaries, or moving tasks to terminal statuses

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->

## LaanKit rules

These rules are LaanKit's own. Where they differ from the Backlog.md guides, these rules win.

- Never commit, and never offer to. The user tests and commits everything. Leave `auto_commit` off in `backlog/config.yml`.
- Move a finished task to To Test, never to Done. Only the user moves a task to Done, after trying the work and committing it. This overrides the Backlog.md guides, which say to move verified work to the last status.
- When a task moves to To Test, write its final summary: what changed, what the tests cover, and what could not be checked without a real window, real hardware, or an account.
- Use `--plain` on every `backlog` command that reads.
- A bug report that cannot be reproduced becomes a draft with what was tried, not a task.
- Work that comes up during a session and is not done in it (a known gap, an untested case) becomes a task before the session ends.
- A new plan in `docs/plans/` gets a parent task or a draft that points to it with `--doc`.
- Label each task with the apps it touches (`noteliner`, `blockliner`, `medialiner`, `pageliner`, `printliner`, `threadliner`), or `shared`, `packaging`, `ci`, or `docs`. Label work that needs a real desktop, real hardware, or an account `hand-check`. Set the kind of work with `--type`.
- After adding or changing a feature, ask whether the app's version should be incremented. `scripts/set-version.sh` changes every app, so change one app's version by hand.
