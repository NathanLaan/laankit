//! Presenting: the deck in a full-screen window of its own, one slide at a
//! time, optionally with a speaker view in another window. The host's window
//! is left as it is, so the deck can be edited while it is presented: hand
//! [`Presenter::show`] the deck as it is now, every frame.
//!
//! **Audience view.** A native window (an egui *immediate* viewport,
//! [`Presenter::audience_viewport_id`]) that opens full screen. Its keys are
//! read from its own input, so the host's window keeps its shortcuts. Moving
//! the mouse over it shows a small bar of controls at the bottom (previous,
//! next, the slide number and Exit) for [`CONTROLS_SECONDS`]; the pointer is
//! hidden with it. F11 makes it an ordinary window and full screen again.
//! Closing the window stops presenting.
//!
//! **Speaker view** ([`Presenter::with_speaker_view`]). Another native
//! window with the current slide, the next slide, the current slide's notes
//! (rendered Markdown), an elapsed timer and the clock. Both windows take the
//! same keys and show the same slide: there is one [`Presenter`], and both
//! windows are drawn from it in the host's frame. Immediate viewports, rather
//! than deferred ones, keep it that way: a deferred viewport runs on its own
//! schedule and would need the deck, the slide index and the timer shared
//! behind locks.
//!
//! *Placement.* The host lists the displays ([`Presenter::set_displays`],
//! from its window: egui itself doesn't list them). The audience window
//! opens full screen on the one asked for ([`Presenter::with_display`]), or
//! where the system puts a new window, and **D** moves it to the next display
//! (`ViewportCommand::SetMonitor`). The speaker window opens as a normal
//! window: drag it to the presenter's display. Where the system reports
//! window positions (not Wayland), **X** ("Swap displays") moves the
//! full-screen audience window to the display the speaker window is on and
//! the speaker window to where the audience window was. Closing the speaker
//! window keeps presenting.
//!
//! *Without a second window.* Where egui embeds viewports (a backend that
//! can't open another window, and the headless tests), both views are panels
//! over the host's window. The audience panel then has the keyboard after a
//! click on it and loses it to a click elsewhere
//! ([`Presenter::has_keyboard`]): the host skips its own shortcuts while it
//! does.
//!
//! | Key                                               | Does                    |
//! |---------------------------------------------------|-------------------------|
//! | →, ↓, Space, Page Down, Enter, N, or a click      | Next slide              |
//! | ←, ↑, Page Up, Backspace, P                       | Previous slide          |
//! | Home / End                                        | First / last slide      |
//! | S                                                 | Show or hide the notes on the audience view |
//! | T / R                                             | Pause or resume / reset the timer (speaker view) |
//! | X                                                 | Swap displays (speaker view) |
//! | D                                                 | Move to the next display (two or more displays) |
//! | F11                                               | An ordinary window, or full screen again |
//! | Escape                                            | Stop presenting         |

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use egui::{
    pos2, vec2, Align2, Color32, FontId, Id, Key, Modifiers, Order, Rect, RichText, Sense, Ui,
    ViewportBuilder, ViewportClass, ViewportCommand, ViewportId,
};

use crate::deck::{Deck, Slide};
use crate::render::{ImageSource, SlideView};

const NEXT: [Key; 6] = [
    Key::ArrowRight,
    Key::ArrowDown,
    Key::Space,
    Key::PageDown,
    Key::Enter,
    Key::N,
];
const PREVIOUS: [Key; 5] = [
    Key::ArrowLeft,
    Key::ArrowUp,
    Key::PageUp,
    Key::Backspace,
    Key::P,
];
/// The speaker window's size when it opens.
const SPEAKER_SIZE: [f32; 2] = [1000.0, 640.0];
/// The audience window's size out of full screen (F11).
const AUDIENCE_SIZE: [f32; 2] = [1280.0, 720.0];
/// The audience panel's size at most, where viewports are embedded.
const EMBEDDED_AUDIENCE: [f32; 2] = [480.0, 300.0];
/// At most this many viewport commands are kept in [`Presenter::commands_sent`].
const COMMAND_LOG: usize = 64;

/// How long the audience view's controls stay after the mouse last moved.
pub const CONTROLS_SECONDS: f64 = 3.0;

/// One of the computer's displays, as the host read it from the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Display {
    /// Its place in the system's list, which `ViewportCommand::SetMonitor` takes.
    pub index: usize,
    /// The system's name for it (`DP-1`, `\\.\DISPLAY1`), if it has one.
    pub name: Option<String>,
    /// Its size in pixels.
    pub size: [u32; 2],
    /// The host's window is on it.
    pub current: bool,
}

impl Display {
    /// "Display 2: 1920 x 1080 (HDMI-A-1)".
    pub fn label(&self) -> String {
        let [w, h] = self.size;
        let base = format!("Display {}: {w} x {h}", self.index + 1);
        match self.name.as_deref().filter(|n| !n.is_empty()) {
            Some(name) => format!("{base} ({name})"),
            None => base,
        }
    }
}

/// What the host should do after a frame of presenting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresenterAction {
    /// The presentation was moved to this display (its index) while
    /// presenting; e.g. to remember the choice.
    DisplayChosen(usize),
    /// The slide shown changed (1-based); e.g. to mark it in a list.
    Changed(usize),
    /// Stop presenting: drop the [`Presenter`].
    Exit,
}

/// A navigation step, from either window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Next,
    Previous,
    First,
    Last,
    ToggleNotes,
    ToggleTimer,
    ResetTimer,
    SwapDisplays,
    /// An ordinary window, or full screen again, without stopping.
    ToggleFullscreen,
    /// To the next display in the list.
    NextDisplay,
    Exit,
}

