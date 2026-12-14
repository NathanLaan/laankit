//! The drawing canvas: the grid, the diagram, pan and zoom, and the tools
//! that edit it.
//!
//! | Input                                   | Does                                     |
//! |-----------------------------------------|------------------------------------------|
//! | Wheel / trackpad scroll                 | Pans                                     |
//! | Middle drag, or Space + drag            | Pans                                     |
//! | Ctrl + wheel, pinch                     | Zooms about the pointer                  |
//! | Ctrl+Shift + wheel, Alt + wheel (`WheelZoom::CtrlShift`) | Zoom about the pointer, in Ctrl + wheel's place |
//! | Ctrl+= / Ctrl+- / Ctrl+0 (commands)     | Zooms about the centre                   |
//! | Shape tool: drag, or click              | Creates a shape (click: default size)    |
//! | Select: click, Shift+click              | Selects, toggles                         |
//! | Select: drag a shape / handle / empty   | Moves / resizes / box-selects            |
//! | Select: drag a handle of several shapes | Resizes them all, each where it is       |
//! | Select: double-click a shape            | Edits its label                          |
//! | Select: double-click a line or its label| Edits its edge label (Mermaid edges only) |
//! | Line / Arrow: drag                      | Draws a connector (ends glue to shapes)  |
//! | Select: drag a selected line's end      | Re-glues or frees that end               |
//! | Select: drag a right-angle line's middle| Moves its middle segment (double-click: automatic again) |
//! | Right-click                             | Selects what's under it; the context menu |
//! | Copy / Cut / Paste (egui's events)      | Handled by the app (`App::clipboard_events`) |
//! | Alt while dragging                      | No snapping                              |

mod dimensions;
pub mod grid;
mod label;
pub mod paint;
mod tools;
pub mod view;

use blockliner_core::geometry::Handle;
use blockliner_core::snap::snap_point;
use blockliner_core::style::{
    agreement, common, common_dash, preset_index, Agreement, Common, Dash, DashCommon, Opacity,
    Style, Weight, OPACITIES, PRESETS, WEIGHTS,
};
use blockliner_core::{
    Connector, ConnectorKind, Diagram, End, HAlign, Order, Point, Rect as ModelRect, ShapeKind,
    VAlign,
};
use egui::{CursorIcon, Key, PointerButton, Pos2, Rect, Sense, Ui, Vec2};
use laankit_egui::theme;

use crate::units::Unit;

pub use label::Target as LabelTarget;
pub use tools::Tool;
use tools::{Gesture, Hit, Mods};
use view::View;

/// How close (in screen points) the pointer must be to grab a handle…
const HANDLE_HIT: f32 = 6.0;
/// How far (in screen points) outside two or more selected shapes the box
/// with their shared resize handles is drawn.
pub const GROUP_PAD: f32 = 6.0;
/// …to pick a line…
const LINE_HIT: f32 = 5.0;
/// …and for a line end to glue to an anchor rather than the shape's body.
const ANCHOR_HIT: f32 = 8.0;

fn pt(p: Pos2) -> Point {
    Point::new(p.x, p.y)
}

fn pos(x: f32, y: f32) -> Pos2 {
    egui::pos2(x, y)
}

/// What a frame of the canvas reports back.
#[derive(Default)]
pub struct Output {
    /// A shape or line tool made its shape or line; the app goes back to
    /// Select unless the tool was picked with Shift.
    pub tool_done: bool,
    /// Picked in the right-click menu.
    pub menu: Option<MenuAction>,
}

/// The canvas's right-click menu. Each is also a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuAction {
    EditLabel,
    ChangeShape(ShapeKind),
    AddArrowheads,
    RemoveArrowheads,
    Cut,
    Copy,
    Paste,
    RouteElbow,
    RouteStraight,
    Fill(Swatch),
    /// The fill's opacity (`None`: the default, 100 %).
    FillOpacity(Option<Opacity>),
    Stroke(Swatch),
    /// Solid (`None`), Dashed or Dotted.
    StrokeStyle(Option<Dash>),
    /// A weight (`None`: the default, 1px).
    StrokeWeight(Option<Weight>),
    /// Bold (`true`) or Normal.
    TextWeight(bool),
    /// Italic (`true`) or Normal.
    TextStyle(bool),
    ResetStyle,
    /// The selected shapes forward or back in the stacking order.
    Order(Order),
    Delete,
    SelectAll,
    SelectShapes,
    SelectLines,
    SelectText,
}

