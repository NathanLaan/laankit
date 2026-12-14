//! Resizing several selected shapes at once, headlessly: which handles a
//! selection has, a drag of the box around two shapes (each changes size by
//! the same amount and none moves), its one undo step, Esc during the drag,
//! the smallest size, lines (glued, and selected with a free end), a shape
//! from a kept Mermaid statement, and what the file says.
//!
//! `two_shapes` puts `a` at (100, 100) and `b` at (400, 300), 160 × 60: the
//! box around both is (100, 100) to (560, 360). Its handles sit `GROUP_PAD`
//! outside it, so the bottom-right one is at (566, 366).

use blockliner_core::geometry::Handle;
use blockliner_core::{read, write, Connector, ConnectorKind, End, Point, Rect};
use blockliner_egui::canvas::GROUP_PAD;
use egui::{Event, Key, Modifiers, PointerButton, Pos2};

use crate::ui_tests::{at, click, drag, harness, two_shapes, H};

fn rect(h: &H, id: &str) -> Rect {
    h.state().diagram().shape(id).expect("the shape").rect
}

/// Where `handle` of the box around the selected shapes is, on screen.
fn handle(h: &H, handle: Handle) -> Pos2 {
    let frame = h
        .state()
        .canvas()
        .group_frame(h.state().diagram())
        .expect("two or more shapes are selected");
    let grown = Rect::new(
        frame.x - GROUP_PAD,
        frame.y - GROUP_PAD,
        frame.w + 2.0 * GROUP_PAD,
        frame.h + 2.0 * GROUP_PAD,
    );
    let p = handle.position(&grown);
    at(p.x, p.y)
}

fn select_all(h: &mut H) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run_steps(2);
}

/// Drags `which` handle of the selection's box by (`dx`, `dy`).
fn pull(h: &mut H, which: Handle, dx: f32, dy: f32) {
    let from = handle(h, which);
    drag(h, PointerButton::Primary, from, from + egui::vec2(dx, dy));
    h.run_steps(2);
}

fn undo(h: &mut H) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
}

