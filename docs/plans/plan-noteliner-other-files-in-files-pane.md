# NoteLiner: Other Files in the Files Pane Plan

Status: phase 1 implemented, with Q1 to Q8 answered as recommended. Phase 2 (Q6: rename, move, delete, and drag) is not started. Still to check by eye: the icons and the muted colour in a light and a dark theme, and that Open and Open in File System start the right app. Lists the files in a project's folders that are not notes or diagrams, such as PDF, PNG, SVG, and JPEG files, in the Files pane. Each has a right-click menu with Open, Open in File System, and Copy Path.

## Summary

- The Files pane lists folders, notes, and diagrams. Any other file in a project folder is left out, so a folder that holds only a PDF looks empty.
- With this change, every other file in the project's folders has a row in the pane, under its folder, with its full name and an icon for its type.
- NoteLiner does not open these files itself. A row's menu opens the file in the system's default app, opens its folder in the file manager, or copies its path.
- The files are read from the folders each time the project is checked. Nothing about them is written to `noteliner.json`, and no file is changed.
- Renaming, moving, and deleting these files from NoteLiner is left for a second phase, which you can accept or drop. See Q6.

## Today

| Part | Where | Does |
|---|---|---|
| The walk | `walk` in `crates/noteliner-core/src/tree.rs` | Reads every folder under the project. Keeps the folders, and the files that `is_project_file` accepts: `.md`, `.mmd`, and `.mermaid`. Every other file is dropped. |
| What is skipped | `skipped` in `tree.rs` | A file or folder whose name starts with `.` or `_`, with everything in it. This hides `.git` and each `_attachments` folder. `noteliner.json` at the top is left out too. |
| The limit | `MAX_FILES` in `tree.rs` | The walk stops after 20,000 names. The count already includes the files that are dropped. |
| The index | `reconcile` in `tree.rs`, `noteliner.json` | Gives each note and diagram an id, a name, and its tags. |
| Checking for changes | `Project::rescan` in `crates/noteliner-core/src/project.rs` | Compares each folder's modification time with the last walk, and walks again when one differs. Reports a change only when the index or the list of folders is different. |
| What the app is sent | `Event::Tree` in `apps/noteliner/native/src/backend.rs` | The index and the list of folders. |
| A row | `Entry` in `apps/noteliner/native/src/model.rs`, `paint_row` in `apps/noteliner/native/src/views/tree.rs` | A note or a diagram, found by its id. |
| A note's menu | `context_menu` in `tree.rs`, `ContextAction` | Open in File System opens the folder the note is in. Copy Path copies the file's full path. |
| Deleting a folder | `folder_counts` in `project.rs` | Already counts the other files in the folder, and the dialog says how many there are. |

## Proposal

### Which files are listed

| File | Listed |
|---|---|
| Any file in a project folder that is not `.md`, `.mmd`, or `.mermaid` | Yes, whatever its extension, or with none. See Q1. |
| A file whose name starts with `.` or `_` | No, as today. |
| Anything inside a folder whose name starts with `.` or `_` | No. Attachments stay in the Attachments pane only. |
| `noteliner.json` at the top of the project | No. |
| A symbolic link to a file | Yes, as for a note. A link to a folder is not followed. |

### What a row shows

| Part | Behaviour |
|---|---|
| Name | The file's name on disk with its extension, such as `Budget 2026.pdf`. These files have no other name. |
| Icon | By extension. See the table below. |
| Colour | The muted text colour, so the notes and diagrams you can open in NoteLiner stand out. See Q3. |
| Tag count and paperclip | None. These files have no tags and no attachments. |
| A narrow pane | The name is cut short with an ellipsis, as for a note. |
| What a screen reader hears | The file's name with its extension. |

| Extension | Icon |
|---|---|
| `.png`, `.jpg`, `.jpeg`, `.gif`, `.webp`, `.svg`, `.bmp`, `.tif`, `.tiff` | Picture |
| `.pdf` | PDF |
| `.doc`, `.docx`, `.odt` | Word document |
| `.xls`, `.xlsx`, `.ods` | Spreadsheet |
| `.csv` | CSV |
| `.zip`, `.gz`, `.7z`, `.tar` | Archive |
| `.mp3`, `.wav`, `.flac`, `.ogg` | Audio |
| `.mp4`, `.mov`, `.mkv`, `.webm` | Video |
| `.json`, `.html`, `.xml`, `.yaml`, `.yml`, `.toml` | Code |
| Anything else | Plain file |

