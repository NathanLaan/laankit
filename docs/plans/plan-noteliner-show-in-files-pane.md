# NoteLiner: Show in Files Pane Plan

Status: implemented, with Q1 to Q8 answered as recommended and `Ctrl+Alt+F` as the shortcut. Still to check by eye: the flash in a light and a dark theme, and the button beside the file name at each UI scale. Adds a small button to the editor toolbar, to the left of the file name, that takes you to the open file in the Files pane. The pane scrolls to the file's row, and the row flashes for a moment.

## Summary

- In a large project, the open note's row is often out of view in the Files pane, or inside a closed folder. Today you find it by scrolling and opening folders by hand.
- With this change, a button to the left of the file name in the editor toolbar finds the row for you.
- A click shows the Files pane if it is hidden, opens the folders the file is in, scrolls the row into view, and flashes it.
- The same action is in the Command Palette, so it also works from the keyboard.
- No file and no setting is changed. The folders that the action opens stay open.

## Today

| Part | Where | Does |
|---|---|---|
| The editor toolbar | `show` in `crates/laankit-editor/src/toolbar.rs` | Draws the file name at the left, and the list buttons and the Preview button at the right. Only NoteLiner uses it. |
| Its buttons | `button` in the same file | 28 by 28 points. A click does not take the keyboard from the text. |
| What the toolbar tells the app | `ToolbarAction`, turned into `EditorAction` in `apps/noteliner/native/src/editor.rs` | Toggle Preview only. |
| The diagram toolbar | `toolbar` in `apps/noteliner/native/src/views/diagram.rs` | Draws the file name at the left too, when the window is wide enough for it. |
| The Files pane's rows | `show` in `apps/noteliner/native/src/views/tree.rs` | Drawn in a scroll area. Nothing scrolls it for you. |
| Opening folders | `reveal_folder` in `apps/noteliner/native/src/app.rs` | Opens a folder and the folders above it. Used when a note is made or moved. |
| The highlight | `selected` and `selected_folder` in `TreeProps` | The open note's row has the highlight, unless a folder is selected, which takes it. |
| The tag filter | `hidden_tags` in `app.rs` | A note with a hidden tag has no row. |
| Showing the pane | `Act::ToggleSidebar`, `layout.show_sidebar` | Files (`Ctrl+E`) shows and hides the pane. |

## Proposal

### The button

| Item | Value |
|---|---|
| Place | The editor toolbar, at the far left, before the file name. |
| Size | 28 by 28 points, the same as the toolbar's other buttons. See Q1. |
| Icon | `LOCATION_DOT`, which is already in `crates/laankit-egui/src/icons.rs`. See Q2. |
| Hover text | Show in Files Panel, with the shortcut if there is one. |
| What a screen reader hears | Show in Files Panel. |
| With no file open | Not drawn. The toolbar shows "No file selected" as today. |
| The keyboard | A click leaves the caret and the selection in the text, as the list buttons do. |
| A narrow window | The button keeps its place. The file name is cut short first, as today. |
| A diagram | The same button, before the name in the diagram toolbar. It goes with the name when the window is too narrow for the name, which with the Files pane and the Properties panel open is a window under about 1,500 points wide. See Q3. |

### What a click does

The steps happen in this order.

| Step | Behaviour |
|---|---|
| 1 | If the Files pane is hidden, it is shown, as `Ctrl+E` does. |
| 2 | Every folder the file is in is opened. |
| 3 | If a folder is selected, the selection goes back to the open file, so its row has the highlight. See Q4. |
| 4 | The pane scrolls until the row is in view. If the row is already in view, the pane does not move. If it is not, the row is put in the middle of the pane. |
| 5 | The row flashes. See the next table. |

| Case | Behaviour |
|---|---|
| The file is hidden by the tag filter | Nothing is scrolled or changed. A message says "This file is hidden by the tag filter." See Q5. |
| The pane is very short | The row is scrolled to as well as the height allows. The pane's height is not changed. |
| The button is clicked again during the flash | The flash starts again. |
| A file is being renamed in the pane | The rename is left as it is, and the row is still scrolled to. |

### The flash

| Item | Value |
|---|---|
| What it looks like | The row is filled with the accent colour, which fades to the row's normal background. It does this four times. |
| How long | 1.8 seconds in all. |
| Colour | The theme's accent, at no more than 35% strength, so the name can be read through it in every theme. |
| What it covers | The whole row, as the selection highlight does. |
| When it ends early | When you open another file, or the project closes. |
| Cost | The window is redrawn only while the flash runs. |

### The command

| Item | Value |
|---|---|
| Name | Show in Files Panel |
| Where | The Command Palette and the shortcuts list, in the View group. |
| When it is on | A project is open and a file is open in the editor. |
| Shortcut | `Ctrl+Alt+F`. |

### What stays the same

| Part | Behaviour |
|---|---|
| The open file and its tab | Unchanged. The action never opens or closes a file. |
| The tag filter, the sort order | Unchanged. |
| The order and heights of the panes | Unchanged, apart from the Files pane being shown. |
| Folders that were open | Stay open. The action only opens folders. |
| Clicking a row | Unchanged. |

