# LaanKit

LaanKit is a set of desktop apps that share one UI and backend foundation. Every app is built in pure `Rust`, using [egui](https://github.com/emilk/egui)/[eframe](https://github.com/emilk/egui/tree/master/crates/eframe), and stores its data as plain files you control: any folder of Markdown notes for NoteLiner, a git repository for the feed and library apps, any folder for BlockLiner, the app's own folders for PrintLiner, and your photo folders, where they are, for MediaLiner.

## Apps

| App | Binary | What it is |
|-----|--------|------------|
| NoteLiner   | `noteliner`   | Outliner-style Markdown notes: a folder of notes and sub-folders with editor, preview, tags, wikilinks, backlinks, slides, PDF export, and an optional MCP server for AI clients. |
| ThreadLiner | `threadliner` | RSS reader (RSS 2.0, Atom, JSON Feed) with git-synced JSON. |
| PageLiner   | `pageliner`   | EPUB/PDF e-reader and document library with bookmarks, highlights, and reading-position persistence. |
| BlockLiner  | `blockliner`  | Visio-style diagram editor for software components and architecture, saved as Mermaid flowcharts, with PNG/SVG export. |
| PrintLiner  | `printliner`  | Dashboard for the Bambu Lab 3D printers on your Bambu account: live status, temperatures, AMS trays, HMS alerts, task history, and trends, through the Bambu Lab cloud. |
| MediaLiner  | `medialiner`  | Photo browser for the folders you choose: a folder tree, a thumbnail grid, a preview, file and EXIF details, merging one folder into another, and importing from a memory card, drive, or camera, with undo. |

Each lives in `apps/<app>/native/` and is a Cargo package named `<app>-native`. See the per-app README (`apps/<app>/README.md`) and its detailed `apps/<app>/native/README.md`.

## Layout

| Path | What it is |
|------|------------|
| `apps/<app>/native/`         | The six apps (egui UIs over the crates below). |
| `crates/laankit-core/`       | Shared backend: git sync, JSON stores, XDG paths, debouncing. |
| `crates/laankit-egui/`       | Shared egui shell: themes, fonts, window chrome, command palette, settings, panes. |
| `crates/laankit-editor/`     | The Markdown editor widget (own text engine, highlighting, spell check). |
| `crates/laankit-richtext/`   | HTML/XHTML rendering (ThreadLiner articles, PageLiner EPUB). |
| `crates/<app>-core/`         | Each app's UI-independent backend. |
| `crates/noteliner-export/`   | In-process PDF export (Typst). |
| `crates/noteliner-pptx/`     | PowerPoint export: a presentation as an editable `.pptx`. |
| `crates/noteliner-slides/`   | Presentations. |
| `crates/pageliner-epub/`     | EPUB parsing/state. |
| `crates/blockliner-core/`    | The diagram model, Mermaid read/write, layout. |
| `crates/printliner-core/`    | The Bambu Lab cloud client, the MQTT status session, and printer status. |
| `crates/medialiner-core/`    | The folder list, scanning, thumbnails, EXIF details, merging folders, and importing from devices. |
| `packaging/`                 | Linux desktop/metainfo files and Flatpak manifests. |
| `scripts/`, `xtask/`         | Packaging helpers and the icon pipeline. |
| `docs/`                      | Packaging guide and plans. |
| `backlog/`                   | The open work, as [Backlog.md](https://github.com/MrLesk/Backlog.md) task files. `CLAUDE.md` has the rules for changing them. |

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for how these fit together, and [`SECURITY.md`](SECURITY.md) for the security model and how to report a vulnerability.

## Prerequisites

- Rust 1.92+ (install with [`rustup`](https://rustup.rs)).
- `git` on the `PATH` at runtime, for ThreadLiner and PageLiner, which shell out to it for sync and history. NoteLiner, BlockLiner, PrintLiner, and MediaLiner don't use git.
- Linux build libraries:

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libfontconfig1-dev libssl-dev \
    libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
  ```

  macOS and Windows need only the Rust toolchain. The runtime libraries the Linux packages depend on are listed in [`docs/packaging.md`](docs/packaging.md).

- Optional: [Backlog.md](https://github.com/MrLesk/Backlog.md) 1.57 or newer (`npm i -g backlog.md`), to list and change the tasks in `backlog/`. The apps build and run without it. `backlog board` shows the tasks in a terminal, and `backlog browser` in a web page on your machine.

## Development

```bash
cargo run -p noteliner-native       # or pageliner-native / threadliner-native / blockliner-native / printliner-native / medialiner-native
```

For an optimized run without the slow full-LTO release build (good for benchmarking or daily use from source):

```bash
cargo run -p noteliner-native --profile fast-release
```

Diagnostics shared by every app (open a project, take a screenshot, or force a theme or scale) are documented in each app's `native/README.md`.

## Build Release Package

```bash
# Build an optimized NoteLiner binary at target/release/noteliner.
# For another app, swap in its package: threadliner-native, pageliner-native,
# blockliner-native, printliner-native or medialiner-native (each binary is named after its app, e.g. target/release/pageliner).
cargo build --release -p noteliner-native
```

The `release` profile uses full LTO (smaller, slower to build). To try it without installing, run the binary directly from `target/release/`.

## Build Installation Packages

Packages are produced by `scripts/package-native.sh`, which builds the release binaries and wraps them per format. Install the packaging tools once:

```bash
cargo install --locked cargo-deb cargo-generate-rpm cargo-packager
```

Then:

```bash
# package every app:
scripts/package-native.sh
# package a single app:
scripts/package-native.sh noteliner
# package a single app in the specified format:
FORMATS="deb appimage" scripts/package-native.sh
```

Output goes to `target/packages/<app>/`. Host defaults are `deb rpm appimage` on Linux, `nsis` on Windows (run from Git Bash), and `app dmg` on macOS. The full format table, CI release workflow, versioning (`scripts/set-version.sh`), runtime dependencies, Flatpak, and code-signing status are in [`docs/packaging.md`](docs/packaging.md).

## Release Installation

Pre-built packages for Linux, Windows, and macOS are attached to each [GitHub release](https://github.com/NathanLaan/laankit/releases).

- Linux
  - `.deb`: `sudo apt install ./noteliner_<ver>-1_amd64.deb`
  - `.rpm`: `sudo dnf install ./noteliner-<ver>-1.x86_64.rpm`
  - AppImage: `chmod +x noteliner_<ver>_x86_64.AppImage && ./noteliner_<ver>_x86_64.AppImage`
- Windows: run the `_x64-setup.exe` installer (per-user, no admin). Current builds are unsigned, so SmartScreen warns on first run: More info → Run anyway.
- macOS: open the `.dmg` and drag the app to `/Applications`. Current builds are unsigned, so the first launch is blocked: right-click → Open → Open, or `xattr -d com.apple.quarantine /Applications/<App>.app`.

`git` must be installed on the target machine for sync and history to work in ThreadLiner and PageLiner. NoteLiner, BlockLiner, PrintLiner, and MediaLiner don't need it.

## Uninstall

Each app is removed separately. The package names are `noteliner`, `threadliner`, `pageliner`, `blockliner`, `printliner`, and `medialiner`; the examples use NoteLiner.

- Linux
  - `.deb`: `sudo apt remove noteliner` (`sudo apt purge noteliner` also removes the package's own system files).
  - `.rpm`: `sudo dnf remove noteliner`.
  - AppImage: delete the `.AppImage` file. Nothing else was installed system-wide.
  - Flatpak: `flatpak uninstall com.nathanlaan.noteliner` (add `--delete-data` to remove its sandboxed settings too).
- Windows: Settings → Apps → Installed apps, find the app (e.g. BlockLiner), then ⋯ → Uninstall. The installer was per-user, so no admin rights are needed.
- macOS: quit the app, then drag it from `/Applications` to the Trash.
- Built from source: the binaries in `target/release/` aren't installed anywhere; delete them, or run `cargo clean` to remove the whole build output.

Uninstalling leaves your projects, diagrams, and settings in place, so a reinstall picks up where you left off. To remove the settings as well, delete the app's folders:

| | Folders to delete |
|---|---|
| Linux | `~/.config/<App>` (settings) and `~/.local/share/<app>` (window state), e.g. `~/.config/BlockLiner` and `~/.local/share/blockliner` |
| Windows | `%APPDATA%\<App>` (settings and window state) |
| macOS | `~/Library/Application Support/<App>` (settings and window state) |

`<App>` is the product name (`NoteLiner`, `ThreadLiner`, `PageLiner`, `BlockLiner`, `PrintLiner`, `MediaLiner`) and `<app>` the lowercase binary name; on Windows and macOS, whose file systems ignore case by default, the two are one folder. MediaLiner also keeps a thumbnail cache, in `~/.cache/medialiner` on Linux and `%LOCALAPPDATA%\medialiner` on Windows. Your project folders themselves are never touched by an uninstall; delete them yourself if you no longer want them.

## Tests and Linting

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

UI tests run headless via [`egui_kittest`](https://github.com/emilk/egui): they drive widgets through AccessKit and never open a real window. See each app's `ui_tests*` modules.

### Displays trial

NoteLiner can present on a display you choose when two or more are connected. The headless tests only check which command NoteLiner sends, so whether a desktop moves the window has to be checked by hand. The displays trial is a small program for that. It opens a window, lists the displays the system reports, and puts the window full screen on the one you pick.

```bash
cargo run -p noteliner-slides --example displays
```

| Key | Does |
|---|---|
| `1` to `9` | Full screen on that display |
| `D` | Full screen on the next display |
| `F` | Out of full screen |
| `Escape` | Quit |

The window shows each display's number, size, and name, and marks the one the window is on. Every change is also printed to the terminal with the time: the list of displays, the window's display and position, and each command sent. The list is read again each second, so you can unplug a display while it runs.

Run it with two displays connected on each desktop you care about (GNOME and KDE on Wayland, X11, Windows, and macOS), and check these:

- The window goes to the display you asked for.
- It moves straight from one display to another without leaving full screen first.
- `F` returns it to the display and size it had.
- The names are ones you can recognize.
- The small line of text is sharp on a display with a different scale.
- Unplugging the display it is on moves it to the other one.

The questions it answers are U1 to U7 in [docs/plans/plan-noteliner-present-display.md](docs/plans/plan-noteliner-present-display.md). The trial has not been run on two displays yet.

## Icons

Each app's packaged icons are generated from `apps/<app>/assets/icon.png` by `cargo run -p xtask -- icons` (into the git-ignored `packaging/generated/`). The master source is `apps/<app>/assets/icon.svg`; regenerate `icon.png` from it with any SVG rasterizer, e.g. `rsvg-convert -w 512 -h 512 assets/icon.svg -o assets/icon.png`.

## License Info

[`MIT LICENSE`](LICENSE). Bundled third-party fonts and assets are listed in [`NOTICE`](NOTICE).
