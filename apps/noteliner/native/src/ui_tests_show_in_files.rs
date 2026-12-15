//! egui_kittest flows for Show in Files Panel: the button before the file
//! name in the editor toolbar and the diagram toolbar, the command and its
//! shortcut. Each finds the open file's row in the FILES pane, in a project
//! with more folders than the pane has room for.

use std::path::{Path, PathBuf};

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

use crate::app::NoteLinerApp;
use crate::commands::Act;
use crate::config::Paths;
use crate::model::UNTAGGED_KEY;
use crate::ui_tests::{harness, wait_for};

type H = Harness<'static, NoteLinerApp>;

const BUTTON: &str = "Show in Files Panel";
/// How the diagram toolbar names its buttons: with the shortcut.
const DIAGRAM_BUTTON: &str = "Show in Files Panel (Ctrl+Alt+F)";
const LAST: &str = "Area 60";
const DEEP: &str = "Area 60/Deep";

/// Sixty folders with a note each, so the last is far below the pane's
/// bottom edge, and `Target` and the diagram `Map` two folders down in it.
fn deep_project(dir: &Path) {
    let write = |path: String, text: &str| {
        let p = dir.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    for i in 1..=60 {
        write(format!("Area {i:02}/note-{i:02}.md"), "text\n");
    }
    write(format!("{DEEP}/Target.md"), "one two three\n");
    write(format!("{DEEP}/Map.mmd"), "flowchart LR\n  a[\"Alpha\"]\n");
    write("Top.md".to_string(), "top\n");
}

fn open(tmp: &Path) -> (H, PathBuf) {
    let project = tmp.join("notes");
    std::fs::create_dir_all(&project).unwrap();
    deep_project(&project);
    let mut h = harness(Paths {
        user_data: tmp.join("NoteLiner"),
    });
    h.run_steps(2);
    h.state_mut().open(project.clone());
    wait_for(&mut h, "the project", |a| a.entries().len() == 63);
    (h, project)
}

fn id_of(h: &H, name: &str) -> String {
    h.state()
        .entries()
        .iter()
        .find(|e| e.name == name)
        .map(|e| e.id.clone())
        .unwrap_or_else(|| panic!("no file named {name}"))
}

fn act(h: &mut H, act: Act) {
    let ctx = h.ctx.clone();
    h.state_mut().apply_for_test(&ctx, act);
    h.run_steps(3);
}

/// Opens the file from the palette's action, which leaves its folders
/// closed.
fn open_file(h: &mut H, name: &str) -> String {
    let id = id_of(h, name);
    act(h, Act::OpenNote(id.clone()));
    let want = id.clone();
    wait_for(h, name, move |a| a.selected().as_deref() == Some(&want));
    id
}

fn row(h: &H, name: &str) -> Option<egui::Rect> {
    h.query_by_role_and_label(Role::TreeItem, name)
        .map(|n| n.rect())
}

/// The row is drawn inside the FILES pane: below the pane's header, and
/// above the "Empty part" that ends the list, or the pane's bottom edge.
fn assert_in_view(h: &H, name: &str) {
    let screen = h.ctx.content_rect();
    let rect = row(h, name).unwrap_or_else(|| panic!("no row for {name}"));
    assert!(
        rect.top() > screen.top() + 40.0 && rect.bottom() < screen.bottom() - 40.0,
        "the row is at {rect:?} in {screen:?}"
    );
}

/// The folder row above the file takes a click, so that part of the list is
/// inside the pane and not scrolled out of it.
fn assert_clickable(h: &mut H) {
    h.get_by_role_and_label(Role::TreeItem, "Folder Deep")
        .click();
    h.run_steps(2);
    assert_eq!(h.state().selected_folder().as_deref(), Some(DEEP));
}

fn folders_open(h: &H) -> bool {
    let open = h.state().open_folders();
    open.contains(&LAST.to_string()) && open.contains(&DEEP.to_string())
}

fn close(mut h: H) {
    h.state_mut().backend().close_project(Vec::new());
    wait_for(&mut h, "the close", |a| a.project_index().is_none());
}

#[test]
fn the_button_opens_the_folders_scrolls_to_the_row_and_flashes_it() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open(tmp.path());
    let id = open_file(&mut h, "Target");
    assert!(!folders_open(&h));
    assert!(row(&h, "Target").is_none(), "the folder starts closed");
    let caret = h.state().editor_cursor();

    h.get_by_role_and_label(Role::Button, BUTTON).click();
    h.step();
    assert_eq!(h.state().files_flashing().as_deref(), Some(id.as_str()));
    // The pane scrolls over a few frames, and the flash runs for under two
    // seconds, then asks for nothing more.
    h.run_steps(12);
    assert!(folders_open(&h));
    assert_in_view(&h, "Target");
    assert_eq!(h.state().files_flashing(), None);
    // The file, its tab and the caret are as they were.
    assert_eq!(h.state().selected().as_deref(), Some(id.as_str()));
    assert_eq!(h.state().tab_ids(), std::slice::from_ref(&id));
    assert_eq!(h.state().editor_cursor(), caret);

    // A row already in view stays where it is.
    let before = row(&h, "Target").unwrap();
    h.get_by_role_and_label(Role::Button, BUTTON).click();
    h.step();
    assert_eq!(h.state().files_flashing().as_deref(), Some(id.as_str()));
    h.run_steps(12);
    assert_eq!(row(&h, "Target").unwrap(), before);
    assert_clickable(&mut h);
    close(h);
}