## Changes

| File | Change |
|---|---|
| `crates/laankit-editor/src/toolbar.rs` | The button before the file name, and a new `ToolbarAction` for it. |
| `apps/noteliner/native/src/editor.rs` | A new `EditorAction` that carries the click to the app. |
| `apps/noteliner/native/src/views/diagram.rs` | The same button in the diagram toolbar, and its action. |
| `apps/noteliner/native/src/commands.rs` | The `Act`, the command, and its shortcut. |
| `apps/noteliner/native/src/app.rs` | The action: show the pane, open the folders, clear the folder selection, and ask the tree to scroll and flash. The message for a filtered file. |
| `apps/noteliner/native/src/views/tree.rs` | `TreeState` holds the file to scroll to and the flash's start time. The row scrolls itself into view when it is drawn, and `paint_row` draws the flash. |
| `apps/noteliner/native/assets/help-pages.json`, `apps/noteliner/README.md`, `apps/noteliner/native/README.md` | The Editor and Files Panel pages, the shortcuts table, and the READMEs. |

The request to scroll is kept until the row is drawn, because the pane and the folders open one frame after the click. It is dropped if that frame has no row for the file.

## Questions

| # | Question | My recommendation |
|---|---|---|
| Q1 | The same size as the other toolbar buttons (28 points), or smaller? | The same size. A smaller one is harder to hit, and the toolbar's height does not change either way. If you want it lighter, the icon can be smaller inside the same button. |
| Q2 | Which icon? | `LOCATION_DOT`. `FOLDER_TREE` is the other one that is already there. A crosshairs icon is common for this in other editors, but it would have to be added, and I have not checked that the icon font holds it. |
| Q3 | The same button for a diagram? | Yes. A diagram is a file in the same pane, and the palette command works for it in any case. |
| Q4 | If a folder is selected, should the action move the selection back to the open file? | Yes. Without this the row flashes but another row keeps the highlight. The cost is that a new item then goes to the file's folder, not the folder you had selected. |
| Q5 | When the tag filter hides the file, show a message, or clear the filter? | A message. Clearing the filter throws away a choice you made, for a button that should only look. |
| Q6 | A shortcut, and which? | `Ctrl+Alt+F`, as you chose. It was free. |
| Q7 | Should the tab's right-click menu have the same item? | Not in this plan. It is a small addition afterwards if you miss it. |
| Q8 | Should the pane follow the open file by itself, each time you switch tabs? | No. The pane would jump while you work in it. It could be a setting later, and this plan's scroll would be reused for it. |

## Out of scope

- Following the open file without a click (Q8).
- Showing a folder, a search result, or a backlink in the Files pane.
- A setting to turn the flash off. Say so if you want one, and it becomes a checkbox in Settings.

## Phases

| Phase | Scope | Done when |
|---|---|---|
| P1 | The button in both toolbars, the command and shortcut, the action, the scroll, the flash, the message for a filtered file, the help pages, and the READMEs. | With a note open inside a closed folder far down a long project, one click shows its row in view, highlighted and flashing. The same works with the Files pane hidden, for a diagram, and from the Command Palette. |

NoteLiner gets a version increment when the phase is done.

## Testing

- A UI test in `ui_tests_panes.rs`: a project with enough notes to scroll, and the open note in a closed folder at the end. After a click on Show in Files Panel, the folder is open and the note's row is inside the pane's rectangle.
- A UI test: with the Files pane hidden, the click shows it, and the row is in view.
- A UI test: with a folder selected, the click leaves the open note's row selected.
- A UI test: with the note hidden by the tag filter, the click changes nothing in the pane and the message is shown.
- A UI test: with no file open, the button is not there, and the command is off.
- A UI test in `ui_tests_diagram.rs`: the button in the diagram toolbar does the same for a diagram.
- A UI test: the caret and the selection in the text are the same after the click.
- A unit test in `tree.rs`: the flash's strength at its start, at each peak, and after 1.8 seconds, when it is zero.
- A UI test: after the flash's time has passed, the tree asks for no more redraws.
- The shortcut list test in `commands.rs` includes `Ctrl+Alt+F`.
- By eye: the flash in a light and a dark theme, and that the button sits well beside the file name at each UI scale. The tests cannot judge how the flash looks.

## Risks

| Risk | What limits it |
|---|---|
| The flash is too strong, or too faint, in some themes. | It uses the theme's accent at a fixed strength, and is checked by eye in a light and a dark theme. The strength and the time are two constants. |
| The scroll is asked for before the row exists, and is lost. | The request is kept until the row is drawn, and dropped only when a whole frame has no such row. A test covers the hidden pane and the closed folder. |
| The button pushes the file name to the right, which changes a look you are used to. | The name moves by 32 points. Q1 covers a lighter button. |
| The toolbar is in a shared crate, `laankit-editor`. | Only NoteLiner draws this toolbar today. The button is drawn only when the app asks for it, so another app that uses the toolbar later is not changed. |
