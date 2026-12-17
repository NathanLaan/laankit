//! NoteLiner's commands and keyboard shortcuts (`registerCommands` in
//! `App.svelte`), registered with laankit-egui's command registry so the same
//! list drives the shortcuts, the command palette and Settings → Keyboard
//! Shortcuts. Registration order matters, as in the Svelte build: the first
//! applicable match wins (so Ctrl+Shift++ adds a tag before it zooms).
//!
//! While a diagram is the active tab, BlockLiner's edit commands apply too
//! (`blockliner_egui::commands`): the tool keys, Undo, Delete and the rest.
//! They are registered first, and only fire while no text field has the
//! keyboard. Ctrl+=, Ctrl+- and Ctrl+0 stay NoteLiner's interface zoom; the
//! canvas zooms with Ctrl+Shift+=, Ctrl+Shift+- and Ctrl+Shift+0.

use blockliner_core::Order;
use blockliner_egui::commands::{EditAct, EditView, When};
use egui::{Key, Modifiers};
use laankit_egui::commands::{Binding, Command, Registry, ShortcutEntry};
use laankit_egui::fonts::EditorFont;
use laankit_egui::theme::{Colour, Look, Mode};

/// Everything a shortcut, button or palette entry can ask for.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    NewFile,
    /// A new folder, in the selected folder or beside the selected note.
    NewFolder,
    /// Deletes the selected note or diagram, or the selected folder.
    DeleteFile,
    DuplicateFile,
    ImportDocument,
    SaveAsTemplate,
    OpenFolder,
    PrevFile,
    NextFile,
    CloseTab,
    /// Brings back the tab closed last, with its undo history.
    ReopenClosedTab,
    /// Undo in the active tab, a note's or a diagram's.
    Undo,
    /// Redo in the active tab.
    Redo,
    NextTab,
    PreviousTab,
    /// New Item, with Diagram chosen.
    NewDiagram,
    /// An edit of the diagram in the active tab.
    Diagram(EditAct),
    /// The Export dialog for the diagram in the active tab (PNG or SVG).
    ExportDiagram,
    /// The diagram's `.mmd` file, copied to Downloads.
    ExportMermaid,
    /// Save to PowerPoint, for the selected presentation.
    ExportPptx,
    ToggleProperties,
    ToggleGrid,
    ToggleDimensions,
    NewPresentation,
    ConvertToPresentation,
    ConvertToNote,
    PresentationSettings,
    ToggleSlides,
    NewSlide,
    SplitSlide,
    MoveSlideUp,
    MoveSlideDown,
    ToggleSpeakerNotes,
    /// Presenting, in a full-screen window of its own (a native addition).
    Present,
    /// Closes the presentation's windows.
    StopPresenting,
    /// Presenting with the speaker view in another window (a native addition).
    PresentWithSpeakerView,
    /// Presenting from slide 1, wherever the caret is.
    PresentFromStart,
    /// Presenting on the display at this place in the system's list, which
    /// is then remembered.
    PresentOnDisplay(usize),
    /// Presenting on the display the window is on, and forgetting the
    /// remembered one.
    PresentOnWindowDisplay,
    /// The editor's Go to line bar (CodeMirror's `Mod-Alt-g`).
    GoToLine,
    AddTag,
    TogglePreview,
    ToggleSidebar,
    /// Scrolls the FILES pane to the open file and flashes its row.
    ShowInFiles,
    ToggleToolbar,
    ToggleOutline,
    ToggleTags,
    ToggleAttachments,
    ToggleSearch,
    ToggleBacklinks,
    ToggleLog,
    ToggleStatusBar,
    ToggleSpellCheck,
    /// Sets the editor's font.
    EditorFont(EditorFont),
    /// Sets the font of diagram labels.
    DiagramFont(EditorFont),
    ZoomIn,
    ZoomOut,
    ZoomReset,
    GoHome,
    SetMode(Mode),
    SetLook(Look),
    SetColour(Colour),
    Settings,
    About,
    Help,
    Palette,
    // Palette results.
    OpenNote(String),
    OpenRecent(String),
}