/// An elapsed-time stopwatch over egui's clock (`InputState::time`, seconds).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timer {
    /// Seconds counted before the current run.
    banked: f64,
    /// When the current run started, if running.
    since: Option<f64>,
}

impl Timer {
    /// A timer running from `now`.
    pub fn started(now: f64) -> Self {
        Self {
            banked: 0.0,
            since: Some(now),
        }
    }

    pub fn running(&self) -> bool {
        self.since.is_some()
    }

    pub fn elapsed(&self, now: f64) -> f64 {
        self.banked + self.since.map_or(0.0, |s| (now - s).max(0.0))
    }

    /// Pauses a running timer, resumes a paused one.
    pub fn toggle(&mut self, now: f64) {
        match self.since.take() {
            Some(s) => self.banked += (now - s).max(0.0),
            None => self.since = Some(now),
        }
    }

    /// Back to zero, keeping whether it runs.
    pub fn reset(&mut self, now: f64) {
        self.banked = 0.0;
        if self.since.is_some() {
            self.since = Some(now);
        }
    }

    /// `M:SS`, or `H:MM:SS` from an hour.
    pub fn format(&self, now: f64) -> String {
        let t = self.elapsed(now).floor() as u64;
        let (h, m, s) = (t / 3600, (t / 60) % 60, t % 60);
        if h > 0 {
            format!("{h}:{m:02}:{s:02}")
        } else {
            format!("{m}:{s:02}")
        }
    }
}

/// The speaker view's state.
#[derive(Clone)]
struct Speaker {
    open: bool,
    timer: Option<Timer>,
    /// The speaker window's outer rect, as last seen.
    outer: Option<Rect>,
    /// The notes' rich-text view (scroll position and layout cache).
    notes: Arc<Mutex<laankit_richtext::RichView>>,
}

impl std::fmt::Debug for Speaker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Speaker")
            .field("open", &self.open)
            .field("timer", &self.timer)
            .field("outer", &self.outer)
            .finish_non_exhaustive()
    }
}

/// A running presentation. Keep it while presenting and call [`Presenter::show`]
/// every frame, after the rest of the UI. Dropping it closes its windows.
#[derive(Clone, Debug)]
pub struct Presenter {
    /// 1-based.
    index: usize,
    notes: bool,
    started: bool,
    /// Whether the audience window is full screen now (F11 changes it).
    fullscreen: bool,
    /// When the mouse last moved over the audience view (egui's clock).
    last_move: Option<f64>,
    /// The displays, as the host last listed them.
    displays: Vec<Display>,
    /// The display the audience window was sent to (an index), if it was.
    display: Option<usize>,
    /// The display the audience window opens on: set once, when presenting
    /// starts, since it is part of the window's builder.
    opens_on: Option<usize>,
    /// The audience window's outer rect, as last seen.
    outer: Option<Rect>,
    /// What both windows are built from (the host's app id and icon).
    window: ViewportBuilder,
    /// The audience window's title.
    title: String,
    /// The views are panels over the host's window (see the module docs).
    embedded: bool,
    /// Embedded: the audience panel has the keyboard.
    keyboard: bool,
    /// Bring the audience window to the front on the next frame.
    front: bool,
    speaker: Option<Speaker>,
    sent: Vec<(ViewportId, ViewportCommand)>,
}

impl Presenter {
    /// Starts at slide `start` (1-based; clamped to the deck).
    pub fn new(start: usize) -> Self {
        Self {
            index: start.max(1),
            notes: false,
            started: false,
            fullscreen: false,
            last_move: None,
            displays: Vec::new(),
            display: None,
            opens_on: None,
            outer: None,
            window: ViewportBuilder::default(),
            title: "Presentation".into(),
            embedded: false,
            keyboard: false,
            front: false,
            speaker: None,
            sent: Vec::new(),
        }
    }

    /// Also shows the speaker view in a second window.
    pub fn with_speaker_view(mut self, on: bool) -> Self {
        self.speaker = on.then(|| Speaker {
            open: true,
            timer: None,
            outer: None,
            notes: Arc::default(),
        });
        self
    }

    /// What the windows are built from: the host's app id and icon, so they
    /// group with its window. The presenter sets their titles and sizes.
    pub fn with_window(mut self, builder: ViewportBuilder) -> Self {
        self.window = builder;
        self
    }

    /// The audience window's title.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// The slide on screen (1-based).
    pub fn index(&self) -> usize {
        self.index
    }

    /// Shows slide `index` (1-based; clamped to the deck when next shown).
    pub fn go_to(&mut self, index: usize) {
        self.index = index.max(1);
    }

    /// Brings the audience window to the front, with the keyboard.
    pub fn bring_to_front(&mut self) {
        self.front = true;
    }

    /// Whether the presenter's keys come from the host's own input: only
    /// where viewports are embedded, while the audience panel has the
    /// keyboard. The host skips its shortcuts while this holds.
    pub fn has_keyboard(&self) -> bool {
        self.embedded && self.keyboard
    }

    /// Embedded: gives the audience panel the keyboard, or takes it away
    /// (as a click on the panel, or elsewhere, does).
    pub fn set_keyboard(&mut self, on: bool) {
        self.keyboard = on;
    }

    /// Whether the speaker notes are showing on the audience view.
    pub fn notes_visible(&self) -> bool {
        self.notes
    }

    /// Opens full screen on the display at `index` rather than where the
    /// system puts a new window. Ignored unless [`Self::set_displays`] lists
    /// it.
    pub fn with_display(mut self, index: Option<usize>) -> Self {
        self.display = index;
        self
    }

    /// The computer's displays; call it before [`Self::show`] whenever the
    /// list is read. With fewer than two, nothing about displays is offered.
    pub fn set_displays(&mut self, displays: Vec<Display>) {
        self.displays = displays;
    }

    /// The display the audience window was sent to, if it was sent to one.
    pub fn display(&self) -> Option<usize> {
        self.display
    }