All of these icons are already in `crates/laankit-egui/src/icons.rs`.

### Where a row goes

| Case | Behaviour |
|---|---|
| Place in a folder | After the folders, in one list with the folder's notes and diagrams, in the order the sort gives. See Q2. |
| Sort by name | By the file's name, without regard to case. |
| Sort by Last Modified or Created | By the file's own times on disk. |
| A tag filter is on | Other files are hidden, because they have no tags. |
| A folder with only other files | Shows them, where today it looks empty. |

### What you can do with a row

| Action | Behaviour |
|---|---|
| Click | Selects the row. New items then go to its folder, as when a note is selected. No tab opens. |
| Double-click, or Enter | Opens the file in the system's default app. See Q4. |
| Right-click | Selects the row and opens the menu below. |
| Arrow keys in the pane, `Ctrl+PgUp`, `Ctrl+PgDn` | Step through notes and diagrams only, as today. |
| Drag | Nothing in phase 1. See Q6. |
| Delete (`Ctrl+D`) with the row selected | Deletes nothing. A message says "NoteLiner deletes notes, diagrams, and folders only." Without this, Delete would act on the open note behind the selection. |
| `F2` with the row selected | Nothing. |

| Menu item | Does |
|---|---|
| Open | Opens the file in the system's default app. |
| Open in File System | Opens the folder the file is in, in the system's file manager, as for a note. |
| Copy Path | Copies the file's full path, in the system's own form. |

If the file cannot be opened, a message says so, as for a folder today.

### The setting

| Item | Value |
|---|---|
| Label | Show other files |
| Where | Settings, the UI tab, in a group called Files. The same group is proposed in [plan-noteliner-show-file-extensions.md](plan-noteliner-show-file-extensions.md). |
| Description | Lists the files in the project's folders that are not notes or diagrams. |
| Key in `ui-preferences.json` | `filesShowOthers` |
| Default | On. See Q5. |
| When it takes effect | At once. No restart. |

### What stays the same

| Part | Behaviour |
|---|---|
| `noteliner.json` | Unchanged. Other files get no id, no name, and no tags. |
| Search, Backlinks, Tags, the Command Palette | Notes and diagrams only. |
| The MCP tools | `list_notes` and the rest list notes and diagrams only. |
| Tabs | An other file never opens in a tab. |
| The Attachments pane | Unchanged. Attached files are in `_attachments`, which stays hidden. |
| Moving, renaming, and deleting a folder | Already carries or removes everything in it on disk. The pane shows the result after the next check. |
| The Show file extensions plan | Other files always show their extension. That setting would still apply to notes and diagrams only. |

## Changes

| File | Change |
|---|---|
| `crates/noteliner-core/src/tree.rs` | The walk keeps the other files in a list of their own, each with its path, size, and times. `reconcile` does not see them. |
| `crates/noteliner-core/src/project.rs` | The project keeps the list from the last walk and gives it out. `rescan` also reports a change when only this list differs, or adding a PDF would not refresh the pane. |
| `apps/noteliner/native/src/backend.rs` | `Event::Tree` carries the list. |
| `apps/noteliner/native/src/model.rs` | A type for an other file, and the rows of a folder built from notes, diagrams, and other files in sort order. |
| `apps/noteliner/native/src/views/tree.rs` | The row, its icon, its menu, and the click and double-click. The item being selected is a note by id or an other file by path. |
| `apps/noteliner/native/src/app.rs` | The three menu actions, and the selected other file. |
| `apps/noteliner/native/src/config.rs`, `overlays/settings.rs` | The preference and its checkbox. |
| `assets/help-pages.json`, `apps/noteliner/README.md`, `apps/noteliner/native/README.md` | The Files Panel page and the READMEs. |

## Questions