/// One kind (a shape's, a line's) across a selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Agreed<T> {
    /// Nothing to ask.
    None,
    /// They are all this.
    Same(T),
    /// They differ.
    Mixed,
}

impl<T: PartialEq> Agreed<T> {
    fn of(values: impl IntoIterator<Item = T>) -> Self {
        let mut values = values.into_iter();
        let Some(first) = values.next() else {
            return Agreed::None;
        };
        if values.all(|v| v == first) {
            Agreed::Same(first)
        } else {
            Agreed::Mixed
        }
    }
}

/// What [`Canvas::selected_kinds`] reports: the kinds of the selected
/// shapes BlockLiner declares, and of the selected lines.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionKinds {
    pub shape: Agreed<ShapeKind>,
    pub line: Agreed<ConnectorKind>,
    /// The lines' kind and route together, as the line tool that draws
    /// them (Change Line).
    pub line_tool: Agreed<Tool>,
}

impl SelectionKinds {
    /// Whether a selected line has no arrowhead…
    pub fn any_line(&self) -> bool {
        matches!(self.line, Agreed::Mixed | Agreed::Same(ConnectorKind::Line))
    }

    /// …or has one.
    pub fn any_arrow(&self) -> bool {
        matches!(
            self.line,
            Agreed::Mixed | Agreed::Same(ConnectorKind::Arrow)
        )
    }
}

/// What [`Canvas::selected_style`] reports.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionStyle {
    pub fill: Common,
    /// The fills' opacity (`Same(None)`: all the default, 100 %), across
    /// the shapes.
    pub opacity: Agreement<Option<Opacity>>,
    pub stroke: Common,
    /// The stroke's dash, across the same shapes and lines.
    pub dash: DashCommon,
    /// The stroke's weight (`Same(None)`: all the default)…
    pub weight: Agreement<Option<Weight>>,
    /// …and the labels' Bold and Italic.
    pub bold: Agreement<bool>,
    pub italic: Agreement<bool>,
    /// Where the selected shapes' labels sit, across and down. Lines'
    /// labels are always on their midpoints, so they don't count.
    pub halign: Agreement<HAlign>,
    pub valign: Agreement<VAlign>,
    /// Selected shapes that can take colours…
    pub shapes: usize,
    /// …selected lines (a stroke only)…
    pub lines: usize,
    /// …and selected shapes declared in kept statements (which can't).
    pub external: Vec<String>,
}

/// A colour choice for the selected shapes' fill or stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swatch {
    /// Back to the theme's colour.
    Default,
    /// One of `blockliner_core::style::PRESETS`.
    Preset(usize),
    /// Ask for a hex value.
    Custom,
}

/// The modifier that makes the wheel zoom the canvas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WheelZoom {
    /// Ctrl + wheel zooms and Shift + wheel pans sideways.
    #[default]
    Ctrl,
    /// Ctrl+Shift + wheel and Alt + wheel zoom, and Shift + wheel pans
    /// sideways. Ctrl + wheel alone is left to the app (NoteLiner zooms its
    /// interface with it).
    CtrlShift,
}

pub struct Canvas {
    pub view: View,
    /// Which modifier makes the wheel zoom.
    pub wheel_zoom: WheelZoom,
    pub show_grid: bool,
    pub show_dimensions: bool,
    /// What one grid mark measures, for the dimension lines.
    pub unit: Unit,
    /// The pointer in model coordinates, while it is over the canvas.
    pub pointer: Option<Pos2>,
    /// Selected shape ids, in the order they were selected.
    pub selection: Vec<String>,
    /// Selected connectors, by index.
    pub lines: Vec<usize>,
    gesture: Gesture,
    hover: Option<Hit>,
    /// Where a line end being drawn or dragged would glue (anchor hints).
    target: Option<End>,
    label: Option<label::LabelEdit>,
    /// Each edge label's patch, as of this frame (see `edge_labels`).
    labels: Vec<(usize, ModelRect)>,
    /// Last frame's rectangle, for zooming about the centre from the keyboard.
    rect: Rect,
}