    /// Whether there is another display to move to.
    fn can_move(&self) -> bool {
        self.displays.len() >= 2
    }

    /// Moves the audience window to the display after the one it is on.
    /// Returns the display's index.
    fn next_display(&mut self, ctx: &egui::Context) -> Option<usize> {
        if !self.can_move() {
            return None;
        }
        // Not sent anywhere: it opened beside the host's window, most likely.
        let here = self
            .display
            .or_else(|| self.displays.iter().find(|d| d.current).map(|d| d.index));
        let at = here.and_then(|i| self.displays.iter().position(|d| d.index == i));
        let next = match at {
            Some(at) => (at + 1) % self.displays.len(),
            None => 0,
        };
        let index = self.displays[next].index;
        self.display = Some(index);
        self.send(
            ctx,
            Self::audience_viewport_id(),
            ViewportCommand::SetMonitor(index),
        );
        self.fullscreen = true;
        Some(index)
    }

    /// Whether the audience window is full screen (F11 changes it).
    pub fn fullscreen(&self) -> bool {
        self.fullscreen
    }

    /// Whether the audience view's controls are showing at `now` (egui's clock).
    pub fn controls_visible(&self, now: f64) -> bool {
        self.last_move.is_some_and(|t| now - t < CONTROLS_SECONDS)
    }

    /// Whether the speaker window is open.
    pub fn speaker_view_open(&self) -> bool {
        self.speaker.as_ref().is_some_and(|s| s.open)
    }

    /// The speaker timer, once presenting has started.
    pub fn timer(&self) -> Option<Timer> {
        self.speaker.as_ref().and_then(|s| s.timer)
    }

    /// The viewport commands this presenter sent, oldest first (the last
    /// [`COMMAND_LOG`]): for tests and logs.
    pub fn commands_sent(&self) -> &[(ViewportId, ViewportCommand)] {
        &self.sent
    }

    /// The audience window's viewport id.
    pub fn audience_viewport_id() -> ViewportId {
        ViewportId::from_hash_of("noteliner-presentation")
    }

    /// The speaker window's viewport id.
    pub fn speaker_viewport_id() -> ViewportId {
        ViewportId::from_hash_of("noteliner-speaker-view")
    }

