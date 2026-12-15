//! egui_kittest flows for the files in a project's folders that are not
//! notes or diagrams: their rows in the FILES pane, the click, the
//! double-click and Enter, the right-click menu, the Show other files
//! setting, and files added and removed by another program. The tests hand
//! nothing to the system: the app records what it would have opened.

use std::path::{Path, PathBuf};

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

use crate::app::NoteLinerApp;
use crate::commands::Act;
use crate::config::Paths;
use crate::ui_tests::{index, tree_rows, wait_for};
use crate::ui_tests_folders::touch_dir;

type H = Harness<'static, NoteLinerApp>;

/// `top` and `Work/plan`, with a PDF and a picture beside the plan, a
/// picture at the top, and things NoteLiner doesn't list.
fn mixed(dir: &Path) {
    let write = |path: &str, text: &str| {
        let p = dir.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    write("top.md", "# Top\n");
    write("Work/plan.md", "---\ntags:\n  - work\n---\n# Plan\n");
    write("Work/report.pdf", "%PDF");
    write("Work/photo.PNG", "png");
    write("logo.svg", "<svg/>");
    write("_draft.png", "x");
    write(".hidden.pdf", "x");
    write("Work/_attachments/att.png", "x");
}

fn open(tmp: &Path) -> (H, PathBuf, Paths) {
    let project = tmp.join("notes");
    std::fs::create_dir_all(&project).unwrap();
    mixed(&project);
    let paths = Paths {
        user_data: tmp.join("NoteLiner"),
    };
    // 60 frames a second, so two clicks a frame apart are a double click
    // (the default step is 0.25 s).
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 960.0))
        .with_step_dt(1.0 / 60.0)
        .with_context_setup(laankit_egui::fonts::install)
        .build_ui_state(
            |ui, app: &mut NoteLinerApp| app.show(ui),
            NoteLinerApp::new(None, paths.clone()),
        );
    h.run_steps(2);
    h.state_mut().open(project.clone());
    wait_for(&mut h, "the project", |a| a.entries().len() == 2);
    // The folder is open in each test: its rows are what they are about.
    h.get_by_role_and_label(Role::TreeItem, "Folder Work")
        .click();
    h.run_steps(2);
    (h, project, paths)
}

fn row<'a>(h: &'a H, name: &'a str) -> egui_kittest::Node<'a> {
    h.get_by_role_and_label(Role::TreeItem, name)
}

fn act(h: &mut H, act: Act) {
    let ctx = h.ctx.clone();
    h.state_mut().apply_for_test(&ctx, act);
    h.run_steps(3);
}

fn close(mut h: H) {
    h.state_mut().backend().close_project(Vec::new());
    wait_for(&mut h, "the close", |a| a.project_index().is_none());
}

#[test]
fn other_files_are_rows_under_their_folder_and_not_in_the_index() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, project, _) = open(tmp.path());
    // One list with the notes, by name, under the folders. Nothing whose
    // name starts with `.` or `_`, and nothing from `_attachments`.
    assert_eq!(
        tree_rows(&h),
        [
            "Folder Work",
            "photo.PNG",
            "plan",
            "report.pdf",
            "logo.svg",
            "top"
        ]
    );
    assert_eq!(
        h.state().other_files(),
        ["Work/photo.PNG", "Work/report.pdf", "logo.svg"]
    );
    // The index lists the two notes and nothing about the rest.
    let i = index(&project);
    assert_eq!(i["files"].as_array().unwrap().len(), 2);
    assert!(!i.to_string().contains("report"));

    // A click selects the row and opens no tab. New items go to its folder.
    row(&h, "top").click();
    h.run_steps(3);
    let tabs = h.state().tab_ids();
    row(&h, "report.pdf").click();
    h.run_steps(3);
    assert_eq!(
        h.state().selected_other().as_deref(),
        Some("Work/report.pdf")
    );
    assert_eq!(h.state().selected_folder(), None);
    assert_eq!(h.state().tab_ids(), tabs);
    assert!(h.state().opened_in_system().is_empty());

    // Delete is not for a file that isn't NoteLiner's, nor for the note
    // open behind it.
    act(&mut h, Act::DeleteFile);
    assert!(!h.state().has_overlay());
    assert!(project.join("Work/report.pdf").exists());
    assert!(project.join("top.md").exists());

    // The arrow keys step through notes and diagrams only, and a note takes
    // the selection back.
    h.key_press(Key::ArrowUp);
    h.run_steps(3);
    assert_eq!(h.state().selected_other(), None);
    let plan = h
        .state()
        .entries()
        .iter()
        .find(|e| e.name == "plan")
        .map(|e| e.id.clone());
    assert_eq!(h.state().selected(), plan);
    assert!(h.state().opened_in_system().is_empty());
    close(h);
}