impl Canvas {
    pub fn new(show_grid: bool, show_dimensions: bool, unit: Unit) -> Self {
        Self {
            view: View::default(),
            wheel_zoom: WheelZoom::default(),
            show_grid,
            show_dimensions,
            unit,
            pointer: None,
            selection: Vec::new(),
            lines: Vec::new(),
            gesture: Gesture::Idle,
            hover: None,
            target: None,
            label: None,
            labels: Vec::new(),
            rect: Rect::ZERO,
        }
    }

    /// Whether a selected shape can take a fill: one BlockLiner declares
    /// (an external shape's `style` line isn't its to write).
    pub fn fillable(&self, d: &Diagram) -> bool {
        self.selection
            .iter()
            .any(|id| d.shape(id).is_some_and(|s| !s.external))
    }

    /// Whether anything selected can take a stroke: such a shape, or a
    /// line.
    pub fn stylable(&self, d: &Diagram) -> bool {
        self.fillable(d) || !self.lines.is_empty()
    }

    /// What the selection's fills (shapes) and strokes (shapes and lines)
    /// have in common, and how many shapes, lines and kept-statement shapes
    /// are selected.
    pub fn selected_style(&self, d: &Diagram) -> SelectionStyle {
        let shapes: Vec<&blockliner_core::Shape> =
            self.selection.iter().filter_map(|id| d.shape(id)).collect();
        let (own, external): (Vec<_>, Vec<_>) = shapes.into_iter().partition(|s| !s.external);
        let lines: Vec<_> = self
            .lines
            .iter()
            .filter_map(|&i| d.connectors.get(i))
            .collect();
        SelectionStyle {
            fill: common(own.iter().map(|s| s.style.fill.as_ref())),
            opacity: agreement(own.iter().map(|s| s.style.opacity())),
            stroke: common(
                own.iter()
                    .map(|s| s.style.stroke.as_ref())
                    .chain(lines.iter().map(|c| c.style.stroke.as_ref())),
            ),
            dash: common_dash(
                own.iter()
                    .map(|s| s.style.dash())
                    .chain(lines.iter().map(|c| c.style.dash())),
            ),
            weight: agreement(
                own.iter()
                    .map(|s| s.style.weight())
                    .chain(lines.iter().map(|c| c.style.weight())),
            ),
            bold: agreement(
                own.iter()
                    .map(|s| s.style.bold())
                    .chain(lines.iter().map(|c| c.style.bold())),
            ),
            italic: agreement(
                own.iter()
                    .map(|s| s.style.italic())
                    .chain(lines.iter().map(|c| c.style.italic())),
            ),
            halign: agreement(own.iter().map(|s| s.align.h)),
            valign: agreement(own.iter().map(|s| s.align.v)),
            shapes: own.len(),
            lines: self.lines.len(),
            external: external.iter().map(|s| s.id.clone()).collect(),
        }
    }

    /// Changes the style of each selected shape BlockLiner declares, and
    /// with `lines` each selected line's too.
    pub fn style_selection(&self, d: &mut Diagram, lines: bool, f: impl Fn(&mut Style)) {
        for id in &self.selection {
            if let Some(s) = d.shape_mut(id).filter(|s| !s.external) {
                f(&mut s.style);
            }
        }
        if lines {
            for &i in &self.lines {
                if let Some(c) = d.connectors.get_mut(i) {
                    f(&mut c.style);
                }
            }
        }
    }

    /// Puts the label of each selected shape BlockLiner declares on this
    /// side (`h`) or at this height (`v`); `None` leaves that way as it is.
    pub fn align_selection(&self, d: &mut Diagram, h: Option<HAlign>, v: Option<VAlign>) {
        for id in &self.selection {
            if let Some(s) = d.shape_mut(id).filter(|s| !s.external) {
                s.align.h = h.unwrap_or(s.align.h);
                s.align.v = v.unwrap_or(s.align.v);
            }
        }
    }