    /// Draws the windows for this frame, from the deck as it is now.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        deck: &Deck,
        vars: &HashMap<String, String>,
        images: &dyn ImageSource,
    ) -> Vec<PresenterAction> {
        let mut out = Vec::new();
        let now = ctx.input(|i| i.time);
        if !self.started {
            self.started = true;
            self.embedded = ctx.embed_viewports();
            self.opens_on = self
                .display
                .filter(|i| self.can_move() && self.displays.iter().any(|d| d.index == *i));
            self.display = self.opens_on;
            self.fullscreen = true;
            // A new window takes the keyboard; so does the panel.
            self.front = self.embedded;
            if let Some(s) = &mut self.speaker {
                s.timer = Some(Timer::started(now));
            }
        }
        if std::mem::take(&mut self.front) {
            if self.embedded {
                self.keyboard = true;
                ctx.memory_mut(|m| {
                    if let Some(id) = m.focused() {
                        m.surrender_focus(id);
                    }
                });
            } else {
                self.send(ctx, Self::audience_viewport_id(), ViewportCommand::Focus);
            }
        }
        let total = deck.slides.len();
        let before = self.index;
        self.index = self.index.clamp(1, total.max(1));

        if self.embedded && ctx.input(|i| i.pointer.any_pressed()) {
            // A click on a panel gives it the keyboard; one elsewhere takes it.
            let at = ctx.input(|i| i.pointer.interact_pos());
            let speaker = self.speaker_view_open();
            self.keyboard = at.is_some_and(|p| {
                embedded_audience(ctx).contains(p) || (speaker && embedded_speaker(ctx).contains(p))
            });
        }
        let mut navs = self.audience_window(ctx, deck, vars, images, now);
        if self.speaker_view_open() {
            navs.extend(self.speaker_window(ctx, deck, vars, images, now));
        }
        if !self.can_move() {
            navs.retain(|n| *n != Nav::NextDisplay);
        }

        for nav in navs {
            if nav == Nav::Exit {
                self.exit();
                out.push(PresenterAction::Exit);
                return out;
            }
            if nav == Nav::NextDisplay {
                if let Some(i) = self.next_display(ctx) {
                    out.push(PresenterAction::DisplayChosen(i));
                }
                continue;
            }
            self.apply(ctx, nav, total, now);
        }
        if self.index != before {
            out.push(PresenterAction::Changed(self.index));
        }
        if self
            .speaker
            .as_ref()
            .and_then(|s| s.timer)
            .is_some_and(|t| t.running())
        {
            // The timer and clock tick.
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
        out
    }

    /// Applies one navigation step (pure apart from swap's viewport commands).
    pub fn apply(&mut self, ctx: &egui::Context, nav: Nav, total: usize, now: f64) {
        match nav {
            Nav::Next if total > 0 => self.index = (self.index + 1).min(total),
            Nav::Previous if total > 0 => self.index = self.index.saturating_sub(1).max(1),
            Nav::First if total > 0 => self.index = 1,
            Nav::Last if total > 0 => self.index = total,
            Nav::ToggleNotes => self.notes = !self.notes,
            Nav::ToggleTimer => {
                if let Some(t) = self.speaker.as_mut().and_then(|s| s.timer.as_mut()) {
                    t.toggle(now);
                }
            }
            Nav::ResetTimer => {
                if let Some(t) = self.speaker.as_mut().and_then(|s| s.timer.as_mut()) {
                    t.reset(now);
                }
            }
            Nav::SwapDisplays => self.swap_displays(ctx),
            Nav::ToggleFullscreen => {
                // Back to full screen where the window is now: it may have
                // been dragged to another display.
                self.fullscreen = !self.fullscreen;
                let on = self.fullscreen;
                self.send(
                    ctx,
                    Self::audience_viewport_id(),
                    ViewportCommand::Fullscreen(on),
                );
            }
            Nav::NextDisplay => {
                self.next_display(ctx);
            }
            Nav::Exit => self.exit(),
            _ => {}
        }
    }

    /// Moves the full-screen audience window to the speaker window's display
    /// and the speaker window to where the audience window was.
    fn swap_displays(&mut self, ctx: &egui::Context) {
        let Some(speaker) = self.speaker.as_ref() else {
            return;
        };
        let (Some(audience), Some(other)) = (self.outer, speaker.outer) else {
            return; // Positions unknown (e.g. Wayland): nothing to swap to.
        };
        let id = Self::audience_viewport_id();
        self.send(ctx, id, ViewportCommand::Fullscreen(false));
        self.send(ctx, id, ViewportCommand::OuterPosition(other.min));
        self.send(ctx, id, ViewportCommand::Fullscreen(true));
        self.fullscreen = true;
        // Which display that is isn't known: D starts from the host's again.
        self.display = None;
        self.send(
            ctx,
            Self::speaker_viewport_id(),
            ViewportCommand::OuterPosition(audience.min),
        );
    }

    /// Stops presenting. The windows close because they are no longer shown.
    fn exit(&mut self) {
        if let Some(s) = &mut self.speaker {
            s.open = false;
        }
    }

    fn send(&mut self, ctx: &egui::Context, id: ViewportId, cmd: ViewportCommand) {
        ctx.send_viewport_cmd_to(id, cmd.clone());
        self.sent.push((id, cmd));
        if self.sent.len() > COMMAND_LOG {
            self.sent.remove(0);
        }
    }

    /// The audience window for this frame; returns the steps taken in it.
    fn audience_window(
        &mut self,
        ctx: &egui::Context,
        deck: &Deck,
        vars: &HashMap<String, String>,
        images: &dyn ImageSource,
        now: f64,
    ) -> Vec<Nav> {
        let mut builder = self
            .window
            .clone()
            .with_title(self.title.clone())
            .with_inner_size(AUDIENCE_SIZE)
            .with_min_inner_size([320.0, 180.0])
            .with_fullscreen(true);
        if let Some(i) = self.opens_on {
            builder = builder.with_monitor(i);
        }
        let view = Audience {
            index: self.index,
            notes: self.notes,
            can_move: self.can_move(),
            last_move: self.last_move,
            now,
        };
        if self.embedded {
            let panel = embedded_audience(ctx);
            let keys = self.keyboard;
            let (navs, last_move) = egui::Area::new(Id::unique("noteliner-presenter"))
                .order(Order::Foreground)
                .fixed_pos(panel.min)
                .show(ctx, |ui| {
                    let (rect, _) = ui.allocate_exact_size(panel.size(), Sense::hover());
                    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                        view.show(ui, rect, deck, vars, images, keys, true)
                    })
                    .inner
                })
                .inner;
            self.last_move = last_move;
            return navs;
        }
        let id = Self::audience_viewport_id();
        let (mut navs, last_move, outer, closed) =
            ctx.show_viewport_immediate(id, builder, |ui, class| {
                let rect = ui.max_rect();
                let (navs, last_move) = view.show(ui, rect, deck, vars, images, true, false);
                let (outer, closed) = if class == ViewportClass::Immediate {
                    ui.input(|i| (i.viewport().outer_rect, i.viewport().close_requested()))
                } else {
                    (None, false)
                };
                (navs, last_move, outer, closed)
            });
        self.last_move = last_move;
        if outer.is_some() {
            self.outer = outer;
        }
        if closed {
            // Closing the audience window stops presenting.
            navs.push(Nav::Exit);
        }
        navs
    }

    /// The speaker window for this frame; returns the steps taken in it.
    fn speaker_window(
        &mut self,
        ctx: &egui::Context,
        deck: &Deck,
        vars: &HashMap<String, String>,
        images: &dyn ImageSource,
        now: f64,
    ) -> Vec<Nav> {
        let id = Self::speaker_viewport_id();
        let builder = self
            .window
            .clone()
            .with_title("Speaker View")
            .with_inner_size(SPEAKER_SIZE)
            .with_min_inner_size([480.0, 320.0]);
        let index = self.index;
        let timer = self.timer();
        let bar = SpeakerBar {
            // Swapping needs window positions, which Wayland doesn't report.
            swap: self.outer.is_some() || self.embedded,
            next_display: self.can_move(),
        };
        let notes = self
            .speaker
            .as_ref()
            .map(|s| s.notes.clone())
            .unwrap_or_default();
        // Embedded, the keys are the host's unless a panel has the keyboard.
        let keys = !self.embedded || self.keyboard;
        let draw = |ui: &mut Ui| {
            let mut navs = if keys {
                read_keys(ui.ctx(), true)
            } else {
                Vec::new()
            };
            let mut notes = notes.lock().unwrap_or_else(|e| e.into_inner());
            speaker_ui(
                ui, deck, vars, images, index, timer, now, bar, &mut notes, &mut navs,
            );
            navs
        };
        let (navs, outer, closed) = if self.embedded {
            // No second window (tests, or a backend without multiple viewports): the speaker
            // view as a panel, bottom right.
            let panel = embedded_speaker(ctx);
            let navs = egui::Area::new(Id::unique("noteliner-speaker-embedded"))
                .order(Order::Tooltip)
                .fixed_pos(panel.min)
                .show(ctx, |ui| {
                    let (rect, _) = ui.allocate_exact_size(panel.size(), Sense::hover());
                    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), draw)
                        .inner
                })
                .inner;
            (navs, None, false)
        } else {
            ctx.show_viewport_immediate(id, builder, |ui, class| {
                let navs = draw(ui);
                let (outer, closed) = if class == ViewportClass::Immediate {
                    ui.input(|i| (i.viewport().outer_rect, i.viewport().close_requested()))
                } else {
                    (None, false)
                };
                (navs, outer, closed)
            })
        };
        if let Some(s) = &mut self.speaker {
            if outer.is_some() {
                s.outer = outer;
            }
            if closed {
                // Closing the speaker window keeps presenting.
                s.open = false;
            }
        }
        navs
    }
}