/// What the commands' `when` predicates read.
#[derive(Clone, Copy, Debug, Default)]
pub struct View {
    pub project_open: bool,
    pub has_selection: bool,
    /// A folder is selected in the tree.
    pub folder_selected: bool,
    pub is_deck: bool,
    /// A presentation is running, in its own window.
    pub presenting: bool,
    /// How many displays are connected (0 when unknown).
    pub displays: usize,
    pub tags_visible: bool,
    /// How many tabs are open.
    pub tabs: usize,
    /// How many closed tabs could be reopened.
    pub closed_tabs: usize,
    /// The active tab is a note with something to undo, or to redo.
    pub note_can_undo: bool,
    pub note_can_redo: bool,
    /// The active tab is a diagram, loaded on the canvas.
    pub is_diagram: bool,
    /// …and it has something to export.
    pub diagram_has_content: bool,
    /// What's selected in it, and its undo history.
    pub diagram: EditView,
    /// A text field has the keyboard: the diagram's keys wait.
    pub typing: bool,
    /// A dialog is open: shortcuts other than zoom wait (the Svelte palette
    /// "owns keys while open"; the native dialogs do the same).
    pub modal_open: bool,
}

fn ready(v: &View) -> bool {
    !v.modal_open
}

fn project_open(v: &View) -> bool {
    ready(v) && v.project_open
}

fn has_selection(v: &View) -> bool {
    project_open(v) && v.has_selection
}

/// A note, a diagram or a folder is selected: Delete has something to
/// delete.
fn deletable(v: &View) -> bool {
    project_open(v) && (v.has_selection || v.folder_selected)
}

fn has_tab(v: &View) -> bool {
    project_open(v) && v.tabs > 0
}

fn has_closed_tab(v: &View) -> bool {
    project_open(v) && v.closed_tabs > 0
}

/// A note is the active tab, has something to undo, and no text field has
/// the keyboard (the editor, and any other field, undoes its own typing).
fn note_undoable(v: &View) -> bool {
    is_note(v) && !v.typing && v.note_can_undo
}

fn note_redoable(v: &View) -> bool {
    is_note(v) && !v.typing && v.note_can_redo
}

fn many_tabs(v: &View) -> bool {
    project_open(v) && v.tabs > 1
}

fn is_deck(v: &View) -> bool {
    has_selection(v) && v.is_deck
}

fn not_deck(v: &View) -> bool {
    is_note(v) && !v.is_deck
}

/// A note (or presentation) is the active tab, not a diagram.
fn is_note(v: &View) -> bool {
    has_selection(v) && !v.is_diagram
}

/// A diagram is the active tab.
fn is_diagram(v: &View) -> bool {
    has_selection(v) && v.is_diagram
}

fn diagram_exportable(v: &View) -> bool {
    is_diagram(v) && v.diagram_has_content
}

/// A diagram is the active tab and has the keyboard: its edit commands
/// apply. Each of the rest adds what its [`When`] asks of the selection.
fn diagram_ready(v: &View) -> bool {
    is_diagram(v) && !v.typing
}

macro_rules! diagram_whens {
    ($($name:ident => $when:ident),* $(,)?) => {
        $(fn $name(v: &View) -> bool {
            diagram_ready(v) && When::$when.holds(&v.diagram)
        })*
    };
}

diagram_whens! {
    diagram_selected => Selected,
    diagram_has_straight => HasStraight,
    diagram_has_elbow => HasElbow,
    diagram_stylable => Stylable,
    diagram_fillable => Fillable,
    diagram_labellable => Labellable,
    diagram_changeable => Changeable,
    diagram_has_line => HasLine,
    diagram_has_plain_line => HasPlainLine,
    diagram_has_arrow => HasArrow,
    diagram_undoable => Undoable,
    diagram_redoable => Redoable,
}

/// The predicate for a move in the diagram's stacking order.
fn diagram_orderable(order: Order) -> fn(&View) -> bool {
    match order {
        Order::Front => |v| diagram_ready(v) && v.diagram.can_order(Order::Front),
        Order::Up => |v| diagram_ready(v) && v.diagram.can_order(Order::Up),
        Order::Down => |v| diagram_ready(v) && v.diagram.can_order(Order::Down),
        Order::Back => |v| diagram_ready(v) && v.diagram.can_order(Order::Back),
    }
}

/// The predicate for one of BlockLiner's edit commands.
fn diagram_when(when: When) -> fn(&View) -> bool {
    match when {
        When::Ready | When::Editing => diagram_ready,
        When::Selected => diagram_selected,
        When::HasStraight => diagram_has_straight,
        When::HasElbow => diagram_has_elbow,
        When::Stylable => diagram_stylable,
        When::Fillable => diagram_fillable,
        When::Labellable => diagram_labellable,
        When::Changeable => diagram_changeable,
        When::HasLine => diagram_has_line,
        When::HasPlainLine => diagram_has_plain_line,
        When::HasArrow => diagram_has_arrow,
        When::Orderable(order) => diagram_orderable(order),
        When::Undoable => diagram_undoable,
        When::Redoable => diagram_redoable,
    }
}