    /// The selected shapes' and lines' kinds, for Change Shape and Change
    /// Line. Kept-statement shapes don't count: they can't change.
    pub fn selected_kinds(&self, d: &Diagram) -> SelectionKinds {
        SelectionKinds {
            shape: Agreed::of(
                self.selection
                    .iter()
                    .filter_map(|id| d.shape(id))
                    .filter(|s| !s.external)
                    .map(|s| s.kind.clone()),
            ),
            line: Agreed::of(
                self.lines
                    .iter()
                    .filter_map(|&i| d.connectors.get(i))
                    .map(|c| c.kind),
            ),
            line_tool: Agreed::of(
                self.lines
                    .iter()
                    .filter_map(|&i| d.connectors.get(i))
                    .map(Tool::for_line),
            ),
        }
    }

    /// Makes each selected shape BlockLiner declares `kind`. A label being
    /// edited is committed first, so the change is an undo step of its own.
    /// `false` if none changed.
    pub fn change_shape(&mut self, d: &mut Diagram, kind: &ShapeKind) -> bool {
        self.commit_label(d);
        d.set_shape_kind(&self.selection, kind) > 0
    }

    /// Moves the selected shapes in the stacking order (selected lines stay
    /// where they are: lines are always in front of shapes). A label being
    /// edited is committed first. `false` if nothing moved.
    pub fn reorder(&mut self, d: &mut Diagram, order: Order) -> bool {
        self.commit_label(d);
        d.reorder(&self.selection, order)
    }

    /// Gives the selected lines an arrowhead (`on`) or takes it away.
    /// `false` if none changed.
    pub fn set_arrowheads(&mut self, d: &mut Diagram, on: bool) -> bool {
        self.commit_label(d);
        let kind = if on {
            ConnectorKind::Arrow
        } else {
            ConnectorKind::Line
        };
        d.set_connector_kind(&self.lines, kind) > 0
    }

    /// Makes the selected lines what the line tool `tool` draws: its
    /// arrowhead and its route, together. A right-angle line keeps its
    /// pinned middle. `false` if none changed.
    pub fn change_line(&mut self, d: &mut Diagram, tool: Tool) -> bool {
        let Some(kind) = tool.connector_kind() else {
            return false;
        };
        self.commit_label(d);
        let kinds = d.set_connector_kind(&self.lines, kind) > 0;
        let routes = self.set_route(d, tool.route().is_elbow());
        kinds || routes
    }

    /// The canvas's top-left corner on screen (model origin at 100 % and no
    /// pan), as of the last frame.
    pub fn origin(&self) -> Pos2 {
        self.rect.min
    }

    /// Forgets the selection, any gesture or label edit and the hover, for a
    /// diagram that was replaced (opened, or reloaded from disk). `view`:
    /// also back to 100 % at the origin.
    pub fn clear(&mut self, view: bool) {
        self.selection.clear();
        self.lines.clear();
        self.gesture = Gesture::Idle;
        self.hover = None;
        self.target = None;
        self.label = None;
        if view {
            self.view = View::default();
        }
    }

    pub fn has_selection(&self) -> bool {
        !self.selection.is_empty() || !self.lines.is_empty()
    }

    /// Why the shape under the pointer, else the one selected shape, isn't
    /// fully editable (see [`paint::limitation`]).
    pub fn limitation(&self, d: &Diagram) -> Option<(&'static str, String)> {
        let hovered = match &self.hover {
            Some(Hit::Shape(id) | Hit::Handle(id, _)) => Some(id),
            _ => None,
        };
        let id = hovered.or(match (self.selection.as_slice(), self.lines.as_slice()) {
            ([id], []) => Some(id),
            _ => None,
        })?;
        paint::limitation(d.shape(id)?)
    }

    pub fn selected_count(&self) -> usize {
        self.selection.len() + self.lines.len()
    }

    /// One [`view::ZOOM_STEPS`] step in (`dir > 0`) or out, about the centre.
    pub fn zoom_step(&mut self, dir: i32) {
        let zoom = self.view.step(dir);
        self.view.zoom_at(self.rect.min, self.rect.center(), zoom);
    }

    /// Back to 100 %, about the centre.
    pub fn zoom_reset(&mut self) {
        self.zoom_to(1.0);
    }

    /// To `zoom` (clamped to the steps' range), about the centre.
    pub fn zoom_to(&mut self, zoom: f32) {
        self.view.zoom_at(self.rect.min, self.rect.center(), zoom);
    }