#[test]
fn a_double_click_and_enter_open_the_file_in_the_default_app() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, project, _) = open(tmp.path());
    let report = project.join("Work").join("report.pdf");

    // A second passes first, or the click that opened the folder would make
    // these the second and third of a triple click. Then two clicks a few
    // frames apart, each a press and a release in frames of their own.
    h.run_steps(60);
    let at = row(&h, "report.pdf").rect().center();
    for _ in 0..2 {
        for pressed in [true, false] {
            h.event(egui::Event::PointerMoved(at));
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            h.step();
        }
    }
    h.run_steps(3);
    assert_eq!(h.state().opened_in_system(), std::slice::from_ref(&report));
    // No tab opened, and nothing asks for a rename.
    assert!(h.state().tab_ids().is_empty());
    assert_eq!(h.query_all_by_role(Role::TextInput).count(), 0);

    // Enter on the selected row does the same.
    row(&h, "logo.svg").click();
    h.run_steps(3);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(
        h.state().opened_in_system(),
        [report, project.join("logo.svg")]
    );
    close(h);
}

#[test]
fn the_menu_opens_the_file_opens_its_folder_and_copies_its_path() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, project, _) = open(tmp.path());
    let photo = project.join("Work").join("photo.PNG");
    let menu = |h: &mut H, item: &str| {
        row(h, "photo.PNG").click_secondary();
        h.run_steps(3);
        h.get_by_label_contains(item).click();
    };

    // The menu has the three items and no more: no Rename, Move or Delete.
    row(&h, "photo.PNG").click_secondary();
    h.run_steps(3);
    assert_eq!(
        h.state().selected_other().as_deref(),
        Some("Work/photo.PNG")
    );
    for item in ["Open in File System", "Copy Path"] {
        assert!(h.query_by_label_contains(item).is_some(), "{item}");
    }
    for item in ["Rename", "Delete", "Move", "Duplicate", "Save to"] {
        assert!(h.query_by_label_contains(item).is_none(), "{item}");
    }
    h.key_press(Key::Escape);
    h.run_steps(3);

    menu(&mut h, "Open in File System");
    h.run_steps(3);
    assert_eq!(h.state().opened_in_system(), [project.join("Work")]);

    menu(&mut h, "Copy Path");
    let mut copied = Vec::new();
    for _ in 0..4 {
        h.step();
        for command in &h.output().platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                copied.push(text.clone());
            }
        }
    }
    assert_eq!(copied, [photo.display().to_string()]);

    // "Open" alone: the first item, which the other two labels also hold.
    row(&h, "photo.PNG").click_secondary();
    h.run_steps(3);
    h.get_all_by_label_contains("Open")
        .find(|n| {
            n.accesskit_node()
                .label()
                .is_some_and(|l| l.trim_end().ends_with("Open"))
        })
        .expect("the Open item")
        .click();
    h.run_steps(3);
    assert_eq!(h.state().opened_in_system(), [project.join("Work"), photo]);
    close(h);
}

#[test]
fn the_setting_hides_and_shows_the_other_files() {
    const SETTING: &str = "Show other files";
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _, paths) = open(tmp.path());
    assert!(paths.prefs().files_show_others, "on by default");
    row(&h, "report.pdf").click();
    h.run_steps(3);

    h.key_press_modifiers(Modifiers::COMMAND, Key::Comma);
    h.run_steps(3);
    h.get_by_label(SETTING).click();
    h.run_steps(3);
    assert!(!paths.prefs().files_show_others);
    // At once, behind the dialog: the pane is as it was before other files.
    assert_eq!(tree_rows(&h), ["Folder Work", "plan", "top"]);
    assert_eq!(h.state().selected_other(), None);

    h.get_by_label(SETTING).click();
    h.run_steps(3);
    assert!(paths.prefs().files_show_others);
    assert!(tree_rows(&h).contains(&"report.pdf".to_string()));
    close(h);
}

#[test]
fn files_added_and_removed_by_another_program_come_and_go() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, project, _) = open(tmp.path());
    row(&h, "report.pdf").click();
    h.run_steps(3);

    std::fs::write(project.join("Work/budget.xlsx"), "x").unwrap();
    touch_dir(&project.join("Work"));
    h.state_mut().check_now();
    wait_for(&mut h, "the new file", |a| {
        a.other_files().contains(&"Work/budget.xlsx".to_string())
    });
    assert!(tree_rows(&h).contains(&"budget.xlsx".to_string()));
    // The selection is still there.
    assert_eq!(
        h.state().selected_other().as_deref(),
        Some("Work/report.pdf")
    );

    // The selected one is removed: its row and the selection go.
    std::fs::remove_file(project.join("Work/report.pdf")).unwrap();
    touch_dir(&project.join("Work"));
    h.state_mut().check_now();
    wait_for(&mut h, "the removal", |a| {
        !a.other_files().contains(&"Work/report.pdf".to_string())
    });
    assert!(!tree_rows(&h).contains(&"report.pdf".to_string()));
    assert_eq!(h.state().selected_other(), None);
    // Nothing of this reached the index.
    assert_eq!(index(&project)["files"].as_array().unwrap().len(), 2);
    close(h);
}

#[test]
fn a_tag_filter_hides_the_other_files() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _, _) = open(tmp.path());
    h.state_mut().hide_tag_for_test(crate::model::UNTAGGED_KEY);
    h.run_steps(3);
    // Only `plan`, tagged `work`, passes: other files have no tags.
    assert_eq!(tree_rows(&h), ["Folder Work", "plan"]);
    close(h);
}