fn tag_plus(v: &View) -> bool {
    has_selection(v) && v.tags_visible
}

/// The registry, in `registerCommands`' order.
pub fn registry() -> Registry<Act, View> {
    let mut r = Registry::new();
    let cmd = Modifiers::COMMAND;
    let shift = cmd | Modifiers::SHIFT;
    let alt = cmd | Modifiers::ALT;
    let add =
        |id: &str, label: &str, section: &str, act: Act| Command::new(id, label, section, act);

    // Diagram: BlockLiner's edit commands, first so their keys win while a
    // diagram has the keyboard. They never apply otherwise.
    for c in blockliner_egui::commands::commands() {
        let mut c = c.into_command(Act::Diagram, diagram_when);
        c.id = format!("diagram.{}", c.id);
        c.section = "Diagram".into();
        r.register(c);
    }
    // The canvas zoom. Physical keys: Shift changes what these keys type.
    for (id, label, act, key, text) in [
        (
            "diagram.zoomIn",
            "Zoom Canvas In",
            EditAct::ZoomIn,
            Key::Equals,
            "Ctrl+Shift+=",
        ),
        (
            "diagram.zoomOut",
            "Zoom Canvas Out",
            EditAct::ZoomOut,
            Key::Minus,
            "Ctrl+Shift+-",
        ),
        (
            "diagram.zoomReset",
            "Reset Canvas Zoom",
            EditAct::ZoomReset,
            Key::Num0,
            "Ctrl+Shift+0",
        ),
    ] {
        r.register(
            add(id, label, "Diagram", Act::Diagram(act))
                .key(Binding::physical(shift, key))
                .shortcut(text)
                .when(is_diagram),
        );
    }
    r.register(
        add(
            "diagram.toggleProperties",
            "Toggle Properties",
            "Diagram",
            Act::ToggleProperties,
        )
        .key(Binding::logical(cmd, Key::I))
        .shortcut("Ctrl+I")
        .when(diagram_ready),
    );
    r.register(
        add(
            "diagram.toggleGrid",
            "Toggle Grid",
            "Diagram",
            Act::ToggleGrid,
        )
        .when(is_diagram),
    );
    r.register(
        add(
            "diagram.toggleDimensions",
            "Toggle Dimension Lines",
            "Diagram",
            Act::ToggleDimensions,
        )
        .when(is_diagram),
    );
    r.register(
        add(
            "diagram.export",
            "Export Diagram...",
            "Diagram",
            Act::ExportDiagram,
        )
        .when(diagram_exportable),
    );
    r.register(
        add(
            "diagram.exportMermaid",
            "Save Diagram to Mermaid",
            "Diagram",
            Act::ExportMermaid,
        )
        .when(is_diagram),
    );

    // File
    r.register(
        add("file.newDiagram", "New Diagram...", "File", Act::NewDiagram).when(project_open),
    );
    r.register(
        add("file.new", "New Item...", "File", Act::NewFile)
            .key(Binding::logical(cmd, Key::N))
            .shortcut("Ctrl+N")
            .when(project_open),
    );
    r.register(add("file.newFolder", "New Folder...", "File", Act::NewFolder).when(project_open));
    r.register(
        add("file.delete", "Delete File", "File", Act::DeleteFile)
            .key(Binding::logical(cmd, Key::D))
            .shortcut("Ctrl+D")
            .when(deletable),
    );
    r.register(
        add(
            "file.duplicate",
            "Duplicate File",
            "File",
            Act::DuplicateFile,
        )
        .key(Binding::physical(shift, Key::D))
        .shortcut("Ctrl+Shift+D")
        .when(has_selection),
    );
    r.register(
        add(
            "file.import",
            "Import Document",
            "File",
            Act::ImportDocument,
        )
        .key(Binding::physical(alt, Key::I))
        .shortcut("Ctrl+Alt+I")
        .when(project_open),
    );
    r.register(
        add(
            "file.saveAsTemplate",
            "Save as Template",
            "File",
            Act::SaveAsTemplate,
        )
        .when(has_selection),
    );
    r.register(
        add("file.openFolder", "Open Folder", "File", Act::OpenFolder)
            .key(Binding::logical(cmd, Key::O))
            .shortcut("Ctrl+O")
            .when(ready),
    );
    r.register(
        add("file.prev", "Previous File", "File", Act::PrevFile)
            .key(Binding::loose(cmd, Key::PageUp))
            .shortcut("Ctrl+PgUp")
            .when(project_open),
    );
    r.register(
        add("file.next", "Next File", "File", Act::NextFile)
            .key(Binding::loose(cmd, Key::PageDown))
            .shortcut("Ctrl+PgDn")
            .when(project_open),
    );
    r.register(
        add("file.closeTab", "Close Tab", "File", Act::CloseTab)
            .key(Binding::logical(cmd, Key::W))
            .shortcut("Ctrl+W")
            .when(has_tab),
    );
    r.register(
        add(
            "file.reopenClosedTab",
            "Reopen Closed Tab",
            "File",
            Act::ReopenClosedTab,
        )
        .key(Binding::logical(shift, Key::W))
        .shortcut("Ctrl+Shift+W")
        .when(has_closed_tab),
    );
    // Undo and Redo for a note, while its editor doesn't have the keyboard
    // (with it, the editor takes the same keys itself). A diagram's are
    // BlockLiner's, registered above.
    r.register(
        add("edit.undo", "Undo", "Edit", Act::Undo)
            .key(Binding::logical(cmd, Key::Z))
            .shortcut("Ctrl+Z")
            .when(note_undoable),
    );
    r.register(
        add("edit.redo", "Redo", "Edit", Act::Redo)
            .key(Binding::logical(shift, Key::Z))
            .key(Binding::logical(cmd, Key::Y))
            .shortcut("Ctrl+Shift+Z")
            .when(note_redoable),
    );
    r.register(
        add("view.nextTab", "Next Tab", "View", Act::NextTab)
            .key(Binding::logical(cmd, Key::Tab))
            .shortcut("Ctrl+Tab")
            .when(many_tabs),
    );
    r.register(
        add("view.previousTab", "Previous Tab", "View", Act::PreviousTab)
            .key(Binding::logical(shift, Key::Tab))
            .shortcut("Ctrl+Shift+Tab")
            .when(many_tabs),
    );

    // Presentations: gated on the open note being a deck.
    r.register(
        add(
            "deck.new",
            "New Presentation...",
            "Presentation",
            Act::NewPresentation,
        )
        .when(project_open),
    );
    r.register(
        add(
            "deck.convert",
            "Convert to Presentation",
            "Presentation",
            Act::ConvertToPresentation,
        )
        .when(not_deck),
    );
    r.register(
        add(
            "deck.convertBack",
            "Convert to Note",
            "Presentation",
            Act::ConvertToNote,
        )
        .when(is_deck),
    );
    r.register(
        add(
            "deck.settings",
            "Presentation Settings",
            "Presentation",
            Act::PresentationSettings,
        )
        .when(is_deck),
    );
    r.register(
        add(
            "deck.toggleSlides",
            "Toggle Slides Panel",
            "Presentation",
            Act::ToggleSlides,
        )
        .key(Binding::physical(shift, Key::G))
        .shortcut("Ctrl+Shift+G")
        .when(is_deck),
    );
    r.register(
        add("deck.newSlide", "New Slide", "Presentation", Act::NewSlide)
            .key(Binding::logical(cmd, Key::Enter))
            .shortcut("Ctrl+Enter")
            .when(is_deck),
    );
    r.register(
        add(
            "deck.splitSlide",
            "Split Slide at Cursor",
            "Presentation",
            Act::SplitSlide,
        )
        .key(Binding::logical(shift, Key::Enter))
        .shortcut("Ctrl+Shift+Enter")
        .when(is_deck),
    );
    r.register(
        add(
            "deck.moveSlideUp",
            "Move Slide Up",
            "Presentation",
            Act::MoveSlideUp,
        )
        .key(Binding::logical(Modifiers::ALT, Key::ArrowUp))
        .shortcut("Alt+Up")
        .when(is_deck),
    );
    r.register(
        add(
            "deck.moveSlideDown",
            "Move Slide Down",
            "Presentation",
            Act::MoveSlideDown,
        )
        .key(Binding::logical(Modifiers::ALT, Key::ArrowDown))
        .shortcut("Alt+Down")
        .when(is_deck),
    );
    r.register(
        add(
            "deck.toggleNotes",
            "Mark as Speaker Notes",
            "Presentation",
            Act::ToggleSpeakerNotes,
        )
        .key(Binding::physical(shift, Key::V))
        .shortcut("Ctrl+Shift+V")
        .when(is_deck),
    );
    r.register(
        add(
            "deck.exportPptx",
            "Save Presentation to PowerPoint",
            "Presentation",
            Act::ExportPptx,
        )
        .when(is_deck),
    );
    // Not in the Svelte build, which had no presenter: F5 as in most
    // presentation apps.
    r.register(
        add("deck.present", "Present", "Presentation", Act::Present)
            .key(Binding::logical(Modifiers::NONE, Key::F5))
            .shortcut("F5")
            .when(is_deck),
    );
    r.register(
        add(
            "deck.stopPresenting",
            "Stop Presenting",
            "Presentation",
            Act::StopPresenting,
        )
        .when(|v| project_open(v) && v.presenting),
    );
    // Shift+F5 here starts at slide 1, since F5 starts at the caret's slide.
    r.register(
        add(
            "deck.presentFromStart",
            "Present from the First Slide",
            "Presentation",
            Act::PresentFromStart,
        )
        .key(Binding::logical(Modifiers::SHIFT, Key::F5))
        .shortcut("Shift+F5")
        .when(is_deck),
    );
    // Offered only with two or more displays connected. The palette's
    // entries are fixed, so the first four displays get one each.
    r.register(
        add(
            "deck.presentOnWindowDisplay",
            "Present on This Window's Display",
            "Presentation",
            Act::PresentOnWindowDisplay,
        )
        .when(|v| is_deck(v) && v.displays >= 2),
    );
    type When = fn(&View) -> bool;
    const ON_DISPLAY: [(&str, &str, When); 4] = [
        ("deck.presentOnDisplay1", "Present on Display 1", |v| {
            is_deck(v) && v.displays >= 2
        }),
        ("deck.presentOnDisplay2", "Present on Display 2", |v| {
            is_deck(v) && v.displays >= 2
        }),
        ("deck.presentOnDisplay3", "Present on Display 3", |v| {
            is_deck(v) && v.displays >= 3
        }),
        ("deck.presentOnDisplay4", "Present on Display 4", |v| {
            is_deck(v) && v.displays >= 4
        }),
    ];
    for (n, (id, title, when)) in ON_DISPLAY.into_iter().enumerate() {
        r.register(add(id, title, "Presentation", Act::PresentOnDisplay(n)).when(when));
    }
    // Alt+F5 is PowerPoint's "Presenter View" key.
    r.register(
        add(
            "deck.presentWithSpeakerView",
            "Present with Speaker View",
            "Presentation",
            Act::PresentWithSpeakerView,
        )
        .key(Binding::logical(Modifiers::ALT, Key::F5))
        .shortcut("Alt+F5")
        .when(is_deck),
    );

    // Editor: CodeMirror's search keymap had Go to line on Mod-Alt-g.
    r.register(
        add("editor.goToLine", "Go to Line", "Editor", Act::GoToLine)
            .key(Binding::physical(alt, Key::G))
            .shortcut("Ctrl+Alt+G")
            .when(is_note),
    );

    for font in EditorFont::ALL {
        let id = format!("editor.font.{}", font.id());
        let title = format!("Editor Font: {}", font.name());
        r.register(add(&id, &title, "Editor", Act::EditorFont(font)).when(ready));
    }
    for font in EditorFont::DIAGRAM {
        let id = format!("diagram.font.{}", font.id());
        let title = format!("Diagram Font: {}", font.name());
        r.register(add(&id, &title, "Diagram", Act::DiagramFont(font)).when(ready));
    }

    // Tags: before View, so Ctrl+Shift++ adds a tag (with the TAGS pane
    // open) before zoom-in sees it.
    r.register(
        add("tag.addPlus", "Add Tag", "Tags", Act::AddTag)
            .key(Binding::loose(shift, Key::Plus))
            .shortcut("Ctrl+Shift++")
            .when(tag_plus),
    );

    // View
    let view = |id: &str, label: &str, act: Act, key: Binding, text: &str| {
        add(id, label, "View", act).key(key).shortcut(text)
    };
    r.register(
        view(
            "view.togglePreview",
            "Toggle Preview",
            Act::TogglePreview,
            Binding::logical(cmd, Key::P),
            "Ctrl+P",
        )
        .when(ready),
    );
    r.register(
        view(
            "view.toggleSidebar",
            "Toggle Files Panel",
            Act::ToggleSidebar,
            Binding::logical(cmd, Key::E),
            "Ctrl+E",
        )
        .when(project_open),
    );
    r.register(
        view(
            "view.showInFiles",
            "Show in Files Panel",
            Act::ShowInFiles,
            Binding::physical(alt, Key::F),
            "Ctrl+Alt+F",
        )
        .when(has_selection),
    );
    r.register(
        view(
            "view.toggleToolbar",
            "Toggle Toolbar",
            Act::ToggleToolbar,
            Binding::physical(shift, Key::E),
            "Ctrl+Shift+E",
        )
        .when(ready),
    );
    // In a diagram the Outline pane lists its objects: the same pane, under
    // the name it has there.
    r.register(
        add(
            "view.toggleObjects",
            "Toggle Objects",
            "View",
            Act::ToggleOutline,
        )
        .when(is_diagram),
    );
    r.register(
        view(
            "view.toggleOutline",
            "Toggle Outline",
            Act::ToggleOutline,
            Binding::physical(shift, Key::O),
            "Ctrl+Shift+O",
        )
        .when(project_open),
    );
    r.register(
        view(
            "view.toggleTags",
            "Toggle Tags",
            Act::ToggleTags,
            Binding::physical(shift, Key::T),
            "Ctrl+Shift+T",
        )
        .when(project_open),
    );
    r.register(
        view(
            "view.toggleAttachments",
            "Toggle Attachments",
            Act::ToggleAttachments,
            Binding::physical(shift, Key::A),
            "Ctrl+Shift+A",
        )
        .when(ready),
    );
    r.register(
        view(
            "view.toggleSearch",
            "Toggle Search",
            Act::ToggleSearch,
            Binding::logical(cmd, Key::F),
            "Ctrl+F",
        )
        .when(project_open),
    );
    r.register(
        view(
            "view.toggleBacklinks",
            "Toggle Backlinks",
            Act::ToggleBacklinks,
            Binding::physical(shift, Key::B),
            "Ctrl+Shift+B",
        )
        .when(project_open),
    );
    r.register(
        view(
            "view.toggleLog",
            "Toggle Log Panel",
            Act::ToggleLog,
            Binding::logical(cmd, Key::L),
            "Ctrl+L",
        )
        .when(ready),
    );
    r.register(
        view(
            "view.toggleStatusBar",
            "Toggle Status Bar",
            Act::ToggleStatusBar,
            Binding::logical(cmd, Key::J),
            "Ctrl+J",
        )
        .when(ready),
    );
    r.register(
        view(
            "view.toggleSpellCheck",
            "Toggle Spell Check",
            Act::ToggleSpellCheck,
            Binding::logical(Modifiers::NONE, Key::F7),
            "F7",
        )
        .when(ready),
    );
    // Zoom works with a dialog open, as in the Svelte build.
    r.register(
        add("view.zoomIn", "Zoom In", "View", Act::ZoomIn)
            .key(Binding::logical(cmd, Key::Equals))
            .key(Binding::loose(cmd, Key::Plus))
            .shortcut("Ctrl+="),
    );
    r.register(view(
        "view.zoomOut",
        "Zoom Out",
        Act::ZoomOut,
        Binding::logical(cmd, Key::Minus),
        "Ctrl+-",
    ));
    r.register(view(
        "view.zoomReset",
        "Zoom Reset",
        Act::ZoomReset,
        Binding::logical(cmd, Key::Num0),
        "Ctrl+0",
    ));

    // Tags
    r.register(
        add("tag.add", "Add Tag", "Tags", Act::AddTag)
            .key(Binding::logical(cmd, Key::T))
            .shortcut("Ctrl+T")
            .when(has_selection),
    );

    // Project
    r.register(
        add(
            "project.goHome",
            "Close Project (Home)",
            "Project",
            Act::GoHome,
        )
        .when(project_open),
    );

    // Mode, theme and colour: palette-only.
    for mode in Mode::ALL {
        r.register(add(
            match mode {
                Mode::Light => "theme.mode.light",
                Mode::Dark => "theme.mode.dark",
                Mode::System => "theme.mode.system",
            },
            match mode {
                Mode::Light => "Set Mode: Light",
                Mode::Dark => "Set Mode: Dark",
                Mode::System => "Set Mode: System",
            },
            "Theme",
            Act::SetMode(mode),
        ));
    }
    for look in Look::ALL {
        r.register(add(
            match look {
                Look::Classic => "theme.look.classic",
                Look::Modern => "theme.look.modern",
            },
            match look {
                Look::Classic => "Set Theme: Classic",
                Look::Modern => "Set Theme: Modern",
            },
            "Theme",
            Act::SetLook(look),
        ));
    }
    for colour in Colour::ALL {
        r.register(add(
            match colour {
                Colour::Blue => "theme.colour.blue",
                Colour::Purple => "theme.colour.purple",
                Colour::Midnight => "theme.colour.midnight",
                Colour::Mulberry => "theme.colour.mulberry",
                Colour::Rasberryson => "theme.colour.rasberryson",
                Colour::Neutral => "theme.colour.neutral",
            },
            match colour {
                Colour::Blue => "Set Colour: Blue",
                Colour::Purple => "Set Colour: Purple",
                Colour::Midnight => "Set Colour: Midnight",
                Colour::Mulberry => "Set Colour: Mulberry",
                Colour::Rasberryson => "Set Colour: Rasberryson",
                Colour::Neutral => "Set Colour: Neutral",
            },
            "Theme",
            Act::SetColour(colour),
        ));
    }

    // App
    r.register(
        add("app.settings", "Settings", "App", Act::Settings)
            .key(Binding::logical(cmd, Key::Comma))
            .shortcut("Ctrl+,")
            .when(ready),
    );
    r.register(
        add("app.about", "About", "App", Act::About)
            .key(Binding::physical(shift, Key::I))
            .shortcut("Ctrl+Shift+I")
            .when(ready),
    );
    r.register(
        add("app.help", "Help", "App", Act::Help)
            .key(Binding::logical(Modifiers::NONE, Key::F1))
            .shortcut("F1")
            .when(ready),
    );
    r.register(
        add("app.commandPalette", "Command Palette", "App", Act::Palette)
            .key(Binding::logical(cmd, Key::K))
            .key(Binding::physical(shift, Key::P))
            .shortcut("Ctrl+K")
            .when(ready),
    );
    r
}

