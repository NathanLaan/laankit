//! egui_kittest flows for the sidebar panes, panels and dialogs, against a project
//! built with `noteliner-core` in a temp folder: search → jump to the
//! line, backlinks → jump, the history list and an old version, the TAGS
//! pane and tag filter, the tag editor, the MCP confirmation's three
//! decisions, and a PDF export.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use noteliner_core::project::Project;
use serde_json::json;

use crate::app::NoteLinerApp;
use crate::backend::McpConfirm;
use crate::config::Paths;
use crate::ui_tests::{file_by_name, harness, index, wait_for};

/// Alpha (tagged `work`) with a "needle" on line 2, and Beta linking to it.
fn fixture(dir: &Path) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        std::fs::create_dir_all(dir).unwrap();
        let mut p = Project::new();
        p.open(dir).await.unwrap();
        let alpha = p
            .create_file(
                "Alpha",
                &json!(["work"]),
                Some("line one\nfind the needle here\nline three\n".into()),
                None,
            )
            .await
            .unwrap();
        p.add_attachment(alpha["id"].as_str().unwrap(), b"plain text", "notes.txt")
            .await
            .unwrap();
        p.create_file(
            "Beta",
            &json!([]),
            Some("See [[Alpha]] for more.\n".into()),
            None,
        )
        .await
        .unwrap();
    });
}

/// A harness with the fixture project open, and its folder.
fn open_project(tmp: &Path) -> (Harness<'static, NoteLinerApp>, PathBuf) {
    let project = tmp.join("notes");
    std::fs::create_dir_all(&project).unwrap();
    fixture(&project);
    let mut h = harness(Paths {
        user_data: tmp.join("NoteLiner"),
    });
    h.run_steps(2);
    h.state_mut().open(project.clone());
    wait_for(&mut h, "the project", |a| a.entries().len() == 2);
    (h, project)
}

fn id_of(h: &Harness<'static, NoteLinerApp>, name: &str) -> String {
    h.state()
        .entries()
        .iter()
        .find(|e| e.name == name)
        .map(|e| e.id.clone())
        .unwrap()
}

fn select(h: &mut Harness<'static, NoteLinerApp>, name: &str) {
    h.get_by_role_and_label(Role::TreeItem, name).click();
    let id = id_of(h, name);
    wait_for(h, name, move |a| {
        a.editor_file_id().as_deref() == Some(id.as_str())
    });
}

fn close(mut h: Harness<'static, NoteLinerApp>) {
    h.state_mut().backend().close_project(Vec::new());
    wait_for(&mut h, "the close", |a| a.project_index().is_none());
}