/// The steps pressed this frame in the current viewport (keys consumed).
/// `speaker` adds the speaker view's own keys (timer, swap).
fn read_keys(ctx: &egui::Context, speaker: bool) -> Vec<Nav> {
    ctx.input_mut(|i| {
        let mut out = Vec::new();
        let mut take = |keys: &[Key], nav: Nav| {
            // Consume every listed key pressed this frame, not just the first.
            let n = keys
                .iter()
                .filter(|k| i.consume_key(Modifiers::NONE, **k))
                .count();
            out.extend(std::iter::repeat_n(nav, n.min(1)));
        };
        take(&NEXT, Nav::Next);
        take(&PREVIOUS, Nav::Previous);
        take(&[Key::Home], Nav::First);
        take(&[Key::End], Nav::Last);
        take(&[Key::S], Nav::ToggleNotes);
        if speaker {
            take(&[Key::T], Nav::ToggleTimer);
            take(&[Key::R], Nav::ResetTimer);
            take(&[Key::X], Nav::SwapDisplays);
        }
        take(&[Key::F11], Nav::ToggleFullscreen);
        take(&[Key::D], Nav::NextDisplay);
        take(&[Key::Escape], Nav::Exit);
        out
    })
}

/// Where the audience panel goes when viewports are embedded: top right.
fn embedded_audience(ctx: &egui::Context) -> Rect {
    let screen = ctx.content_rect();
    let size = egui::Vec2::from(EMBEDDED_AUDIENCE).min(screen.size() * 0.45);
    Rect::from_min_size(
        pos2(screen.right() - size.x - 16.0, screen.top() + 56.0),
        size,
    )
}

/// Where the speaker panel goes when viewports are embedded: bottom right.
fn embedded_speaker(ctx: &egui::Context) -> Rect {
    let screen = ctx.content_rect();
    let size = egui::Vec2::from(SPEAKER_SIZE).min(screen.size() * 0.9);
    Rect::from_min_size(screen.right_bottom() - size - vec2(16.0, 16.0), size)
}

/// What happened on the audience view this frame.
struct Shown {
    /// A click on the slide, or a button of the controls.
    navs: Vec<Nav>,
    /// The pointer is on the controls.
    over_controls: bool,
}

/// What the audience view draws from, for one frame.
#[derive(Clone, Copy)]
struct Audience {
    index: usize,
    notes: bool,
    can_move: bool,
    last_move: Option<f64>,
    now: f64,
}

impl Audience {
    /// The view in `rect`, with its keys (when `keys`), its controls and the
    /// hidden pointer. `panel`: `rect` is part of a window, so only the
    /// pointer over it counts. Returns the steps taken and when the mouse
    /// last moved.
    #[allow(clippy::too_many_arguments)]
    fn show(
        self,
        ui: &mut Ui,
        rect: Rect,
        deck: &Deck,
        vars: &HashMap<String, String>,
        images: &dyn ImageSource,
        keys: bool,
        panel: bool,
    ) -> (Vec<Nav>, Option<f64>) {
        let now = self.now;
        let mut navs = if keys {
            read_keys(ui.ctx(), false)
        } else {
            Vec::new()
        };
        let over = !panel
            || ui
                .input(|i| i.pointer.hover_pos())
                .is_some_and(|p| rect.contains(p));
        let moved = over
            && ui.input(|i| {
                i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::PointerMoved(_) | egui::Event::MouseMoved(_)))
            });
        let mut last_move = if moved { Some(now) } else { self.last_move };
        let controls = last_move.is_some_and(|t| now - t < CONTROLS_SECONDS);
        let shown = audience(
            ui,
            rect,
            deck,
            vars,
            images,
            self.index,
            self.notes,
            controls.then_some(self.can_move),
        );
        navs.extend(shown.navs);
        if shown.over_controls {
            // Resting on the bar keeps it.
            last_move = Some(now);
        }
        if let Some(t) = last_move.filter(|_| controls) {
            // Wake up to hide the bar.
            let left = (CONTROLS_SECONDS - (now - t)).max(0.0) + 0.05;
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(left));
        } else if over {
            ui.ctx().set_cursor_icon(egui::CursorIcon::None);
        }
        (navs, last_move)
    }
}