/// Settings → Keyboard Shortcuts: the registry's shortcuts plus the ones
/// handled elsewhere (`extraShortcuts`), sorted by section then action.
pub fn shortcut_list() -> Vec<ShortcutEntry> {
    let mut list = registry().shortcut_list();
    for (keys, action, section) in [
        ("Ctrl+Shift+7", "Ordered List", "Editor"),
        ("Ctrl+Shift+8", "Unordered List", "Editor"),
        ("Ctrl+MouseWheelUp", "Zoom In", "View"),
        ("Ctrl+MouseWheelDown", "Zoom Out", "View"),
        ("Ctrl+Shift+MouseWheelUp", "Zoom Canvas In", "Diagram"),
        ("Ctrl+Shift+MouseWheelDown", "Zoom Canvas Out", "Diagram"),
        ("Alt+MouseWheelUp", "Zoom Canvas In", "Diagram"),
        ("Alt+MouseWheelDown", "Zoom Canvas Out", "Diagram"),
        ("Shift+MouseWheel", "Pan Canvas Sideways", "Diagram"),
        ("F2", "Rename Selected File or Folder", "File"),
    ] {
        list.push(ShortcutEntry {
            keys: keys.into(),
            action: action.into(),
            section: section.into(),
        });
    }
    list.sort_by(|a, b| {
        a.section
            .cmp(&b.section)
            .then_with(|| a.action.cmp(&b.action))
    });
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn applicable(view: View) -> Vec<String> {
        registry()
            .applicable_commands(&view)
            .iter()
            .map(|c| c.id.clone())
            .collect()
    }

    #[test]
    fn undo_redo_and_reopen_apply_only_when_there_is_something_to_do() {
        let note = View {
            project_open: true,
            has_selection: true,
            tabs: 1,
            ..Default::default()
        };
        let none = applicable(note);
        assert!(!none.contains(&"edit.undo".into()));
        assert!(!none.contains(&"edit.redo".into()));
        assert!(!none.contains(&"file.reopenClosedTab".into()));

        let edited = View {
            note_can_undo: true,
            closed_tabs: 1,
            ..note
        };
        let on = applicable(edited);
        assert!(on.contains(&"edit.undo".into()));
        assert!(!on.contains(&"edit.redo".into()));
        assert!(on.contains(&"file.reopenClosedTab".into()));

        // A text field has the keyboard: it undoes its own typing.
        let typing = applicable(View {
            typing: true,
            ..edited
        });
        assert!(!typing.contains(&"edit.undo".into()));

        // A diagram's Undo is BlockLiner's, not the note's.
        let diagram = applicable(View {
            is_diagram: true,
            ..edited
        });
        assert!(!diagram.contains(&"edit.undo".into()));
    }

    #[test]
    fn gating_follows_the_svelte_when_predicates() {
        let home = applicable(View::default());
        assert!(home.contains(&"file.openFolder".into()));
        assert!(!home.contains(&"file.new".into()));
        let open = applicable(View {
            project_open: true,
            ..Default::default()
        });
        assert!(open.contains(&"file.new".into()));
        assert!(!open.contains(&"file.delete".into()));
        let deck = applicable(View {
            project_open: true,
            has_selection: true,
            is_deck: true,
            ..Default::default()
        });
        assert!(!open.contains(&"file.closeTab".into()));
        let tabs = applicable(View {
            project_open: true,
            has_selection: true,
            tabs: 1,
            ..Default::default()
        });
        assert!(tabs.contains(&"file.closeTab".into()));
        assert!(!tabs.contains(&"view.nextTab".into()));
        // A diagram's commands apply only while one is the active tab…
        assert!(tabs.contains(&"deck.convert".into()));
        assert!(!tabs.contains(&"diagram.edit.undo".into()));
        assert!(!tabs.contains(&"diagram.tool.rectangle".into()));
        let diagram = View {
            project_open: true,
            has_selection: true,
            tabs: 1,
            is_diagram: true,
            diagram: EditView {
                can_undo: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let on = applicable(diagram);
        assert!(on.contains(&"diagram.tool.rectangle".into()));
        assert!(on.contains(&"diagram.edit.undo".into()));
        assert!(!on.contains(&"diagram.edit.redo".into()));
        assert!(!on.contains(&"diagram.edit.delete".into()));
        assert!(on.contains(&"diagram.zoomIn".into()));
        assert!(!on.contains(&"deck.convert".into()));
        assert!(!on.contains(&"editor.goToLine".into()));
        // …and its keys wait while a text field has the keyboard.
        let typing = applicable(View {
            typing: true,
            ..diagram
        });
        assert!(!typing.contains(&"diagram.tool.rectangle".into()));
        assert!(!typing.contains(&"diagram.edit.undo".into()));
        assert!(typing.contains(&"diagram.zoomIn".into()));
        assert!(deck.contains(&"deck.convertBack".into()));
        assert!(!deck.contains(&"deck.convert".into()));
        let modal = applicable(View {
            project_open: true,
            modal_open: true,
            ..Default::default()
        });
        assert!(modal.contains(&"view.zoomIn".into()));
        assert!(!modal.contains(&"file.new".into()));
    }

    #[test]
    fn lists_every_svelte_shortcut() {
        let keys: Vec<String> = shortcut_list().into_iter().map(|s| s.keys).collect();
        for k in [
            "Ctrl+N",
            "Ctrl+D",
            "Ctrl+Shift+D",
            "Ctrl+Alt+I",
            "Ctrl+O",
            "Ctrl+PgUp",
            "Ctrl+PgDn",
            "Ctrl+W",
            "Ctrl+Tab",
            "Ctrl+Shift+Tab",
            "Ctrl+Shift+G",
            "Ctrl+Enter",
            "Ctrl+Shift+Enter",
            "Alt+Up",
            "Alt+Down",
            "Ctrl+Shift+V",
            "Ctrl+Shift++",
            "Ctrl+P",
            "Ctrl+E",
            "Ctrl+Alt+F",
            "Ctrl+Shift+E",
            "Ctrl+Shift+O",
            "Ctrl+Shift+T",
            "Ctrl+Shift+A",
            "Ctrl+F",
            "Ctrl+Shift+B",
            "Ctrl+L",
            "Ctrl+J",
            "F7",
            "Ctrl+=",
            "Ctrl+-",
            "Ctrl+0",
            "Ctrl+T",
            "Ctrl+,",
            "Ctrl+Shift+I",
            "F1",
            "F2",
            "Ctrl+K",
        ] {
            assert!(keys.iter().any(|x| x == k), "missing {k}");
        }
    }
}
