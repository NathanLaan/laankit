# Remaining Work — Native Apps

Status: **Open (2026-10-18).** What's left after the port to pure Rust (egui) and the editor, slides and rich-text work. The planned engineering work is done: the native ThreadLiner, PageLiner and NoteLiner are the default builds (version 2.2.5).

## Suggested order

1. Commit and push (section 1).
2. Fix whatever the first Windows and macOS CI builds turn up.
3. Single-instance, then MCP on Windows (section 2).
4. The hand checks (section 4), alongside daily use.
5. Code signing and Flatpak (section 3) before a public release.
6. The decisions in section 5, once the native builds have proven themselves.

## 1. Commit and release

- [ ] Commit the work since the last commit: the spike removal, the editor/slides/rich-text plan and its five phases (about 120 changed files).
- [ ] Push. CI's `native` job makes the first Windows and macOS builds; nothing has been compiled on either platform yet, so expect fixes.
- [ ] Tag `native-v2.2.5`, or run the `release-native` workflow by hand, to get draft packages for Linux, Windows and macOS.

## 2. Features not built yet

| Item | Apps | Notes | Priority |
|---|---|---|---|
| Single-instance: a second launch focuses the running app | All three | The most noticeable gap. A local socket or named pipe per app id, passing on file or project arguments. | High |
| MCP server on Windows | NoteLiner | The server uses a Unix socket and reports "not available" on Windows. Needs a named-pipe transport behind the same runtime file and `--mcp-bridge` protocol. | High |
| List editing with several cursors | NoteLiner (`laankit-editor`) | List continuation, Tab and the list buttons act on the primary cursor only. | Medium |
| Enter inside a list at 50k lines (8.8 ms p95) | NoteLiner (`laankit-editor`) | List continuation still scans the whole note; scope it to the list. | Low |
| Remove the TextEdit fallback engine | NoteLiner (`laankit-editor`) | One release after the IME and screen-reader checks (section 4) pass. Removes `LAANKIT_EDITOR_ENGINE=textedit`. | Medium |
| Shift+arrow selection in rich text | All three (`laankit-richtext`) | Needs a keyboard caret in `RichView`. | Medium |
| More code-fence languages (TypeScript, TOML, Svelte, PowerShell) | NoteLiner | Not in syntect's bundled set; a larger set (e.g. `two-face`) was deferred by decision. | Low |
| Help in its own window | ThreadLiner | Currently a dialog. | Low |
| Sync status after a failed Sync Now | PageLiner | Only the error is shown today. | Low |
| EPUB paging keys while a dialog is open | PageLiner | Arrow keys may still turn pages when the dialog has no text field (untested). | Low |

## 3. Packaging

- [ ] **Code signing:** Windows Authenticode, and Apple codesign plus notarization. Needs certificates and GitHub secrets; see `docs/packaging.md`.
- [ ] **Flatpak:** build the manifests in `packaging/flatpak/`; they have never been run through `flatpak-builder`.
- [ ] **Older Linux distros:** the `.deb` and `.rpm` need glibc 2.39 or newer (built on Ubuntu 24.04). Build on an older image if older distros matter.

## 4. Hand checks

These need real hardware, desktops or accounts, so they can't be automated here.

- [ ] **Input methods** in the new editor core: IBus/Fcitx (Wayland and X11), Windows TSF and macOS. Check inline composition, candidate window position, commit and cancel, and Enter/Backspace while composing.
- [ ] **Screen readers** in the editor: Orca, NVDA and VoiceOver. Check that the visible lines are read, caret and selection are announced, and reading works after scrolling.
- [ ] **A week of daily use** of the native apps on real data. The original plan made this the gate before cutover; cutover happened first.
- [ ] **Sync against the real git remote** in all three apps.
- [ ] **MCP:** a client through `noteliner --mcp-bridge`, including a write confirmation.
- [ ] **Presenting:** a real two-monitor run with the speaker view on X11, Windows and macOS (Swap displays does nothing on Wayland).
- [ ] **Windows, macOS and KDE integration:**
  - [ ] clipboard image paste
  - [ ] file dialogs, and drag-and-drop from the file manager
  - [ ] notifications
  - [ ] the custom title bar
  - [ ] non-US keyboard shortcuts
  - [ ] trackpad scrolling and zoom
  - [ ] Alt+drag rectangular selection where Alt+drag moves windows
- [ ] **Content:**
  - [ ] PDFs with unusual outlines or encryption
  - [ ] heavily styled or fixed-layout EPUBs
  - [ ] math sharpness on HiDPI, and how long the first formula takes after launch
- [ ] **Spell check** with real Hunspell dictionaries on Windows and macOS.

## 5. Decisions

- **When to delete the old builds.** After the cutover, the Tauri builds (`apps/*/src-tauri`, `crates/laankit-tauri`) are only a rollback path (see `docs/packaging.md`). The Svelte renderers and Electron builds go with them: the npm workspaces, `packages/desktop-ui`, and the Playwright tests. Suggested order: Tauri first, then Svelte/Electron.
- **Tidy-up on the development machine.** `~/.local/share/` has leftover `laankit-editor`, `laankit-gallery` and `laankit-shell` folders from test runs, and `/tmp` has spike caches (`laankit-spike-article`, `laankit-spike-epub`).

## 6. Found since the list was written

Added 2026-12-13. Each of these came up during later work and is not in the sections above.

| Item | Apps | Notes | Priority |
|---|---|---|---|
| Stop Presenting has no keyboard shortcut | NoteLiner | The command runs from the toolbar and the Command Palette. Escape works only while the presentation window has the keyboard. The key also needs a line on the keyboard shortcuts help page. | Low |
| Tests for a presentation that outlives its editor tab | NoteLiner | Three cases have no test: an edit to the presented note while its tab is in the background, deleting the presented note, and closing the project. | Medium |
| A replaced picture stays on the slide while presenting | NoteLiner | Slide pictures are cached by file name, so a picture replaced on disk under the same name is not shown until the presentation restarts. | Low |
| Decide whether the focus hand-over to the presentation window is needed | NoteLiner | `hand_over_focus` in `app.rs` asks the desktop for an activation token before the window opens, and delays it by up to 0.3 seconds. There is no evidence that it does anything. Try the window with and without it on GNOME Wayland, then remove it or record what it fixes. | Low |
| Show where a dragged note or attachment will land in the text | NoteLiner | Nothing shows the insertion point while you drag from the Files or Attachments pane, so the link can land a line or a word away. | Low |
| Speaker window on another display | NoteLiner | The remaining part of [plan-noteliner-present-display.md](plan-noteliner-present-display.md), after the displays trial has been run on two displays. | Low |
| Moving several selected diagram objects moves only the one at the back | NoteLiner, BlockLiner | Reported, not reproduced. Box select, Shift+click in every order, slow drags, and 150 random diagrams all moved the selection together, and BlockLiner has a passing test (`a_selection_over_a_shape_behind_it_moves_together`). One explanation that is not a bug: box select takes only shapes fully inside the box, and a press on the empty corner of a shape that is not a rectangle falls through to the shape behind. To go further: how the objects were selected, what kinds they are, where the press lands, whether the back object shows a selection outline, and a sample `.mmd` file. | Unknown |
| Resize several selected shapes at once | NoteLiner, BlockLiner | Implemented: every selected shape changes size by the same amount and none moves. Still to check by hand: the look of the dashed box and round handles in the light and dark themes. | Low |