/// The audience view in `rect`. `controls` draws the bar of buttons at the
/// bottom, with a Next display button when it holds `true`.
#[allow(clippy::too_many_arguments)]
fn audience(
    ui: &mut Ui,
    rect: Rect,
    deck: &Deck,
    vars: &HashMap<String, String>,
    images: &dyn ImageSource,
    index: usize,
    notes: bool,
    controls: Option<bool>,
) -> Shown {
    let total = deck.slides.len();
    let resp = ui.allocate_rect(rect, Sense::click());
    let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(rect));
    ui.set_clip_rect(rect);
    ui.painter().rect_filled(rect, 0.0, Color32::BLACK);
    match deck.slide(index) {
        Some(slide) => {
            let view = SlideView::new(slide, &deck.config)
                .total(total)
                .vars(vars)
                .images(images);
            let notes_h = if notes && !slide.notes.is_empty() {
                rect.height() * 0.22
            } else {
                0.0
            };
            let area = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - notes_h));
            view.paint(ui, fit(area, view.aspect()));
            if notes_h > 0.0 {
                notes_panel(
                    ui,
                    Rect::from_min_max(pos2(rect.left(), area.bottom()), rect.max),
                    &slide.notes,
                );
            }
        }
        None => {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "No slides",
                FontId::proportional((rect.height() / 30.0).clamp(14.0, 24.0)),
                Color32::from_gray(160),
            );
        }
    }
    // The counter grows with the screen, so it stays legible on a projector.
    let counter = (rect.height() / 50.0).clamp(14.0, 40.0);
    ui.painter().text(
        rect.right_bottom() - vec2(counter * 1.2, counter),
        Align2::RIGHT_BOTTOM,
        format!("{} / {}", index.min(total), total),
        FontId::proportional(counter),
        Color32::from_white_alpha(110),
    );
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            true,
            format!("Slide {} of {total}", index.min(total)),
        )
    });
    // Drawn after the slide's own response, so a click on a button
    // is the button's and doesn't also move to the next slide.
    let mut shown = Shown {
        navs: Vec::new(),
        over_controls: false,
    };
    if let Some(displays) = controls {
        shown = controls_bar(ui, rect, index.min(total), total, displays);
    }
    if resp.clicked() {
        shown.navs.push(Nav::Next);
    }
    shown
}

