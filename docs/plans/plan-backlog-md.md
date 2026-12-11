# LaanKit: Tracking Work with Backlog.md Plan

Status: implemented (2026-12-11), with Backlog.md 1.57.4. Adopts [Backlog.md](https://github.com/MrLesk/Backlog.md) to track LaanKit's open work as Markdown task files in the repository, in place of the checklists in `docs/plans/plan-remaining-work.md` and the status lines at the top of each plan. Nothing in the apps changes.

## Summary

- Backlog.md is a command-line tool (`backlog`) that keeps each task as a Markdown file with YAML front matter in a `backlog/` folder. It has a terminal board, a local web board, search, and instructions for AI agents. It is MIT licensed. The plan was written against version 1.57.4.
- LaanKit's open work is spread over nine plan files, a remaining-work checklist, and things said in passing during a session. A task that is not in a plan (a bug you report, a gap noticed during other work) has no home.
- The plan gives every piece of open work one task, labelled by app, and keeps the long plans as they are, with tasks pointing to them.
- The tool never commits. You test and commit task files with the code, as you do today.
- A fourth status, To Test, sits between In Progress and Done. Claude moves a task to To Test when the work is written and the tests pass. You move it to Done when you have tried it and committed it.
- The work was four phases: a trial in a scratch folder, setup in the repository, moving the open work across, and tidying the old files.

## Before

| Where | Holds | Problem |
|---|---|---|
| `docs/plans/plan-remaining-work.md` | Features not built, packaging, hand checks, and two decisions, as tables and checkboxes. | One file for all apps. Written at version 2.2.5, and some of it is out of date. |
| `docs/plans/plan-*.md` (seven feature plans) | A design each, with a status line: four for review, one ready for phase 1, and two partly implemented. | The status of a phase is a sentence at the top of a long file. You cannot list what is open across plans. |
| `apps/noteliner/docs/plans/plan-presentations.md` | Presentations. Phases 1 and 2 done, phase 3 partly, phases 4 and on not started. | The same. |
| Sessions with Claude | Open bugs and known gaps, for example the multi-select move report in BlockLiner, and the untested cases of the presentation window. | Written nowhere. They are lost when the session ends. |
| `README.md` | Says `docs/` holds the "packaging guide and open plans", and links to one plan. | |

There was no `CLAUDE.md` or `AGENTS.md` in the repository, and no GitHub issues are used.

## What Backlog.md gives you

| Feature | Command | Use in LaanKit |
|---|---|---|
| A task as a file | `backlog task create`, `edit`, `view`, `list` | One file for each piece of work, with a description, acceptance criteria, a plan, notes, and a final summary. |
| Labels, priority, and dependencies | `-l`, `--priority`, `--dep` | The app or crate, the kind of work, and the order of a plan's phases. |
| What can be started | `backlog task list --ready` | Tasks in To Do whose dependencies are done. |
| Sub-tasks | `backlog task create -p <id>` | The phases of a plan under one parent task. |
| Drafts | `backlog draft create`, `promote` | An idea or an unconfirmed bug report that is not yet work. |
| Decisions | `backlog decision create` | A choice and its reasons, with a status (proposed, accepted, rejected, superseded). |
| Milestones | `backlog milestone add` | A release that several tasks must reach, for example the first public release. |
| Terminal board | `backlog board` | The columns at a glance. |
| Web board | `backlog browser` | The same in a browser at `127.0.0.1:6420`, with drag and drop. It listens on your machine only. |
| Search | `backlog search` | Tasks, documents, and decisions by text. |
| Agent instructions | `backlog instructions overview` | Tells Claude how to find, plan, and close a task. |
| Checks | `backlog doctor` | Reports duplicate IDs, which can happen when two branches each create a task. |

## Proposal

### Install

| Item | Value |
|---|---|
| Method | `npm i -g backlog.md`. Node 20.19 and npm are installed. Bun, Homebrew, and Nix are not. |
| Where it lands | npm's prefix is `/usr/local`, so the install needs `sudo`, or a prefix in your home folder (`npm config set prefix ~/.local`). |
| The name to avoid | `npx backlog` runs an unrelated package. The package is `backlog.md` and the command is `backlog`. |
| Version | Whatever npm gives on the day. Record it in the README's Prerequisites as an optional tool. It is not needed to build or run the apps. |

The package ships a compiled binary for each platform, and it runs with Node 20.19 installed. For a trial without `sudo`, `npm install backlog.md` in any folder puts the command at `node_modules/.bin/backlog`.

### Setup

Run once, at the repository root:

```sh
backlog init "LaanKit" --backlog-dir backlog --config-location folder --agent-instructions claude --include-remote false --zero-padded-ids 3
```

This creates `backlog/` and `CLAUDE.md`, changes no other file, and commits nothing. Then check `backlog/config.yml`. The keys in the file are in snake case (`remote_operations`), and `backlog config set` takes them in camel case (`remoteOperations`). `statuses`, `labels`, and `definition_of_done` cannot be set with `backlog config set`, so edit the file for those.

| Key | Value | Default | Why |
|---|---|---|---|
| `statuses` | `[To Do, In Progress, To Test, Done]` | `[To Do, In Progress, Done]` | See "How a task moves". |
| `autoCommit` | `false` | `false` | You commit everything. Stated here so a later run of `backlog config` does not turn it on by accident. |
| `remoteOperations` | `false` | `true` | The tool otherwise runs `git fetch` to read tasks on remote branches. All work is on `laan/dev`, so there is nothing to find. Turn it on if you start working from a second machine with tasks on unmerged branches. |
| `checkActiveBranches` | `true` | `true` | Reads tasks on local branches used in the last 30 days. It costs little with two branches. |
| `zeroPaddedIds` | `3` | off | `TASK-007` sorts correctly in a file listing. A sub-task is `TASK-002.01`. You can still type `TASK-7`, or `7`. |
| `defaultEditor` | unset | unset | Your `EDITOR` is used. |
| `autoOpenBrowser` | `true` | `true` | |
| `definition_of_done` | See below | unset | Added to every new task. |

Definition of done, for every task:

1. `cargo fmt --all` leaves no changes.
2. `cargo clippy` on the crates touched, with `--all-targets`, prints no warnings.
3. `cargo test` on the crates touched passes.
4. Help pages and READMEs describe the change.
5. The version bump has been asked about.

### Labels

A task carries one or more app labels, and a type. Labels suit LaanKit better than the tool's `projects` setting, because a task takes one project and much of the work touches an app and a shared crate together.

| Group | Labels |
|---|---|
| App | `noteliner`, `blockliner`, `medialiner`, `pageliner`, `printliner`, `threadliner` |
| Shared | `shared` (the `laankit-*` crates), `packaging`, `ci`, `docs` |
| Other | `hand-check` |

The kind of work is the task's type, which the tool has built in: `bug`, `feature`, `enhancement`, `task`, `chore`, `docs`, or `spike`. Set it with `--type`, and list by it with `backlog task list --type bug`.

`hand-check` marks work that needs real hardware, a desktop, or an account, and that Claude cannot do. `backlog task list --labels hand-check` is then the list of things only you can close.

### How a task moves

| Status | Meaning | Who moves it here |
|---|---|---|
| Draft | An idea, or a bug that has not been reproduced. | Either |
| To Do | Agreed work. | You, or Claude when you ask for something new. |
| In Progress | Being written. | Claude, at the start of the work. |
| To Test | Written, and the checks in the definition of done pass. Not yet tried on a real desktop, and not committed. | Claude |
| Done | Tried and committed. | You |

Claude writes the final summary when it moves a task to To Test: what changed, what the tests cover, and what could not be checked without a real window. That is the note you read before trying it.

A task file changes in the same working tree as the code, so one commit holds the code and the task's new status.

### Plans, documents, and decisions

| Kind | Where it lives | Change |
|---|---|---|
| A feature plan | `docs/plans/plan-*.md`, as today | None. The plan stays the design. A parent task points to it with `--doc docs/plans/plan-<name>.md`, and each phase is a sub-task. The tool's own documents (`backlog/docs/`) are not used for plans, because it renames a document to `doc-N - Title.md` and adds front matter, which would break the README's links. |
| The status line at the top of a plan | The tasks | The line is cut down to "for review", "accepted", or "implemented". Which phases are open is read from the board. |
| A decision | `backlog/decisions/` | New decisions are written with `backlog decision create`. Open questions in a plan stay in the plan until answered. |
| `plan-remaining-work.md` | Tasks | Every row and checkbox becomes a task, and the file is deleted in phase 4. |

### Claude

`backlog init` writes a short note into `CLAUDE.md`, between `<!-- BACKLOG.MD GUIDELINES START -->` and `<!-- BACKLOG.MD GUIDELINES END -->`. It tells an agent to run `backlog instructions overview` at the start of each conversation, to read the matching guide before creating, working on, or finishing a task, and to change task files only through the `backlog` command. The repository has no `CLAUDE.md`, so the file is new. Below the note, outside the markers, add LaanKit's own rules, which the tool's instructions do not know:

- Never commit. Leave `autoCommit` off.
- Move a finished task to To Test, never to Done. The tool's own instructions tell an agent to move verified work to the last status, so this rule has to say that it overrides them.
- Use `--plain` on every `backlog` command that reads.
- A bug report that cannot be reproduced becomes a draft with what was tried, not a task.
- Work that comes up during a session and is not done in it (a known gap, an untested case) becomes a task before the session ends.

The instruction-file route is chosen over the MCP server. It needs nothing configured outside the repository, it works in any terminal, and it is the route the project recommends. The MCP server (`claude mcp add backlog --scope user -- backlog mcp start`) can be added later without changing anything in the repository.

### CI

`build.yml` ran on every push, on three platforms, so a commit that changed only task files would start a full build. Its triggers now leave out `backlog/`, `docs/`, and Markdown files:

```yaml
on:
  push:
    paths:
      - '**'
      - '!backlog/**'
      - '!docs/**'
      - '!**/*.md'
      - 'crates/**/tests/**'
      - 'crates/**/examples/**'
```

`pull_request` has the same list. The last two lines put back the Markdown files that tests read (`crates/noteliner-export/tests/fixtures/Rich Note.md` and `crates/noteliner-slides/examples/sample-deck.md`), because a later pattern overrides an earlier one. A push that changes code and documents together still builds.

## Phases

### Phase 1: a trial in a scratch folder

Done. The tool was installed in a scratch folder, and run in an empty git repository with the config in this plan. Tasks, a sub-task, a draft, a decision, and a milestone were created, and a task was moved through each status. Nothing was installed on the machine, and the LaanKit repository was not touched.

| Question | Answer |
|---|---|
| Does the binary run with Node 20.19 installed? | Yes. |
| Which files does `init` create or change? | `backlog/config.yml`, empty folders under `backlog/` (`tasks`, `drafts`, `docs`, `decisions`, `milestones`, and `archive`), and `CLAUDE.md`. It does not change `.gitignore`, and it does not commit. Git does not track empty folders, so each appears when its first file does. |
| What text goes into `CLAUDE.md`, and is it inside markers? | About 20 lines, inside markers. See "Claude" above. |
| Does `backlog agents --update-instructions` leave the rest of the file alone? | Not checked. The command asks its questions in a terminal, and could not be run here. The markers suggest it does. Try it once in phase 2, and read the diff. |
| What is a task file's name? | `backlog/tasks/task-001 - Stop-Presenting-has-no-key.md`. The name has spaces in it, so quote it in a shell. Changing a task's title renames its file. |
| Where do drafts, decisions, and milestones go? | `backlog/drafts/draft-001 - Title.md`, `backlog/decisions/decision-001 - Title.md`, and `backlog/milestones/m-0 - title.md`. A promoted draft moves to `backlog/tasks/` and takes the next task ID. |
| What value does `zeroPaddedIds` take? | The number of digits: `3`. |
| Is the `type` field of use? | Yes. It replaces the kind labels. See "Labels". |
| Does any command change git, or fetch? | No. With `autoCommit` and `remoteOperations` off, and a remote configured, the tool ran only commands that read: `git rev-parse`, `for-each-ref`, `branch`, `worktree`, `ls-tree`, `log`, and `status`. |
| Does a task file survive an edit by hand? | Yes. A description and a priority changed in an editor were kept by the next `backlog task edit`. |
| Does the To Test status work? | Yes. It is a column on the board, in the lists, and in the exported board. |
| Does the web board listen on your machine only? | Yes, on `127.0.0.1`. |

Other things the trial showed:

- Nothing stops a task from moving to Done with acceptance criteria unchecked. The list shows the count, as `(ac: 0/1)`.
- A dependency on a task that is Done counts as met, so `backlog task list --ready` shows the task that was waiting.
- The definition of done in the config is copied into each new task as a checklist. A change to the config does not reach tasks that exist.
- `backlog doctor` reported no problems.

### Phase 2: setup in the repository

Done.

1. The tool is installed at `/usr/local/bin/backlog`.
2. `backlog init` was run at the root. The statuses, the labels, and the definition of done are in `backlog/config.yml`.
3. LaanKit's rules are in `CLAUDE.md`, below the tool's note.
4. `backlog agents --update-instructions` was run in a terminal, and the rules were still there afterwards (TASK-033).
5. `README.md` lists `backlog/` in its table of folders, and Backlog.md under Prerequisites as optional.
6. The CI triggers are changed. See "CI".
7. `TASK-001` is the first task. It was moved to To Test and back, and `git status` showed only `backlog/`, `CLAUDE.md`, and the files changed by hand.

### Phase 3: move the open work across

Done. The backlog holds 48 tasks and 5 drafts. Each source was read again and checked against the code first, because some of it had been done since it was written.

| Source | Became |
|---|---|
| `plan-remaining-work.md` section 1, commit and release | Nothing. It was done. |
| Section 2, features not built | TASK-011 to TASK-020. All ten rows were still open. |
| Section 3, packaging | TASK-021 (code signing), TASK-022 (Flatpak), and TASK-023 (older distributions). |
| Section 4, hand checks | TASK-002 to TASK-009, each with acceptance criteria for BlockLiner, PrintLiner, and MediaLiner where the check applies to them. |
| Section 5, decisions | TASK-024 for the one leftover folder on your machine. The old builds are already deleted, so that decision needed no record. |
| `plan-apt-repository.md` | TASK-025, with a sub-task for each of the six phases, each depending on the one before. |
| `plan-printliner.md` | TASK-026, with sub-tasks for P0 and P5 to P9. |
| `plan-presentations.md` | TASK-027, with three sub-tasks: the remaining exports of phase 3, the remaining exports of phase 4, and phase 5. |
| `plan-noteliner-present-display.md` | TASK-010 (the trial on two displays) and TASK-028 (the speaker window's placement, which depends on it). |
| The four plans for review | DRAFT-001 to DRAFT-004, each pointing to its plan. |
| The presentation window | TASK-001 (Stop Presenting has no key), TASK-029 (three missing tests), TASK-030 (a replaced picture stays cached), and TASK-031 (whether the focus hand-over is needed). |
| The attachment drag | TASK-032: nothing shows where a dragged note or attachment will land. |
| The BlockLiner multi-select move report | DRAFT-005, with what was tried and what is needed to reproduce it. |
| This plan | TASK-033: the check of `backlog agents --update-instructions`, now Done. |

16 tasks carry the `hand-check` label. A task that only you can do has no definition of done copied into it, because the cargo checks do not apply.

There are no milestones. The apps have their own version numbers and ship on their own, so a milestone for each version would be more upkeep than use. One milestone, the first public release, can be added later, with code signing (TASK-021) and Flatpak (TASK-022) in it.

### Phase 4: tidy the old files

Done.

1. `docs/plans/plan-remaining-work.md` is deleted.
2. The status line of each plan with open work is cut down to its state and the task that holds the rest: the APT repository, the display to present on, PrintLiner, and presentations. The plans for review were already one phrase.
3. The README describes `docs/` as "Packaging guide and plans", and `backlog/` as the open work.
4. The rule that a new plan gets a parent task or a draft is in `CLAUDE.md`, with the other rules.

## Risks

| Risk | Answer |
|---|---|
| The tool commits or fetches on its own. | `autoCommit` and `remoteOperations` are off. The trial ran with `GIT_TRACE` on, and the tool only read. |
| A new version of the tool changes the file format. | The files are plain Markdown, and the tool is installed by hand, so it changes only when you update it. Update between tasks, and read the diff of `backlog/` afterwards. |
| The same ID is created on two branches. | Work is on one branch. `backlog doctor` reports duplicates if it happens. |
| The backlog goes stale, as the remaining-work file did. | The rules in `CLAUDE.md` make Claude update the task as part of the work, and the To Test column shows what is waiting for you. |
| Task files add noise to commits. | A task is one small file. A status change is a one-line diff. |
| The web board exposes the backlog. | It listens on `127.0.0.1` only. `backlog browser export` writes a public copy, and the plan does not use it. |
| Removing the tool later. | Delete the binary. The tasks stay readable as Markdown files. |

## Decisions

| Decision | Choice |
|---|---|
| A To Test status, which only you move to Done | Yes. |
| Where the plans live | `docs/plans/`, as today. Tasks point to them. |
| Milestones | Later. |
| `remoteOperations` | Off. |
| CI for a change to `backlog/`, `docs/`, or Markdown files alone | Skipped. |
| The task prefix | The default, `TASK`. |
| Hand checks written before BlockLiner, PrintLiner, and MediaLiner | Widened to those apps when they are moved, as acceptance criteria on the same tasks. |