#[test]
fn search_and_backlinks() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open_project(tmp.path());
    select(&mut h, "Beta");

    // SEARCH: Ctrl+F opens and focuses it; results arrive after the debounce.
    h.key_press_modifiers(Modifiers::COMMAND, Key::F);
    h.run_steps(3);
    h.get_by_label("Search all files").type_text("NEEDLE");
    let alpha = id_of(&h, "Alpha");
    for _ in 0..200 {
        h.step();
        if h.query_by_label("Line 2: find the needle here").is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    h.get_by_label("1 match in 1 file");
    h.get_by_label("Line 2: find the needle here").click();
    let a2 = alpha.clone();
    wait_for(&mut h, "the jump to Alpha line 2", move |a| {
        a.editor_file_id().as_deref() == Some(a2.as_str()) && a.editor_body_line() == 2
    });
    // The line is the note's second: in the file it comes after the block.
    assert!(h.state().editor_cursor().0 > 2);

    // BACKLINKS on Alpha: Beta's line, which jumps to Beta.
    h.state_mut().layout_mut().unwrap().show_backlinks = true;
    for _ in 0..200 {
        h.step();
        if h.query_by_label("Line 1: See [[Alpha]] for more.")
            .is_some()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    h.get_by_label("Line 1: See [[Alpha]] for more.").click();
    let beta = id_of(&h, "Beta");
    wait_for(&mut h, "the backlink jump", move |a| {
        a.editor_file_id().as_deref() == Some(beta.as_str()) && a.editor_body_line() == 1
    });

    close(h);
}

#[test]
fn tags_pane_filter_and_editor() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, project) = open_project(tmp.path());
    h.state_mut().layout_mut().unwrap().show_tags = true;
    select(&mut h, "Beta");

    // A chip toggles the tag on the selected note; the index is saved.
    h.get_by_role_and_label(Role::CheckBox, "work").click();
    let p2 = project.clone();
    wait_for(&mut h, "work on Beta", move |_| {
        file_by_name(&index(&p2), "Beta")["tags"] == json!(["work"])
    });

    // Ctrl+T adds a new tag through the pane's input.
    h.key_press_modifiers(Modifiers::COMMAND, Key::T);
    h.run_steps(3);
    h.get_by_label("New tag name").type_text("later");
    h.step();
    h.key_press(Key::Enter);
    let p3 = project.clone();
    wait_for(&mut h, "later on Beta", move |_| {
        file_by_name(&index(&p3), "Beta")["tags"] == json!(["work", "later"])
    });
    assert_eq!(index(&project)["tagPalette"], json!(["work", "later"]));

    // The tag filter: unchecking "work" hides both notes; Show all brings them back.
    h.get_by_label("Filter by tags").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::CheckBox, "Filter: work")
        .click();
    h.run_steps(2);
    assert!(h.state().hidden_tags().contains("work"));
    assert_eq!(
        h.query_all_by_role(Role::TreeItem).count(),
        1,
        "Beta still shows through `later`"
    );
    h.get_by_label("Hide all").click();
    h.run_steps(2);
    assert_eq!(h.query_all_by_role(Role::TreeItem).count(), 0);
    h.get_by_label("Show all").click();
    h.run_steps(2);
    assert_eq!(h.query_all_by_role(Role::TreeItem).count(), 2);
    h.key_press(Key::Escape);
    h.run_steps(2);

    // The tag editor paints "work" Tomato and saves it at once.
    h.get_by_label("Edit tag colors").click();
    h.run_steps(3);
    h.get_by_role_and_label(Role::ListItem, "work").click();
    h.run_steps(2);
    h.get_by_label("Tomato").click();
    let p4 = project.clone();
    wait_for(&mut h, "the tag colour", move |_| {
        index(&p4)["tagMeta"]["work"]["color"] == "Tomato"
    });
    h.get_by_label("Clear color").click();
    let p5 = project.clone();
    wait_for(&mut h, "the cleared colour", move |_| {
        index(&p5)["tagMeta"].get("work").is_none()
    });
    h.get_by_label("OK").click();
    h.run_steps(2);
    assert!(!h.state().has_overlay());
    close(h);
}

/// An attachment dragged onto the note's text leaves its reference where
/// it was dropped; dropped anywhere else, it leaves nothing.
#[test]
fn an_attachment_dragged_onto_the_text_is_inserted_there() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, project) = open_project(tmp.path());
    h.state_mut().layout_mut().unwrap().show_attachments = true;
    select(&mut h, "Alpha");
    h.run_steps(2);
    let drag = |h: &mut Harness<'static, NoteLinerApp>, to: egui::Pos2| {
        let from = h
            .get_by_role_and_label(Role::ListItem, "notes.txt")
            .rect()
            .center();
        h.hover_at(from);
        h.step();
        h.drag_at(from);
        h.step();
        for i in 1..=10 {
            h.hover_at(from + (to - from) * (i as f32 / 10.0));
            h.step();
        }
        h.drop_at(to);
        h.run_steps(2);
    };
    let text = h.get_by_label("Note text").rect();

    // Let go on the header of the pane: not the text.
    let header = h.get_by_label("Add attachment").rect().center();
    drag(&mut h, header);
    assert!(!h.state().editor_text().contains("_attachments"));

    // Let go below the last line: the end of the text, which is not where
    // the caret is (a note opens with it at the top).
    drag(&mut h, egui::pos2(text.left() + 80.0, text.bottom() - 20.0));
    let after = h.state().editor_text();
    assert_eq!(after.matches("[notes.txt](./_attachments/att-").count(), 1);
    assert!(
        after.starts_with("line one\nfind the needle here\nline three\n[notes.txt]("),
        "at the drop point: {after:?}"
    );
    let p2 = project.clone();
    wait_for(&mut h, "the reference on disk", move |_| {
        std::fs::read_to_string(p2.join("alpha.md"))
            .is_ok_and(|s| s.contains("[notes.txt](./_attachments/att-"))
    });
    close(h);
}