    /// The part of the diagram on screen, in model coordinates (as of last
    /// frame).
    pub fn visible(&self) -> ModelRect {
        let size = self.rect.size() / self.view.zoom;
        ModelRect::new(self.view.pan.x, self.view.pan.y, size.x, size.y)
    }

    /// Selects exactly these shapes and lines (a paste's).
    pub fn select_only(&mut self, shapes: Vec<String>, lines: Vec<usize>) {
        self.selection = shapes;
        self.lines = lines;
    }

    /// Selects exactly these shapes and lines from outside the canvas (the
    /// Objects list): a label being edited is kept first, and a gesture
    /// under way is dropped. `reveal` is brought into view if it is out of it.
    pub fn select_from_list(
        &mut self,
        d: &mut Diagram,
        shapes: Vec<String>,
        lines: Vec<usize>,
        reveal: Option<ModelRect>,
    ) {
        self.commit_label(d);
        self.gesture = Gesture::Idle;
        self.selection = shapes
            .into_iter()
            .filter(|id| d.shape(id).is_some())
            .collect();
        self.lines = lines
            .into_iter()
            .filter(|i| *i < d.connectors.len())
            .collect();
        if let Some(r) = reveal {
            self.view.reveal(
                self.rect.size(),
                egui::pos2(r.x, r.y),
                egui::pos2(r.x + r.w, r.y + r.h),
            );
        }
    }