| # | Question | My recommendation |
|---|---|---|
| Q1 | Every other file, or only a list of known types (PDF, pictures, office files)? | Every file. A fixed list always misses one, and the pane then disagrees with the folder. The setting turns them all off if a project has too many. |
| Q2 | In one list with the folder's notes, or in a group of their own after the notes? | One list, in sort order, as a file manager shows a folder. If you want notes kept together at the top, a group after them is a small change. |
| Q3 | Muted colour for other files? | Yes. It shows at a glance which rows open in NoteLiner. The selected row uses the normal selected colours. |
| Q4 | Should a double-click open the file in the default app? | Yes. Without it the row does nothing on its own. A double-click on a note starts a rename, so this is a difference, but an other file has no rename in phase 1. With phase 2, rename would be on `F2` and in the menu only. |
| Q5 | On or off by default? | On. You asked for the files to be listed, and a new user sees what is in the folder. |
| Q6 | Should NoteLiner also rename, move, and delete other files, and take a drag onto a folder or into a note? | As a second phase, after the first has been used. Each is a change to a file NoteLiner does not own, and the dragged link needs a decision of its own (a picture as `![name](path)`, anything else as `[name](path)`, with the path taken from the note's folder). |
| Q7 | Should Open in File System select the file in the file manager, not only open its folder? | No, for now. It would differ from the same item on a note, and selecting a file needs separate code for each desktop. It can be changed for notes and other files together later. |
| Q8 | Should a picture or PDF open inside NoteLiner, in a tab or the preview? | No. That is a viewer, and a separate plan. |

## Out of scope

- Viewing or editing other files inside NoteLiner.
- Listing the files in `_attachments`, or any file or folder that starts with `.` or `_`.
- Tags, links, search, and MCP access for other files.
- A file type filter in the pane's header.

## Phases

| Phase | Scope | Done when |
|---|---|---|
| P1 | The walk, the project's list, the event, the rows with their icons, the menu with Open, Open in File System, and Copy Path, the double-click, the setting, the help page, and the READMEs. | A PDF and a PNG in a project folder show in the pane under their folder. The three menu items work. A file added or removed by another program appears or goes at the next check. With the setting off, the pane is as it is today, and every existing test passes unchanged. |
| P2, if accepted (Q6) | Rename, Move, and Delete in the menu, a drag onto a folder, and a drag into a note that inserts a link. | Each action changes the one file on disk and nothing else, and Delete uses the trash as for a note. |

NoteLiner gets a version increment when each phase is done.

## Testing

- Unit tests in `tree.rs`: the walk lists a PDF and a file with no extension, leaves out `.hidden`, `_draft.png`, everything in `_attachments` and `.git`, and `noteliner.json` at the top, and still stops at the limit.
- A unit test in `project.rs`: opening a folder with other files writes nothing but the index, and the index has no entry for them.
- A unit test in `project.rs`: `rescan` reports a change when only a PNG is added, and when it is removed.
- Unit tests in `model.rs`: the rows of a folder in each sort order, and with a tag filter on.
- A UI test in `ui_tests_panes.rs`: a project with `report.pdf` in a folder shows the row by its label, a click selects it and opens no tab, and the arrow keys skip it.
- A UI test: Copy Path from the row's menu puts the full path on the clipboard.
- A UI test: with the setting off the row is gone, and with it on again the row is back.
- A UI test: a file written into the folder by another program appears after a check.
- By eye: the icons and the muted colour in a light and a dark theme, with the pane wide and narrow, and that Open and Open in File System start the right app. The tests cannot check what the system opens.

## Risks

| Risk | What limits it |
|---|---|
| A project that is also a code repository, or holds thousands of exports, fills the pane. | The setting turns the files off. The walk's limit of 20,000 names already counts them, so the limit is reached no sooner than today. |
| The walk reads the times of every file, where today it reads only notes and diagrams, so a check of a very large project takes longer. | A walk happens only when a folder's modification time changes. The times come from one call per file. If this shows up in use, the times can be read only when the sort needs them. |
| A file changed in place does not change its folder's modification time, so the Last Modified order can be stale until the next walk. | The same is true of notes changed by another program today. A walk at each window focus would fix both, and is not part of this plan. |
| Open starts whatever app the system has for the type, which for a script could run it. | Open is only ever started by you, on a file in your own folder, as a file manager does. NoteLiner never opens an other file on its own, and the MCP tools cannot reach them. |
| A double-click that opens here and renames on a note is confusing. | Q4. The row's hover text says what a double-click does. |
| The UI tests find notes by label, and a fixture with other files could match by mistake. | Other files always carry their extension in the label, and the existing fixtures hold only notes and diagrams. |