#[test]
fn attachments_insert_and_remove() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, project) = open_project(tmp.path());
    h.state_mut().layout_mut().unwrap().show_attachments = true;
    select(&mut h, "Alpha");
    h.run_steps(2);
    let item = h.get_by_role_and_label(Role::ListItem, "notes.txt");
    item.click_secondary();
    h.run_steps(2);
    h.get_by_label("Insert into Note").click();
    let p2 = project.clone();
    wait_for(&mut h, "the reference on disk", move |_| {
        std::fs::read_to_string(p2.join("alpha.md"))
            .is_ok_and(|s| s.contains("[notes.txt](./_attachments/att-"))
    });

    h.get_by_label("Remove notes.txt").click();
    h.run_steps(3);
    assert!(h.state().has_overlay());
    h.get_by_label("Remove").click();
    let p3 = project.clone();
    wait_for(&mut h, "the removal", move |_| {
        file_by_name(&index(&p3), "Alpha")["attachments"] == json!([])
    });
    let left = std::fs::read_dir(project.join("_attachments"))
        .map(|d| d.count())
        .unwrap_or(0);
    assert_eq!(left, 0, "the stored file is gone too");
    close(h);
}

#[test]
fn mcp_confirm_allow_session_deny() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(Paths {
        user_data: tmp.path().join("NoteLiner"),
    });
    h.run_steps(2);
    for id in 1..=3 {
        h.state_mut().push_mcp_confirm(McpConfirm {
            id,
            tool: "add_attachment".into(),
            summary: format!("Attach file {id}"),
            args: json!({ "fileId": "a", "dataBase64": "x".repeat(200) }),
        });
    }
    h.run_steps(3);
    h.get_by_label("Attach file 1");
    h.get_by_label("Allow once").click();
    h.run_steps(3);
    // The second request: its raw arguments, with the payload cut.
    h.get_by_label("Attach file 2");
    h.get_by_label_contains("Show raw arguments").click();
    h.run_steps(2);
    assert!(h.query_by_label_contains("<200 bytes base64>").is_some());
    h.get_by_label("Allow for session").click();
    h.run_steps(3);
    h.get_by_label("Attach file 3");
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert_eq!(
        h.state().mcp_decisions(),
        [(1, "allow"), (2, "session"), (3, "deny")]
    );
}

#[test]
fn pdf_export_is_a_pdf() {
    let tmp = tempfile::tempdir().unwrap();
    let rt = tokio::runtime::Runtime::new().unwrap();
    let exporter = Arc::new(noteliner_export::LazyExporter::spawn(
        laankit_egui::fonts::bundled_faces().iter().map(|(_, b)| *b),
    ));
    let raw = "---\nname: Alpha\n---\n# Heading\n\nSome **bold** text and a [[Wikilink]].\n\n- one\n- two\n\n```rust\nfn main() {}\n```\n";
    let pdf = rt
        .block_on(crate::backend::pdf_bytes(
            exporter,
            raw.into(),
            "Alpha".into(),
            tmp.path().to_path_buf(),
        ))
        .unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let doc = hayro::hayro_syntax::Pdf::new(Arc::new(pdf)).expect("hayro reads it");
    assert_eq!(doc.pages().len(), 1);
}

#[test]
fn settings_has_project_and_editor_tabs() {
    const FRONTMATTER: &str = "Write YAML frontmatter to .md files";
    const SPELLING: &str = "Check spelling";
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open_project(tmp.path());
    h.key_press_modifiers(Modifiers::COMMAND, Key::Comma);
    h.run_steps(3);

    // The UI tab keeps the look of the app only.
    assert!(h.query_by_label("Custom Window Titlebar").is_some());
    assert!(h.query_by_label(FRONTMATTER).is_none());
    assert!(h.query_by_label(SPELLING).is_none());

    h.get_by_role_and_label(Role::Button, "Project").click();
    h.run_steps(3);
    assert!(h.query_by_label(FRONTMATTER).is_some());
    assert!(h.query_by_label("Open in file manager").is_some());
    assert!(h.query_by_label(SPELLING).is_none());

    h.get_by_role_and_label(Role::Button, "Editor").click();
    h.run_steps(3);
    assert!(h.query_by_label(SPELLING).is_some());
    assert!(h.query_by_label(FRONTMATTER).is_none());
    close(h);
}