/// The audience view's controls: previous, the slide number, next, Exit and
/// (with `displays`) Next display, in a bar at the bottom centre of `screen`.
fn controls_bar(ui: &mut Ui, screen: Rect, index: usize, total: usize, displays: bool) -> Shown {
    const HEIGHT: f32 = 40.0;
    const BUTTON: f32 = 40.0;
    const COUNTER: f32 = 84.0;
    const EXIT: f32 = 84.0;
    let display_w = if displays { BUTTON } else { 0.0 };
    let width = BUTTON * 2.0 + COUNTER + EXIT + 9.0 + display_w;
    let bar = Rect::from_center_size(
        pos2(screen.center().x, screen.bottom() - HEIGHT * 0.5 - 24.0),
        vec2(width, HEIGHT),
    );
    let ink = Color32::from_gray(235);
    let painter = ui.painter().clone();
    painter.rect(
        bar,
        8.0,
        Color32::from_black_alpha(215),
        egui::Stroke::new(1.0, Color32::from_white_alpha(40)),
        egui::StrokeKind::Inside,
    );
    let mut navs = Vec::new();
    let button = |ui: &mut Ui, rect: Rect, label: &str, enabled: bool| {
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(
            rect,
            Id::unique(("noteliner-presenter-control", label)),
            sense,
        );
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
        if enabled && resp.hovered() {
            ui.painter()
                .rect_filled(rect.shrink(3.0), 6.0, Color32::from_white_alpha(36));
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    };
    let dim = |on: bool| if on { ink } else { ink.gamma_multiply(0.35) };

    let mut x = bar.left();
    let mut cell = |w: f32| {
        let r = Rect::from_min_size(pos2(x, bar.top()), vec2(w, HEIGHT));
        x += w;
        r
    };
    let previous = cell(BUTTON);
    let counter = cell(COUNTER);
    let next = cell(BUTTON);
    let divider = cell(9.0);
    let display = cell(display_w);
    let exit = cell(EXIT);

    let can_back = index > 1;
    let can_next = index < total;
    if button(ui, previous, "Previous slide", can_back) {
        navs.push(Nav::Previous);
    }
    if button(ui, next, "Next slide", can_next) {
        navs.push(Nav::Next);
    }
    if button(ui, exit, "Stop presenting", true) {
        navs.push(Nav::Exit);
    }
    if displays {
        if button(ui, display, "Next display (D)", true) {
            navs.push(Nav::NextDisplay);
        }
        painter.text(
            display.center(),
            Align2::CENTER_CENTER,
            laankit_egui::icons::DISPLAY,
            laankit_egui::icons::font(14.0),
            ink,
        );
    }
    let icon = laankit_egui::icons::font(14.0);
    painter.text(
        previous.center(),
        Align2::CENTER_CENTER,
        laankit_egui::icons::CHEVRON_LEFT,
        icon.clone(),
        dim(can_back),
    );
    painter.text(
        counter.center(),
        Align2::CENTER_CENTER,
        format!("{index} / {total}"),
        FontId::proportional(15.0),
        ink,
    );
    painter.text(
        next.center(),
        Align2::CENTER_CENTER,
        laankit_egui::icons::CHEVRON_RIGHT,
        icon.clone(),
        dim(can_next),
    );
    painter.vline(
        divider.center().x,
        bar.y_range().shrink(9.0),
        egui::Stroke::new(1.0, Color32::from_white_alpha(50)),
    );
    painter.text(
        pos2(exit.left() + 14.0, exit.center().y),
        Align2::LEFT_CENTER,
        laankit_egui::icons::XMARK,
        icon,
        ink,
    );
    painter.text(
        pos2(exit.left() + 34.0, exit.center().y),
        Align2::LEFT_CENTER,
        "Exit",
        FontId::proportional(15.0),
        ink,
    );
    let over_controls = ui
        .input(|i| i.pointer.hover_pos())
        .is_some_and(|p| bar.contains(p));
    Shown {
        navs,
        over_controls,
    }
}

/// The largest rect of `aspect` (height / width) centred in `area`.
fn fit(area: Rect, aspect: f32) -> Rect {
    let width = area.width().min(area.height() / aspect);
    Rect::from_center_size(area.center(), vec2(width, width * aspect))
}

/// Which of the speaker view's optional buttons show.
#[derive(Clone, Copy)]
struct SpeakerBar {
    swap: bool,
    next_display: bool,
}

/// The speaker view: current and next slide, notes, timer and clock.
#[allow(clippy::too_many_arguments)]
fn speaker_ui(
    ui: &mut Ui,
    deck: &Deck,
    vars: &HashMap<String, String>,
    images: &dyn ImageSource,
    index: usize,
    timer: Option<Timer>,
    now: f64,
    bar_buttons: SpeakerBar,
    notes: &mut laankit_richtext::RichView,
    navs: &mut Vec<Nav>,
) {
    let total = deck.slides.len();
    let p = laankit_egui::theme::palette(ui.ctx());
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0.0, p.bg_base);
    let pad = 16.0;
    let inner = rect.shrink(pad);
    let bar_h = 44.0;

    // Top bar: counter, timer and its buttons, clock, swap, exit.
    let bar = Rect::from_min_size(inner.min, vec2(inner.width(), bar_h));
    ui.scope_builder(egui::UiBuilder::new().max_rect(bar), |ui| {
        ui.horizontal_centered(|ui| {
            ui.label(
                RichText::new(format!("Slide {} / {total}", index.min(total)))
                    .size(20.0)
                    .color(p.text_primary),
            );
            ui.add_space(24.0);
            if let Some(t) = timer {
                ui.label(RichText::new(t.format(now)).size(26.0).monospace().color(
                    if t.running() {
                        p.text_primary
                    } else {
                        p.text_muted
                    },
                ))
                .on_hover_text("Elapsed time");
                let label = if t.running() {
                    "Pause (T)"
                } else {
                    "Resume (T)"
                };
                if ui.button(label).clicked() {
                    navs.push(Nav::ToggleTimer);
                }
                if ui.button("Reset (R)").clicked() {
                    navs.push(Nav::ResetTimer);
                }
            }
            ui.add_space(24.0);
            ui.label(
                RichText::new(chrono::Local::now().format("%H:%M").to_string())
                    .size(20.0)
                    .color(p.text_secondary),
            )
            .on_hover_text("Clock");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("End (Esc)").clicked() {
                    navs.push(Nav::Exit);
                }
                if bar_buttons.swap && ui.button("Swap displays (X)").clicked() {
                    navs.push(Nav::SwapDisplays);
                }
                if bar_buttons.next_display && ui.button("Next display (D)").clicked() {
                    navs.push(Nav::NextDisplay);
                }
                if ui.button("Next ▶").clicked() {
                    navs.push(Nav::Next);
                }
                if ui.button("◀ Previous").clicked() {
                    navs.push(Nav::Previous);
                }
            });
        });
    });

    // Current slide (left, large), next slide and notes (right).
    let body = Rect::from_min_max(pos2(inner.left(), bar.bottom() + pad), inner.max);
    let split = body.left() + body.width() * 0.6;
    let left = Rect::from_min_max(body.min, pos2(split - pad / 2.0, body.bottom()));
    let right = Rect::from_min_max(pos2(split + pad / 2.0, body.top()), body.max);
    let current = deck.slide(index);
    match current {
        Some(slide) => {
            let view = SlideView::new(slide, &deck.config)
                .total(total)
                .vars(vars)
                .images(images);
            let at = fit(left, view.aspect());
            let r = Rect::from_min_size(left.min, at.size());
            view.paint(ui, r);
            let resp = ui.interact(r, ui.scope_id().with("speaker-current"), Sense::hover());
            resp.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Image,
                    true,
                    format!("Current slide {}", index.min(total)),
                )
            });
        }
        None => {
            ui.painter().text(
                left.center(),
                Align2::CENTER_CENTER,
                "No slides",
                FontId::proportional(20.0),
                p.text_muted,
            );
        }
    }

    // Next slide: a third of the right column's height at most.
    let caption = 22.0;
    let next_area = Rect::from_min_max(
        pos2(right.left(), right.top() + caption),
        pos2(right.right(), right.top() + caption + right.height() * 0.4),
    );
    ui.painter().text(
        right.left_top(),
        Align2::LEFT_TOP,
        "NEXT",
        FontId::proportional(13.0),
        p.text_muted,
    );
    let next = deck.slide(index + 1);
    let next_bottom = match next {
        Some(slide) => {
            let view = SlideView::new(slide, &deck.config)
                .total(total)
                .vars(vars)
                .images(images);
            let at = fit(next_area, view.aspect());
            let r = Rect::from_min_size(next_area.min, at.size());
            view.paint(ui, r);
            let resp = ui.interact(r, ui.scope_id().with("speaker-next"), Sense::hover());
            resp.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Image,
                    true,
                    format!("Next slide {}", slide.index),
                )
            });
            r.bottom()
        }
        None => {
            let r = Rect::from_min_size(next_area.min, vec2(next_area.width(), 28.0));
            ui.put(
                r,
                egui::Label::new(
                    RichText::new("End of presentation")
                        .size(16.0)
                        .color(p.text_muted),
                ),
            );
            r.bottom()
        }
    };

    // Notes for the current slide.
    let notes_rect = Rect::from_min_max(pos2(right.left(), next_bottom + pad), right.max);
    ui.painter().text(
        notes_rect.left_top(),
        Align2::LEFT_TOP,
        "NOTES",
        FontId::proportional(13.0),
        p.text_muted,
    );
    let notes_body = Rect::from_min_max(notes_rect.min + vec2(0.0, caption), notes_rect.max);
    ui.scope_builder(egui::UiBuilder::new().max_rect(notes_body), |ui| {
        notes_view(ui, current, notes);
    });
}