    /// Fills the rest of `ui`. `keys`: whether Space may start a pan (no
    /// dialog or text field has the keyboard).
    pub fn show(&mut self, ui: &mut Ui, d: &mut Diagram, tool: Tool, keys: bool) -> Output {
        let p = theme::palette(ui.ctx());
        let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        self.rect = rect;
        self.selection.retain(|id| d.shape(id).is_some());
        self.lines.retain(|&i| i < d.connectors.len());

        let (space, alt, shift) = ui.input(|i| {
            (
                keys && i.key_down(Key::Space),
                i.modifiers.alt,
                i.modifiers.shift,
            )
        });
        let panning = resp.dragged_by(PointerButton::Middle)
            || (space && resp.dragged_by(PointerButton::Primary));
        if panning {
            self.view.pan_by(resp.drag_delta());
        }
        if let Some(hover) = resp.hover_pos() {
            let (mut scroll, mut zoom, ctrl) =
                ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.modifiers.command));
            if self.wheel_zoom == WheelZoom::CtrlShift {
                if alt && scroll != Vec2::ZERO {
                    // As egui turns a Ctrl + wheel into a zoom.
                    let speed = ui.options(|o| o.input_options.scroll_zoom_speed);
                    zoom = (speed * (scroll.x + scroll.y)).exp();
                    scroll = Vec2::ZERO;
                } else if ctrl && !shift && !alt {
                    zoom = 1.0;
                }
            }
            if zoom != 1.0 {
                self.view.zoom_at(rect.min, hover, self.view.zoom * zoom);
            } else if scroll != Vec2::ZERO {
                self.view.pan_by(scroll);
            }
        }
        self.pointer = resp
            .interact_pointer_pos()
            .or(resp.hover_pos())
            .map(|s| self.view.to_model(rect.min, s));

        let mut out = Output::default();
        if !space && !panning {
            let mods = Mods {
                snapping: !alt,
                shift,
            };
            out = self.input(ui, &resp, d, tool, mods);
        } else {
            self.hover = None;
            self.target = None;
        }

        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, p.bg_base);
        if self.show_grid {
            let minor = p.border.gamma_multiply(0.45);
            grid::paint(&painter, rect, self.view, d.grid, minor, p.border);
        }
        let overlays = paint::Overlays {
            selection: &self.selection,
            lines: &self.lines,
            hover: self.hover.as_ref(),
            target: self.target.as_ref(),
            editing: self.editing_shape(),
            editing_line: self.editing_line(),
        };
        paint::diagram(&painter, self.view, rect.min, d, &p, &overlays);
        if self.show_dimensions {
            dimensions::paint(&painter, self.view, rect.min, d, self.unit, p.text_muted);
        }
        match &self.gesture {
            Gesture::Marquee { start, now, .. } => {
                let r = ModelRect::from_corners(*start, *now);
                paint::marquee(&painter, paint::screen_rect(self.view, rect.min, &r), &p);
            }
            // Where the shape will land: snapped, unless Alt is down.
            Gesture::Create { kind, start, now } => {
                let r = if alt {
                    ModelRect::from_corners(*start, *now)
                } else {
                    ModelRect::from_corners(snap_point(*start, d.grid), snap_point(*now, d.grid))
                };
                let r = paint::screen_rect(self.view, rect.min, &r);
                paint::preview(&painter, r, kind, self.view.zoom, &p);
            }
            // The line being drawn, to where it would end if let go now.
            Gesture::Connect {
                kind,
                route,
                from,
                now,
            } => {
                let to = self.target.clone().unwrap_or_else(|| {
                    End::Free(if alt { *now } else { snap_point(*now, d.grid) })
                });
                let line = Connector::new(*kind, from.clone(), to).with_route(*route);
                if let Some(path) = d.connector_path(&line) {
                    let points: Vec<Pos2> = path
                        .iter()
                        .map(|q| self.view.to_screen(rect.min, pos(q.x, q.y)))
                        .collect();
                    paint::line_preview(&painter, &points, *kind, self.view.zoom, &p);
                }
            }
            _ => {}
        }
        self.label_editor(ui, d);
        self.cursor(ui, tool, space, panning);
        out.menu = self.context_menu(&resp, d);
        out
    }

    /// The right-click menu, on what the right-click selected.
    fn context_menu(&self, resp: &egui::Response, d: &Diagram) -> Option<MenuAction> {
        let (straight, elbow) = self.selected_routes(d);
        let (lines, any) = (!self.lines.is_empty(), self.has_selection());
        let (stylable, fillable) = (self.stylable(d), self.fillable(d));
        let style = self.selected_style(d);
        let labelled = self.can_edit_label(d);
        let kinds = self.selected_kinds(d);
        let mut picked = None;
        resp.context_menu(|ui| {
            let mut item = |ui: &mut Ui, text: &str, keys: &str, on: bool, act: MenuAction| {
                if menu_item(ui, text, keys, on) {
                    picked = Some(act);
                    ui.close();
                }
            };
            // A single shape or line; off for a free line.
            if self.selection.len() + self.lines.len() == 1 {
                item(ui, "Edit Label", "Enter", labelled, MenuAction::EditLabel);
                ui.separator();
            }
            if any {
                item(ui, "Cut", "Ctrl+X", true, MenuAction::Cut);
                item(ui, "Copy", "Ctrl+C", true, MenuAction::Copy);
            }
            item(ui, "Paste", "Ctrl+V", true, MenuAction::Paste);
            ui.separator();
            // Change Shape ▸: every kind, the selection's own ticked.
            if fillable {
                ui.menu_button("Change Shape", |ui| {
                    for kind in ShapeKind::CHANGEABLE {
                        let icon = Tool::for_shape(&kind).unwrap_or(Tool::Rect);
                        let active = kinds.shape == Agreed::Same(kind.clone());
                        if crate::glyphs::icon_row(ui, icon, kind.name(), None, active, 210.0)
                            .clicked()
                        {
                            picked = Some(MenuAction::ChangeShape(kind));
                            ui.close();
                        }
                    }
                });
            }
            if stylable {
                for (title, stroke) in [("Fill", false), ("Stroke", true)] {
                    // Lines take only a stroke.
                    if !stroke && !fillable {
                        continue;
                    }
                    ui.menu_button(title, |ui| {
                        let current = if stroke { &style.stroke } else { &style.fill };
                        if let Some(s) = swatches(ui, stroke, current) {
                            picked = Some(if stroke {
                                MenuAction::Stroke(s)
                            } else {
                                MenuAction::Fill(s)
                            });
                            ui.close();
                        }
                    });
                    // Fill Opacity ▸: 100 % … 0 %, the default among them.
                    if !stroke {
                        ui.menu_button("Fill Opacity", |ui| {
                            for opacity in OPACITIES {
                                let active = style.opacity == Agreement::Same(opacity.clone());
                                let name = Opacity::label(opacity.as_ref());
                                let glyph = crate::glyphs::Glyph::Opacity(opacity.clone());
                                if crate::glyphs::icon_row(ui, glyph, &name, None, active, 190.0)
                                    .clicked()
                                {
                                    picked = Some(MenuAction::FillOpacity(opacity));
                                    ui.close();
                                }
                            }
                        });
                    }
                }
                // Stroke Style ▸: Solid, Dashed, Dotted, the selection's own
                // ticked (none for Mixed or Custom).
                ui.menu_button("Stroke Style", |ui| {
                    for dash in STROKE_STYLES {
                        let active = style.dash == DashCommon::Same(dash.clone());
                        let name = Dash::name(dash.as_ref());
                        let glyph = crate::glyphs::Glyph::Dash(dash.clone());
                        if crate::glyphs::icon_row(ui, glyph, name, None, active, 170.0).clicked() {
                            picked = Some(MenuAction::StrokeStyle(dash));
                            ui.close();
                        }
                    }
                });
                // Stroke Weight ▸: 1px … 4px, the default among them.
                ui.menu_button("Stroke Weight", |ui| {
                    for weight in WEIGHTS {
                        let active = style.weight == Agreement::Same(weight.clone());
                        let name = Weight::label(weight.as_ref());
                        let glyph = crate::glyphs::Glyph::Weight(weight.clone());
                        if crate::glyphs::icon_row(ui, glyph, &name, None, active, 190.0).clicked()
                        {
                            picked = Some(MenuAction::StrokeWeight(weight));
                            ui.close();
                        }
                    }
                });
                // Text Weight ▸ and Text Style ▸: Normal or Bold, Normal or
                // Italic.
                for (title, on) in [("Text Weight", "Bold"), ("Text Style", "Italic")] {
                    let bold = title == "Text Weight";
                    let current = if bold { &style.bold } else { &style.italic };
                    ui.menu_button(title, |ui| {
                        for (name, value) in [("Normal", false), (on, true)] {
                            let active = *current == Agreement::Same(value);
                            let glyph = crate::glyphs::Glyph::Text {
                                bold: bold && value,
                                italic: !bold && value,
                            };
                            if crate::glyphs::icon_row(ui, glyph, name, None, active, 170.0)
                                .clicked()
                            {
                                picked = Some(if bold {
                                    MenuAction::TextWeight(value)
                                } else {
                                    MenuAction::TextStyle(value)
                                });
                                ui.close();
                            }
                        }
                    });
                }
                if ui.button("Reset Style").clicked() {
                    picked = Some(MenuAction::ResetStyle);
                    ui.close();
                }
                ui.separator();
            }
            let mut item = |ui: &mut Ui, text: &str, keys: &str, on: bool, act: MenuAction| {
                if menu_item(ui, text, keys, on) {
                    picked = Some(act);
                    ui.close();
                }
            };
            if lines {
                item(ui, "Right-Angle", "", straight, MenuAction::RouteElbow);
                item(ui, "Straight", "", elbow, MenuAction::RouteStraight);
                let (plain, arrow) = (kinds.any_line(), kinds.any_arrow());
                item(ui, "Add Arrowhead", "", plain, MenuAction::AddArrowheads);
                item(
                    ui,
                    "Remove Arrowhead",
                    "",
                    arrow,
                    MenuAction::RemoveArrowheads,
                );
                ui.separator();
            }
            // The stacking order: shapes only.
            if !self.selection.is_empty() {
                for order in Order::ALL {
                    item(
                        ui,
                        order.name(),
                        crate::commands::order_keys(order),
                        d.can_reorder(&self.selection, order),
                        MenuAction::Order(order),
                    );
                }
                ui.separator();
            }
            item(ui, "Delete", "Delete", any, MenuAction::Delete);
            item(ui, "Select All", "Ctrl+A", true, MenuAction::SelectAll);
            item(
                ui,
                "Select All Shapes",
                "Ctrl+Shift+A",
                true,
                MenuAction::SelectShapes,
            );
            item(
                ui,
                "Select All Lines",
                "Ctrl+Alt+A",
                true,
                MenuAction::SelectLines,
            );
            item(
                ui,
                "Select All Text",
                "Ctrl+Shift+T",
                true,
                MenuAction::SelectText,
            );
        });
        picked
    }

    fn cursor(&self, ui: &Ui, tool: Tool, space: bool, panning: bool) {
        let hovered = self.pointer.is_some();
        let icon = if panning {
            CursorIcon::Grabbing
        } else if space && hovered {
            CursorIcon::Grab
        } else if let Gesture::Resize { handle, .. } | Gesture::ResizeGroup { handle, .. } =
            &self.gesture
        {
            resize_cursor(*handle)
        } else if matches!(self.gesture, Gesture::Move { .. }) {
            CursorIcon::Move
        } else if let Gesture::Middle { path, segment, .. } = &self.gesture {
            if path[*segment].x == path[*segment + 1].x {
                CursorIcon::ResizeHorizontal
            } else {
                CursorIcon::ResizeVertical
            }
        } else if matches!(self.gesture, Gesture::Endpoint { .. }) {
            CursorIcon::Crosshair
        } else if !hovered {
            return;
        } else if tool != Tool::Select {
            CursorIcon::Crosshair
        } else {
            match &self.hover {
                Some(Hit::Handle(_, h) | Hit::Group(h)) => resize_cursor(*h),
                Some(Hit::Endpoint(..)) => CursorIcon::Crosshair,
                Some(Hit::Middle(_, true)) => CursorIcon::ResizeHorizontal,
                Some(Hit::Middle(_, false)) => CursorIcon::ResizeVertical,
                Some(Hit::Shape(_) | Hit::Line(_)) => CursorIcon::Move,
                None => return,
            }
        };
        ui.ctx().set_cursor_icon(icon);
    }
}

