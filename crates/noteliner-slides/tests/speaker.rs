//! The presenter, headless: egui_kittest embeds viewports, so the audience and speaker views are
//! panels in the same context, and their contents, buttons and keys can be driven without opening
//! a real window or putting a display into full screen. Viewport commands are checked through the
//! presenter's command log.

use std::collections::HashMap;

use egui::{Key, ViewportCommand, ViewportId};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use noteliner_slides::{parse_deck, Deck, PassThrough, Presenter, PresenterAction};

const MD: &str = "\
## Alpha

First body.

<!-- notes: Say **hello** first. -->

## Beta

Second body, with $x^2$.

## Gamma

Third.
";

struct State {
    deck: Deck,
    presenter: Presenter,
    actions: Vec<PresenterAction>,
    exited: bool,
}

fn harness(start: usize) -> Harness<'static, State> {
    let state = State {
        deck: parse_deck(MD, None),
        presenter: Presenter::new(start).with_speaker_view(true),
        actions: Vec::new(),
        exited: false,
    };
    let vars = HashMap::new();
    Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .with_context_setup(laankit_egui::fonts::install)
        .build_ui_state(
            move |ui, s: &mut State| {
                if s.exited {
                    return;
                }
                let actions = s.presenter.show(ui.ctx(), &s.deck, &vars, &images());
                s.exited |= actions.contains(&PresenterAction::Exit);
                s.actions.extend(actions);
            },
            state,
        )
}

#[test]
fn speaker_view_shows_current_next_notes_and_timer() {
    let mut h = harness(1);
    h.run();
    assert!(h.state().presenter.speaker_view_open());
    h.get_by_label("Slide 1 of 3"); // the audience view
    h.get_by_label("Current slide 1");
    h.get_by_label("Next slide 2");
    h.get_by_label("Slide 1 / 3");
    h.get_by_label("Pause (T)");
    // The notes, rendered (bold is its own span, so look for a part).
    assert!(
        h.query_by_label_contains("hello").is_some(),
        "the notes are shown"
    );
    let timer = h.state().presenter.timer().expect("a timer");
    assert!(timer.running(), "the timer starts with the presentation");
}

#[test]
fn both_windows_move_together() {
    let mut h = harness(1);
    h.run();
    // A key (read by whichever window has focus; here the embedded one).
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(h.state().presenter.index(), 2);
    h.get_by_label("Slide 2 of 3");
    h.get_by_label("Current slide 2");
    h.get_by_label("Next slide 3");
    // The speaker view's own buttons.
    h.get_by_label("Next ▶").click();
    h.run();
    assert_eq!(h.state().presenter.index(), 3);
    h.get_by_label("Current slide 3");
    h.get_by_label("End of presentation");
    h.get_by_label("◀ Previous").click();
    h.run();
    assert_eq!(h.state().presenter.index(), 2);
    assert!(h
        .state()
        .actions
        .iter()
        .filter(|a| matches!(a, PresenterAction::Changed(_)))
        .eq([
            &PresenterAction::Changed(2),
            &PresenterAction::Changed(3),
            &PresenterAction::Changed(2)
        ]));
}

#[test]
fn timer_pauses_from_its_button_and_key() {
    let mut h = harness(1);
    h.run();
    h.get_by_label("Pause (T)").click();
    h.run();
    assert!(!h.state().presenter.timer().unwrap().running());
    h.get_by_label("Resume (T)");
    h.key_press(Key::T);
    h.run();
    assert!(h.state().presenter.timer().unwrap().running());
}

#[test]
fn ending_closes_the_speaker_view_and_leaves_the_hosts_window() {
    let mut h = harness(2);
    h.run();
    h.get_by_label("End (Esc)").click();
    h.run();
    let state = h.state();
    assert_eq!(state.actions.last(), Some(&PresenterAction::Exit));
    assert!(!state.presenter.speaker_view_open());
    assert!(
        state
            .presenter
            .commands_sent()
            .iter()
            .all(|(id, _)| *id != ViewportId::ROOT),
        "the host's window is never moved or resized"
    );
}

#[test]
fn f11_is_the_audience_windows() {
    let mut h = harness(1);
    h.run();
    assert!(h.state().presenter.fullscreen());
    h.key_press(Key::F11);
    h.run();
    assert!(!h.state().presenter.fullscreen());
    assert_eq!(
        h.state().presenter.commands_sent(),
        [(
            Presenter::audience_viewport_id(),
            ViewportCommand::Fullscreen(false)
        )]
    );
}

/// Embedded, the panels have the keyboard until a click elsewhere, and get
/// it back with a click on one or when brought to the front.
#[test]
fn the_keyboard_follows_the_click() {
    let mut h = harness(1);
    h.run();
    assert!(h.state().presenter.has_keyboard());
    // A click on the host's own part of the window (top left).
    let host = egui::pos2(20.0, 20.0);
    let click = |h: &mut Harness<'static, State>, pos| {
        h.event(egui::Event::PointerMoved(pos));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run();
        }
    };
    click(&mut h, host);
    assert!(!h.state().presenter.has_keyboard());
    h.key_press(Key::ArrowRight);
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(h.state().presenter.index(), 1, "the keys are the host's");
    assert!(!h.state().exited);

    h.state_mut().presenter.bring_to_front();
    h.run();
    assert!(h.state().presenter.has_keyboard());
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(h.state().presenter.index(), 2);
}

/// The deck can change under a running presentation.
#[test]
fn the_slide_shown_follows_the_deck() {
    let mut h = harness(3);
    h.run();
    h.get_by_label("Slide 3 of 3");
    h.state_mut().deck = parse_deck("## Only\n\nNew text.\n", None);
    h.run();
    assert_eq!(h.state().presenter.index(), 1);
    h.get_by_label("Slide 1 of 1");
    // No slides: still presenting.
    h.state_mut().deck = parse_deck("", None);
    h.run();
    assert!(!h.state().exited);
    h.state_mut().presenter.go_to(2);
    h.state_mut().deck = parse_deck(MD, None);
    h.run();
    h.get_by_label("Slide 2 of 3");
}

#[test]
fn escape_in_either_window_ends() {
    let mut h = harness(1);
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert!(h.state().exited);
}

#[test]
fn without_a_speaker_view_nothing_extra_opens() {
    let state = State {
        deck: parse_deck(MD, None),
        presenter: Presenter::new(1),
        actions: Vec::new(),
        exited: false,
    };
    let vars = HashMap::new();
    let mut h = Harness::builder()
        .with_size(egui::vec2(800.0, 450.0))
        .with_context_setup(laankit_egui::fonts::install)
        .build_ui_state(
            move |ui, s: &mut State| {
                let a = s.presenter.show(ui.ctx(), &s.deck, &vars, &images());
                s.actions.extend(a);
            },
            state,
        );
    h.run();
    assert!(!h.state().presenter.speaker_view_open());
    assert!(h.query_by_label("Current slide 1").is_none());
    assert!(h.state().presenter.timer().is_none());
}

fn images() -> noteliner_slides::SharedImages {
    std::sync::Arc::new(PassThrough)
}