#[test]
fn a_row_far_from_the_one_in_view_is_scrolled_to() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open(tmp.path());
    open_file(&mut h, "Target");
    act(&mut h, Act::ShowInFiles);
    h.run_steps(12);
    let shown = row(&h, "Target").unwrap();

    // The first folder's note: the pane goes back to the top, and Target,
    // whose folders stay open, is far below it.
    open_file(&mut h, "note-01");
    act(&mut h, Act::ShowInFiles);
    h.run_steps(12);
    assert_in_view(&h, "note-01");
    let away = row(&h, "Target").unwrap();
    assert!(away.top() > shown.top() + 1000.0, "{away:?} from {shown:?}");

    // And back: nothing opens this time, the pane only scrolls.
    open_file(&mut h, "Target");
    act(&mut h, Act::ShowInFiles);
    h.run_steps(12);
    let back = row(&h, "Target").unwrap();
    assert!(
        (back.top() - shown.top()).abs() < 60.0,
        "{back:?} from {shown:?}"
    );
    assert_clickable(&mut h);
    close(h);
}

#[test]
fn the_shortcut_shows_a_hidden_files_pane() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open(tmp.path());
    let id = open_file(&mut h, "Target");
    h.state_mut().layout_mut().unwrap().show_sidebar = false;
    h.run_steps(2);
    assert!(h.query_by_role_and_label(Role::TreeItem, "Top").is_none());

    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::ALT, Key::F);
    h.step();
    assert_eq!(h.state().files_flashing().as_deref(), Some(id.as_str()));
    h.run_steps(12);
    assert!(h.state_mut().layout_mut().unwrap().show_sidebar);
    assert!(folders_open(&h));
    assert_in_view(&h, "Target");
    close(h);
}

#[test]
fn a_selected_folder_gives_the_highlight_back_to_the_file() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open(tmp.path());
    let id = open_file(&mut h, "Target");
    h.get_by_role_and_label(Role::TreeItem, "Folder Area 01")
        .click();
    h.run_steps(2);
    assert_eq!(h.state().selected_folder().as_deref(), Some("Area 01"));

    act(&mut h, Act::ShowInFiles);
    h.run_steps(12);
    assert_eq!(h.state().selected_folder(), None);
    assert_eq!(h.state().selected().as_deref(), Some(id.as_str()));
    assert_in_view(&h, "Target");
    close(h);
}

#[test]
fn a_file_the_tag_filter_hides_gets_a_message_and_nothing_moves() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open(tmp.path());
    open_file(&mut h, "Target");
    h.state_mut().layout_mut().unwrap().show_sidebar = false;
    h.state_mut().hide_tag_for_test(UNTAGGED_KEY);
    h.run_steps(2);

    act(&mut h, Act::ShowInFiles);
    assert!(h
        .state()
        .toast_texts()
        .iter()
        .any(|m| m == "This file is hidden by the tag filter."));
    assert!(!h.state_mut().layout_mut().unwrap().show_sidebar);
    assert!(!folders_open(&h));
    assert_eq!(h.state().files_flashing(), None);
    assert!(h.state().hidden_tags().contains(UNTAGGED_KEY));
    close(h);
}

#[test]
fn with_no_file_open_there_is_no_button_and_the_command_does_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open(tmp.path());
    assert_eq!(h.state().selected(), None);
    assert!(h.query_by_role_and_label(Role::Button, BUTTON).is_none());

    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::ALT, Key::F);
    h.run_steps(3);
    act(&mut h, Act::ShowInFiles);
    assert_eq!(h.state().files_flashing(), None);
    assert!(h.state().open_folders().is_empty());
    close(h);
}

#[test]
fn the_diagram_toolbar_has_the_button_too() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open(tmp.path());
    let id = open_file(&mut h, "Map");
    let want = id.clone();
    wait_for(&mut h, "the diagram", move |a| {
        a.diagram_file_id().as_deref() == Some(want.as_str())
    });
    assert!(row(&h, "Map").is_none());
    // The button is there when the toolbar has room for the file name.
    h.set_size(egui::vec2(1900.0, 960.0));
    h.run_steps(2);

    h.get_by_role_and_label(Role::Button, DIAGRAM_BUTTON)
        .click();
    h.step();
    assert_eq!(h.state().files_flashing().as_deref(), Some(id.as_str()));
    h.run_steps(12);
    assert!(folders_open(&h));
    assert_in_view(&h, "Map");
    close(h);
}