fn resize_cursor(h: Handle) -> CursorIcon {
    match h {
        Handle::NW | Handle::SE => CursorIcon::ResizeNwSe,
        Handle::NE | Handle::SW => CursorIcon::ResizeNeSw,
        Handle::N | Handle::S => CursorIcon::ResizeVertical,
        Handle::E | Handle::W => CursorIcon::ResizeHorizontal,
    }
}

/// The stroke styles offered, in order: Solid, Dashed, Dotted.
pub const STROKE_STYLES: [Option<Dash>; 3] = [None, Some(Dash::Dashed), Some(Dash::Dotted)];

/// A menu row with its shortcut on the right; `true` when clicked.
fn menu_item(ui: &mut Ui, text: &str, keys: &str, on: bool) -> bool {
    let mut button = egui::Button::new(text);
    if !keys.is_empty() {
        button = button.shortcut_text(keys);
    }
    ui.add_enabled(on, button).clicked()
}

/// A Fill or Stroke submenu: Default, the presets with their swatches, and
/// Custom…, the current value (`current`) ringed. Returns the one clicked.
fn swatches(ui: &mut Ui, stroke: bool, current: &Common) -> Option<Swatch> {
    let p = theme::palette(ui.ctx());
    let ringed = current_swatch(current, stroke);
    let mut picked = None;
    // Each row: its square, its name, what it picks.
    let mut row = |ui: &mut Ui, look: paint::SwatchLook, text: &str, s: Swatch| {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(150.0, 24.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
        if resp.hovered() {
            ui.painter().rect_filled(rect, 3.0, p.bg_item_hover);
        }
        let square = Rect::from_center_size(
            egui::pos2(rect.left() + 14.0, rect.center().y),
            egui::vec2(14.0, 14.0),
        );
        paint::swatch(ui.painter(), square, look, ringed == Some(s), &p);
        ui.painter().text(
            egui::pos2(square.right() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            text,
            egui::FontId::proportional(13.0),
            p.text_primary,
        );
        if resp.clicked() {
            picked = Some(s);
        }
    };
    row(ui, paint::SwatchLook::Default, "Default", Swatch::Default);
    for (i, preset) in PRESETS.iter().enumerate() {
        let look = paint::preset_look(i, stroke, &p);
        row(ui, look, preset.name, Swatch::Preset(i));
    }
    ui.separator();
    row(ui, paint::SwatchLook::Default, "Custom…", Swatch::Custom);
    picked
}

/// The swatch that shows `current`: Default, a preset, or none (a custom
/// colour, or Mixed).
pub fn current_swatch(current: &Common, stroke: bool) -> Option<Swatch> {
    match current {
        Common::Same(None) => Some(Swatch::Default),
        Common::Same(Some(c)) => preset_index(c, stroke).map(Swatch::Preset),
        Common::None | Common::Mixed => None,
    }
}