/// The current slide's notes as rich text, or a muted "No notes".
fn notes_view(ui: &mut Ui, slide: Option<&Slide>, view: &mut laankit_richtext::RichView) {
    let p = laankit_egui::theme::palette(ui.ctx());
    let notes = slide.map(|s| s.notes.trim()).unwrap_or_default();
    if notes.is_empty() {
        ui.label(RichText::new("No notes for this slide.").color(p.text_muted));
        return;
    }
    let doc = notes_document(ui, notes);
    let mut style = laankit_richtext::RichStyle::from_ctx(ui.ctx());
    style.size = 18.0;
    let _ = view.show(ui, &doc, &style, &mut laankit_richtext::WebResolver);
}

/// Notes Markdown → a rich-text document (math included), cached per text.
fn notes_document(ui: &Ui, notes: &str) -> std::sync::Arc<laankit_richtext::Document> {
    type Cache =
        egui::cache::FrameCache<std::sync::Arc<laankit_richtext::Document>, NotesToDocument>;
    ui.ctx()
        .memory_mut(|m| m.caches.cache::<Cache>().get(notes).clone())
}

#[derive(Default)]
struct NotesToDocument;

impl egui::cache::ComputerMut<&str, std::sync::Arc<laankit_richtext::Document>>
    for NotesToDocument
{
    fn compute(&mut self, notes: &str) -> std::sync::Arc<laankit_richtext::Document> {
        let blocks = crate::render::markdown_blocks(notes);
        std::sync::Arc::new(laankit_richtext::Document {
            blocks,
            anchors: HashMap::new(),
        })
    }
}

fn notes_panel(ui: &mut Ui, rect: Rect, notes: &str) {
    ui.painter().rect_filled(rect, 0.0, Color32::from_gray(24));
    let inner = rect.shrink2(vec2(32.0, 16.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.label(
            RichText::new(notes)
                .size(18.0)
                .color(Color32::from_gray(200)),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_pauses_resumes_and_resets() {
        let mut t = Timer::started(10.0);
        assert_eq!(t.elapsed(70.0), 60.0);
        assert_eq!(t.format(70.0), "1:00");
        t.toggle(70.0);
        assert!(!t.running());
        assert_eq!(t.elapsed(1000.0), 60.0, "paused");
        t.toggle(1000.0);
        assert_eq!(t.elapsed(1005.0), 65.0);
        t.reset(1005.0);
        assert_eq!(t.elapsed(1010.0), 5.0);
        assert!(t.running());
        assert_eq!(Timer::started(0.0).format(3725.0), "1:02:05");
    }

    /// Swapping moves the audience window to the speaker window's place (full screen there) and
    /// the speaker window to the audience window's. The host's window is never sent a command.
    #[test]
    fn swap_displays_leaves_the_hosts_window_alone() {
        let ctx = egui::Context::default();
        let audience_at = Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1080.0));
        let speaker_at = Rect::from_min_size(pos2(1920.0, 100.0), vec2(1000.0, 640.0));
        let mut p = Presenter::new(1).with_speaker_view(true);
        p.outer = Some(audience_at);
        p.speaker.as_mut().unwrap().outer = Some(speaker_at);
        p.apply(&ctx, Nav::SwapDisplays, 3, 0.0);
        p.apply(&ctx, Nav::ToggleFullscreen, 3, 0.0);
        p.apply(&ctx, Nav::Exit, 3, 0.0);
        let audience = Presenter::audience_viewport_id();
        let speaker = Presenter::speaker_viewport_id();
        assert_eq!(
            p.commands_sent(),
            [
                (audience, ViewportCommand::Fullscreen(false)),
                (audience, ViewportCommand::OuterPosition(speaker_at.min)),
                (audience, ViewportCommand::Fullscreen(true)),
                (speaker, ViewportCommand::OuterPosition(audience_at.min)),
                // F11: an ordinary window. Exit sends nothing.
                (audience, ViewportCommand::Fullscreen(false)),
            ]
        );
        assert!(p
            .commands_sent()
            .iter()
            .all(|(id, _)| *id != ViewportId::ROOT));
        assert!(!p.fullscreen());
        assert!(!p.speaker_view_open());
    }

    #[test]
    fn the_next_display_starts_from_the_hosts() {
        let ctx = egui::Context::default();
        let display = |index: usize, current: bool| Display {
            index,
            name: None,
            size: [1920, 1080],
            current,
        };
        let mut p = Presenter::new(1);
        // One display: nowhere to move to.
        p.set_displays(vec![display(0, true)]);
        assert_eq!(p.next_display(&ctx), None);
        p.set_displays(vec![display(0, true), display(1, false)]);
        assert_eq!(p.next_display(&ctx), Some(1));
        assert_eq!(p.next_display(&ctx), Some(0));
        let audience = Presenter::audience_viewport_id();
        assert_eq!(
            p.commands_sent(),
            [
                (audience, ViewportCommand::SetMonitor(1)),
                (audience, ViewportCommand::SetMonitor(0)),
            ]
        );
    }

    #[test]
    fn swap_needs_known_positions() {
        let ctx = egui::Context::default();
        let mut p = Presenter::new(1).with_speaker_view(true);
        p.apply(&ctx, Nav::SwapDisplays, 3, 0.0);
        assert!(
            p.commands_sent().is_empty(),
            "positions unknown (e.g. Wayland): no-op"
        );
    }

    #[test]
    fn steps_clamp_to_the_deck() {
        let ctx = egui::Context::default();
        let mut p = Presenter::new(2).with_speaker_view(true);
        p.apply(&ctx, Nav::Next, 3, 0.0);
        p.apply(&ctx, Nav::Next, 3, 0.0);
        assert_eq!(p.index(), 3);
        p.apply(&ctx, Nav::First, 3, 0.0);
        p.apply(&ctx, Nav::Previous, 3, 0.0);
        assert_eq!(p.index(), 1);
        p.apply(&ctx, Nav::Last, 3, 0.0);
        assert_eq!(p.index(), 3);
        p.apply(&ctx, Nav::ToggleNotes, 3, 0.0);
        assert!(p.notes_visible());
    }
}
