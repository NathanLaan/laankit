# LaanKit: Tracking Work with Backlog.md Plan

Status: for review (2026-12-07). Adopts [Backlog.md](https://github.com/MrLesk/Backlog.md) to track LaanKit's open work as Markdown task files in the repository, in place of the checklists in `docs/plans/plan-remaining-work.md` and the status lines at the top of each plan. Nothing in the apps changes.

## Summary

- Backlog.md is a command-line tool (`backlog`) that keeps each task as a Markdown file with YAML front matter in a `backlog/` folder. It has a terminal board, a local web board, search, and instructions for AI agents. It is MIT licensed. The plan was written against version 1.57.4.
- LaanKit's open work is spread over nine plan files, a remaining-work checklist, and things said in passing during a session. A task that is not in a plan (a bug you report, a gap noticed during other work) has no home.
- The plan gives every piece of open work one task, labelled by app, and keeps the long plans as they are, with tasks pointing to them.
- The tool never commits. You test and commit task files with the code, as you do today.
- A fourth status, To Test, sits between In Progress and Done. Claude moves a task to To Test when the work is written and the tests pass. You move it to Done when you have tried it and committed it. See Q1.
- The work is four phases: a trial in a scratch folder, setup in the repository, moving the open work across, and tidying the old files. Phases 1 and 2 take under an hour. Phase 3 is the bulk of it.

## Today

| Where | Holds | Problem |
|---|---|---|
| `docs/plans/plan-remaining-work.md` | Features not built, packaging, hand checks, and two decisions, as tables and checkboxes. | One file for all apps. Written at version 2.2.5, and some of it is out of date. |
| `docs/plans/plan-*.md` (seven feature plans) | A design each, with a status line: three for review, one ready for phase 1, three partly implemented. | The status of a phase is a sentence at the top of a long file. You cannot list what is open across plans. |
| `apps/noteliner/docs/plans/plan-presentations.md` | Presentations. Phases 1 and 2 done, phase 3 partly, phases 4 and on not started. | The same. |
| Sessions with Claude | Open bugs and known gaps, for example the multi-select move report in BlockLiner, and the untested cases of the presentation window. | Written nowhere. They are lost when the session ends. |
| `README.md` | Says `docs/` holds the "packaging guide and open plans", and links to one plan. | |

There is no `CLAUDE.md` or `AGENTS.md` in the repository, and no GitHub issues are used.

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

The package ships a compiled binary for each platform, so the installed Node version should not matter. The project's documents do not state a minimum, and phase 1 checks it.

### Setup

Run once, at the repository root:

```sh
backlog init "LaanKit" --backlog-dir backlog --config-location folder --task-prefix LK --agent-instructions claude
```

Then edit `backlog/config.yml`:

| Key | Value | Default | Why |
|---|---|---|---|
| `statuses` | `[To Do, In Progress, To Test, Done]` | `[To Do, In Progress, Done]` | Q1. |
| `autoCommit` | `false` | `false` | You commit everything. Stated here so a later run of `backlog config` does not turn it on by accident. |
| `remoteOperations` | `false` | `true` | The tool otherwise runs `git fetch` to read tasks on remote branches. All work is on `laan/dev`, so there is nothing to find. Q4. |
| `checkActiveBranches` | `true` | `true` | Reads tasks on local branches used in the last 30 days. It costs little with two branches. |
| `zeroPaddedIds` | 3 digits | off | `LK-007` sorts correctly in a file listing. The exact form of the value is checked in phase 1. |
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

A task carries one or more app labels and one kind label. Labels suit LaanKit better than the tool's `projects` setting, because a task takes one project and much of the work touches an app and a shared crate together.

| Group | Labels |
|---|---|
| App | `noteliner`, `blockliner`, `medialiner`, `pageliner`, `printliner`, `threadliner` |
| Shared | `shared` (the `laankit-*` crates), `packaging`, `ci`, `docs` |
| Kind | `feature`, `bug`, `hand-check`, `chore` |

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
| A feature plan | `docs/plans/plan-*.md`, as today | None. The plan stays the design. A parent task points to it with `--doc docs/plans/plan-<name>.md`, and each phase is a sub-task. See Q2. |
| The status line at the top of a plan | The tasks | The line is cut down to "for review", "accepted", or "implemented". Which phases are open is read from the board. |
| A decision | `backlog/decisions/` | New decisions are written with `backlog decision create`. Open questions in a plan (Q1, Q2, and so on) stay in the plan until answered. |
| `plan-remaining-work.md` | Tasks | Every row and checkbox becomes a task, and the file is deleted in phase 4. |

### Claude

`backlog init` writes a short note into `CLAUDE.md` that tells an agent to run `backlog instructions overview`. The repository has no `CLAUDE.md`, so the file is new. Below the note, add LaanKit's own rules, which the tool's instructions do not know:

- Never commit. Leave `autoCommit` off.
- Move a finished task to To Test, never to Done.
- Use `--plain` on every `backlog` command that reads.
- A bug report that cannot be reproduced becomes a draft with what was tried, not a task.
- Work that comes up during a session and is not done in it (a known gap, an untested case) becomes a task before the session ends.

The instruction-file route is chosen over the MCP server. It needs nothing configured outside the repository, it works in any terminal, and it is the route the project recommends. The MCP server (`claude mcp add backlog --scope user -- backlog mcp start`) can be added later without changing anything in the repository.

### CI

`build.yml` runs on every push, on three platforms. A commit that changes only task files would start a full build. Add to the workflow's triggers:

```yaml
on:
  push:
    paths-ignore: ["backlog/**", "docs/**", "**/*.md"]
  pull_request:
    paths-ignore: ["backlog/**", "docs/**", "**/*.md"]
```

This also skips the build for a change to documents alone, which is new. See Q5.

## Phases

### Phase 1: a trial in a scratch folder

The project's documents leave some things unstated. Find them out before the tool touches the repository.

1. Install the tool, and note the version.
2. In an empty folder with `git init`, run the `backlog init` command above.
3. Record the answers to the questions in the table below.
4. Create two tasks, a sub-task, a draft, and a decision. Move a task through each status. Open `backlog board` and `backlog browser`.

| Question | Why it matters |
|---|---|
| Does the binary run with Node 20.19 installed? | Otherwise install Bun, or a newer Node. |
| Which files does `init` create or change, including `.gitignore` and `CLAUDE.md`? | Nothing should appear that you did not expect to commit. |
| What text goes into `CLAUDE.md`, and is it kept inside markers so that `backlog agents --update-instructions` leaves the rest of the file alone? | LaanKit's own rules go in the same file. |
| What is a task file's name, and where do drafts and milestones go? | The `.editorconfig` and README entries. |
| What value does `zeroPaddedIds` take? | The config. |
| Is the `type` field of use, and what are its values? | It may replace the kind labels. |
| Does any command run `git fetch`, `git add`, or `git commit` with `autoCommit` and `remoteOperations` off? | The tool must leave git alone. Check with `GIT_TRACE=1`. |
| Does a task file's front matter survive an edit by hand? | You will edit some files in an editor. |

The phase ends with a short list of changes to this plan, if any.

### Phase 2: setup in the repository

1. Run `backlog init` at the root, and set the config keys in the table above.
2. Add the labels and the definition of done.
3. Write `CLAUDE.md`: the tool's note, then LaanKit's rules.
4. Add `backlog/` to the table of folders in `README.md`, and Backlog.md to Prerequisites as optional.
5. Change the CI triggers, if Q5 is yes.
6. Create one real task, move it to To Test, and check `git status` shows only the files you expect.

### Phase 3: move the open work across

Each source is read again at the time, because some of it has been done since it was written.

| Source | Becomes | About |
|---|---|---|
| `plan-remaining-work.md` section 2, features not built | A task for each row that is still open, with the row's priority. | 10 |
| Section 3, packaging | A task each for code signing, Flatpak, and older distros, labelled `packaging`. | 3 |
| Section 4, hand checks | A task for each top-level check, labelled `hand-check`, with the nested items as acceptance criteria. | 8 |
| Section 5, decisions | A decision with status proposed for deleting the old builds. The tidy-up of your machine is a `chore` task. | 2 |
| `plan-apt-repository.md` | A parent task, and a sub-task for each phase, with dependencies in order. | 1 parent |
| `plan-printliner.md` | A parent task, with sub-tasks for P0 and for parts 2 and 3. | 1 parent |
| `plan-presentations.md` | A parent task, with sub-tasks for the rest of phase 3 and the later phases. | 1 parent |
| `plan-noteliner-present-display.md` | A `hand-check` task for the trial on two displays, and a task for the speaker window's placement. | 2 |
| The four plans for review | A draft each, pointing to the plan. Promoted to a task when you accept the plan. | 4 |
| The presentation window | Tasks for the known gaps: no test for an edit in a background tab, for deleting the presented note, or for closing the project. A replaced picture with the same file name stays cached. Stop Presenting has no key. | 5 |
| The BlockLiner multi-select move report | A draft, with what was tried and the details still needed to reproduce it. | 1 |

Milestones are left out at the start. The apps have their own version numbers and ship on their own, so a milestone for each version would be more upkeep than use. One milestone, the first public release, can be added once code signing and Flatpak are tasks. See Q3.

### Phase 4: tidy the old files

1. Delete `docs/plans/plan-remaining-work.md`.
2. Shorten the status line of each plan, as in the table under "Plans, documents, and decisions".
3. Change the README's description of `docs/` to "Packaging guide and plans", and describe `backlog/` as the open work.
4. Add a line to the doc-writing notes Claude keeps: a new plan gets a parent task or a draft when it is written.

## Risks

| Risk | Answer |
|---|---|
| The tool commits or fetches on its own. | `autoCommit` and `remoteOperations` are off, and phase 1 checks it with `GIT_TRACE`. |
| A new version of the tool changes the file format. | The files are plain Markdown, and the tool is installed by hand, so it changes only when you update it. Update between tasks, and read the diff of `backlog/` afterwards. |
| The same ID is created on two branches. | Work is on one branch. `backlog doctor` reports duplicates if it happens. |
| The backlog goes stale, as the remaining-work file did. | The rules in `CLAUDE.md` make Claude update the task as part of the work, and the To Test column shows what is waiting for you. |
| Task files add noise to commits. | A task is one small file. A status change is a one-line diff. |
| The web board exposes the backlog. | It listens on `127.0.0.1` only. `backlog browser export` writes a public copy, and the plan does not use it. |
| Removing the tool later. | Delete the binary. The tasks stay readable as Markdown files. |

## Questions

| # | Question | Recommendation |
|---|---|---|
| Q1 | Add the To Test status, moved to Done only by you? | Yes. It matches how you work, and without it Done would mean "Claude thinks so". |
| Q2 | Keep the plans in `docs/plans/`, or move them into `backlog/docs/` as the tool's own documents? | Keep them. The tool renames a document to `doc-N - Title.md` and adds front matter, which breaks the README's links for little gain. A task can point to any file. |
| Q3 | Milestones now, or later? | Later, and only the first public release. |
| Q4 | Turn `remoteOperations` off? | Yes. Turn it on if you start working from a second machine with tasks on unmerged branches. |
| Q5 | Skip CI for changes to `backlog/`, `docs/`, and Markdown files alone? | Yes for `backlog/`. The other two are a convenience, and you may prefer every push to build. |
| Q6 | The task prefix: `LK`, or the default `TASK`? | `LK`. It is short, and it reads as LaanKit in a commit message. It cannot be changed easily after the first task. |
| Q7 | Should the hand checks from `plan-remaining-work.md` that predate BlockLiner, PrintLiner, and MediaLiner be widened to those apps when they are moved? | Yes, as acceptance criteria on the same tasks. |