#[test]
fn help_is_a_window_you_can_work_beside() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _) = open_project(tmp.path());

    // The toolbar button opens it, and it is not a dialog over the app.
    h.get_by_label("Help (F1)").click();
    h.run_steps(3);
    assert!(h.state().help_open());
    assert!(!h.state().has_overlay(), "Help is not modal");
    assert!(h.query_by_label("Search help").is_some());

    // The page on writing a presentation.
    h.get_by_role_and_label(Role::Button, "Presentation Formatting")
        .scroll_to_me();
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Presentation Formatting")
        .click();
    h.run_steps(3);
    assert_eq!(
        h.state().help_page().as_deref(),
        Some("presentation-formatting")
    );

    // The app behind it still takes commands: Settings opens over it, and
    // Help is still there when Settings closes.
    h.key_press_modifiers(Modifiers::COMMAND, Key::Comma);
    h.run_steps(3);
    assert!(h.state().has_overlay(), "Settings");
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert!(!h.state().has_overlay());
    assert!(h.state().help_open());

    // F1 closes it again.
    h.key_press(Key::F1);
    h.run_steps(3);
    assert!(!h.state().help_open());
    close(h);
}

/// A harness with a project of two notes, a presentation, and a diagram.
fn open_mixed(tmp: &Path) -> (Harness<'static, NoteLinerApp>, PathBuf) {
    let project = tmp.join("notes");
    std::fs::create_dir_all(&project).unwrap();
    fixture(&project);
    std::fs::write(
        project.join("talk.md"),
        "---\npresentation:\n  theme: dark\n---\n# Talk\n",
    )
    .unwrap();
    std::fs::write(project.join("map.mmd"), "flowchart LR\n  a[\"Alpha\"]\n").unwrap();
    let mut h = harness(Paths {
        user_data: tmp.join("NoteLiner"),
    });
    h.run_steps(2);
    h.state_mut().open(project.clone());
    wait_for(&mut h, "the project", |a| a.entries().len() == 4);
    (h, project)
}

#[test]
fn files_info_counts_each_kind_and_has_no_git_part_in_a_plain_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _project) = open_mixed(tmp.path());

    h.get_by_label("Files info").click();
    h.run_steps(3);
    for row in ["Notes: 2", "Presentations: 1", "Diagrams: 1", "Total: 4"] {
        assert!(h.query_by_label(row).is_some(), "{row}");
    }
    assert!(h.query_by_label("Refresh Git status").is_none());

    // The tag filter leaves the counts alone.
    h.state_mut().hide_tag_for_test("work");
    h.run_steps(2);
    assert!(h.query_by_label("Total: 4").is_some());

    // Escape closes it.
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert!(h.query_by_label("Total: 4").is_none());
    close(h);
}

#[test]
fn files_info_says_so_when_git_cannot_read_the_repository() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, project) = open_mixed(tmp.path());
    // Enough to look like a repository, and not enough to be one.
    std::fs::create_dir_all(project.join(".git")).unwrap();
    std::fs::write(project.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();

    h.get_by_label("Files info").click();
    // With `git` installed it fails to read it; with none, it says that.
    wait_for(&mut h, "git's answer", |a| a.files_info_git_failed());
    h.run_steps(2);
    assert!(h.query_by_label("Total: 4").is_some());
    assert!(h.query_by_label("Refresh Git status").is_some());
    assert!(
        h.query_by_label_contains("Git could not read this repository")
            .is_some()
            || h.query_by_label_contains("Git is not installed").is_some()
    );
    assert_eq!(
        std::fs::read_to_string(project.join(".git/HEAD")).unwrap(),
        "ref: refs/heads/main\n"
    );
    close(h);
}

/// Skipped where `git` is not installed.
#[test]
fn files_info_shows_the_repository_and_its_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, project) = open_mixed(tmp.path());
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(&project)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .output()
            .is_ok_and(|o| o.status.success())
    };
    if !git(&["init", "-q", "-b", "main"]) {
        eprintln!("git is not installed: skipped");
        return;
    }
    assert!(git(&[
        "remote",
        "add",
        "origin",
        "https://me:secret@example.com/you/notes.git"
    ]));

    h.get_by_label("Files info").click();
    wait_for(&mut h, "git's answer", |a| a.files_info_git_ready());
    h.run_steps(2);
    assert!(h
        .query_by_label("Repository: https://example.com/you/notes.git")
        .is_some());
    assert!(h.query_by_label("Branch: main").is_some());
    // Nothing is committed, so every file is a change.
    assert!(h.query_by_label_contains("uncommitted changes").is_some());
    close(h);
}