#[test]
fn one_shape_has_its_own_handles_and_several_share_a_box() {
    let (_tmp, _paths, mut h) = harness();
    h.run_steps(2);
    two_shapes(&mut h);
    let frame = |h: &H| h.state().canvas().group_frame(h.state().diagram());
    assert_eq!(frame(&h), None);

    // One shape: its own handles, and it alone resizes.
    click(&mut h, at(150.0, 120.0));
    h.run_steps(2);
    assert_eq!(frame(&h), None);
    drag(
        &mut h,
        PointerButton::Primary,
        at(260.0, 160.0),
        at(300.0, 180.0),
    );
    h.run_steps(2);
    assert_eq!(rect(&h, "a"), Rect::new(100.0, 100.0, 200.0, 80.0));
    assert_eq!(rect(&h, "b"), Rect::new(400.0, 300.0, 160.0, 60.0));
    undo(&mut h);

    // Shift+click the second: one box around both.
    h.event(Event::ModifiersChanged(Modifiers::SHIFT));
    click(&mut h, at(450.0, 320.0));
    h.event(Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(2);
    assert_eq!(h.state().selection(), ["a", "b"]);
    assert_eq!(frame(&h), Some(Rect::new(100.0, 100.0, 460.0, 260.0)));

    // `a`'s own bottom-right corner is no longer a handle: a drag from it
    // moves the selection.
    drag(
        &mut h,
        PointerButton::Primary,
        at(259.0, 159.0),
        at(299.0, 179.0),
    );
    h.run_steps(2);
    assert_eq!(rect(&h, "a"), Rect::new(140.0, 120.0, 160.0, 60.0));
    assert_eq!(rect(&h, "b"), Rect::new(440.0, 320.0, 160.0, 60.0));
}

#[test]
fn a_handle_of_the_box_resizes_every_shape_in_one_undo_step() {
    let (_tmp, _paths, mut h) = harness();
    h.run_steps(2);
    two_shapes(&mut h);
    select_all(&mut h);

    // The bottom-right handle: each shape's right and bottom edges go out
    // by the drag, and its top left corner stays.
    pull(&mut h, Handle::SE, 460.0, 260.0);
    assert_eq!(rect(&h, "a"), Rect::new(100.0, 100.0, 620.0, 320.0));
    assert_eq!(rect(&h, "b"), Rect::new(400.0, 300.0, 620.0, 320.0));
    assert_eq!(h.state().selection(), ["a", "b"]);

    // What the file says, and that it reads back.
    let text = write(h.state().diagram());
    assert!(
        text.contains("%% @shape a x=100 y=100 w=620 h=320"),
        "{text}"
    );
    assert!(
        text.contains("%% @shape b x=400 y=300 w=620 h=320"),
        "{text}"
    );
    let back = read(&text).expect("a flowchart");
    assert_eq!(back.shape("b").unwrap().rect, rect(&h, "b"));

    // One step back, and one forward.
    undo(&mut h);
    assert_eq!(rect(&h, "a"), Rect::new(100.0, 100.0, 160.0, 60.0));
    assert_eq!(rect(&h, "b"), Rect::new(400.0, 300.0, 160.0, 60.0));
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    h.run_steps(2);
    assert_eq!(rect(&h, "b"), Rect::new(400.0, 300.0, 620.0, 320.0));
    undo(&mut h);

    // A side handle changes one direction, and the amount snaps (−217 is
    // −220): each left edge goes out by it, and each right edge stays.
    pull(&mut h, Handle::W, -217.0, 50.0);
    assert_eq!(rect(&h, "a"), Rect::new(-120.0, 100.0, 380.0, 60.0));
    assert_eq!(rect(&h, "b"), Rect::new(180.0, 300.0, 380.0, 60.0));
    undo(&mut h);

    // The top-right handle inwards: narrower from the right, shorter from
    // the top.
    pull(&mut h, Handle::NE, -60.0, 20.0);
    assert_eq!(rect(&h, "a"), Rect::new(100.0, 120.0, 100.0, 40.0));
    assert_eq!(rect(&h, "b"), Rect::new(400.0, 320.0, 100.0, 40.0));
}

#[test]
fn escape_during_the_drag_puts_every_shape_back() {
    let (_tmp, _paths, mut h) = harness();
    h.run_steps(2);
    two_shapes(&mut h);
    select_all(&mut h);
    let from = handle(&h, Handle::SE);
    let press = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    for event in [
        Event::PointerMoved(from),
        press(from, true),
        Event::PointerMoved(from + egui::vec2(100.0, 60.0)),
        Event::PointerMoved(from + egui::vec2(200.0, 120.0)),
    ] {
        h.event(event);
        h.step();
    }
    assert_ne!(rect(&h, "b"), Rect::new(400.0, 300.0, 160.0, 60.0));
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert_eq!(rect(&h, "a"), Rect::new(100.0, 100.0, 160.0, 60.0));
    assert_eq!(rect(&h, "b"), Rect::new(400.0, 300.0, 160.0, 60.0));
    h.event(press(from + egui::vec2(200.0, 120.0), false));
    h.run_steps(2);
    assert_eq!(rect(&h, "b"), Rect::new(400.0, 300.0, 160.0, 60.0));
    assert_eq!(h.state().selection(), ["a", "b"], "still selected");
    // The cancelled drag left no undo step of its own: the step before it
    // is the one that added the shapes.
    undo(&mut h);
    assert!(h.state().diagram().shapes.is_empty());
}

#[test]
fn no_shape_goes_under_a_cell_or_flips() {
    let (_tmp, _paths, mut h) = harness();
    h.run_steps(2);
    two_shapes(&mut h);
    select_all(&mut h);
    // Far past the opposite corner: each shape stops at one 20 px cell,
    // where it was.
    pull(&mut h, Handle::SE, -900.0, -700.0);
    assert_eq!(rect(&h, "a"), Rect::new(100.0, 100.0, 20.0, 20.0));
    assert_eq!(rect(&h, "b"), Rect::new(400.0, 300.0, 20.0, 20.0));
}

#[test]
fn lines_follow_and_free_ends_stay() {
    let (_tmp, _paths, mut h) = harness();
    h.run_steps(2);
    two_shapes(&mut h);
    let d = h.state_mut().diagram_mut();
    // 0: glued at both ends. 1: free at both ends, inside the box.
    d.connectors.push(Connector::new(
        ConnectorKind::Arrow,
        End::glued("a", None),
        End::glued("b", None),
    ));
    d.connectors.push(Connector::new(
        ConnectorKind::Line,
        End::Free(Point::new(100.0, 360.0)),
        End::Free(Point::new(330.0, 230.0)),
    ));
    h.run_steps(2);
    select_all(&mut h);
    assert_eq!(h.state().selected_lines(), [0, 1]);

    // Selected lines don't stop the shapes from resizing.
    pull(&mut h, Handle::SE, 460.0, 260.0);
    assert_eq!(rect(&h, "b"), Rect::new(400.0, 300.0, 620.0, 320.0));
    let d = h.state().diagram();
    assert_eq!(d.connectors[0].from, End::glued("a", None));
    assert_eq!(d.connectors[0].to, End::glued("b", None));
    let path = d
        .connector_path(&d.connectors[0])
        .expect("both ends resolve");
    let (a, b) = (rect(&h, "a"), rect(&h, "b"));
    let on_side = |r: Rect, p: Point| {
        let grown = Rect::new(r.x - 0.5, r.y - 0.5, r.w + 1.0, r.h + 1.0);
        grown.contains(p)
    };
    assert!(on_side(a, path[0]), "{path:?}");
    assert!(on_side(b, path[path.len() - 1]), "{path:?}");
    // Nothing moves, so a free end stays where it is.
    assert_eq!(d.connectors[1].from, End::Free(Point::new(100.0, 360.0)));
    assert_eq!(d.connectors[1].to, End::Free(Point::new(330.0, 230.0)));
}

#[test]
fn a_shape_from_a_kept_statement_resizes_with_the_rest() {
    let (_tmp, _paths, mut h) = harness();
    h.run_steps(2);
    *h.state_mut().diagram_mut() =
        read("flowchart LR\n  a --> b\n  b ==> c\n").expect("a flowchart");
    h.run_steps(2);
    assert!(h.state().diagram().shape("c").unwrap().external);
    let before: Vec<Rect> = ["a", "b", "c"].iter().map(|id| rect(&h, id)).collect();
    select_all(&mut h);
    let frame = h
        .state()
        .canvas()
        .group_frame(h.state().diagram())
        .expect("three shapes");
    // Alt: no snapping, so each grows by exactly the drag.
    h.event(Event::ModifiersChanged(Modifiers::ALT));
    pull(&mut h, Handle::SE, 33.0, 17.0);
    h.event(Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(2);
    assert!(frame.w > 0.0);
    for (id, was) in ["a", "b", "c"].iter().zip(before) {
        let r = rect(&h, id);
        assert_eq!((r.x, r.y), (was.x, was.y), "{id} stays");
        assert!((r.w - was.w - 33.0).abs() < 0.01, "{id}: {r:?}");
        assert!((r.h - was.h - 17.0).abs() < 0.01, "{id}: {r:?}");
    }
}
