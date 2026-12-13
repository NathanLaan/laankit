# Diagrams: Resizing Several Shapes at Once Plan

Status: for review (2026-12-13). Lets you resize every selected shape in a diagram with one drag, and gives a multiple selection its own resize indicator so you can tell that the drag will change more than one shape.

## Summary

- In a diagram, resize handles appear only when exactly one shape is selected. With two or more shapes selected you can move them together, but you have to resize them one at a time.
- With this change, a selection of two or more shapes gets handles of its own. Dragging one resizes every selected shape.
- The handles for a multiple selection look different from the handles of a single shape.
- The diagram canvas is the shared `blockliner-egui` crate, so the change reaches NoteLiner's diagrams and BlockLiner.
- Two decisions change what you see: how the shapes resize (Q1) and what the indicator looks like (Q2).

## Today

| Part | Where | What it does |
|---|---|---|
| Handles drawn | `crates/blockliner-egui/src/canvas/paint.rs` | Eight square handles on the shape, only when the selection is one shape and no lines. Every selected shape gets an outline. |
| Handle hit | `crates/blockliner-egui/src/canvas/tools.rs` (`Hit::Handle`) | Found only for the single selected shape. |
| The drag | `tools.rs` (`Gesture::Resize`) | Holds one shape's id and its rectangle at the start. Each frame calls `blockliner_core::geometry::resize`. |
| The arithmetic | `crates/blockliner-core/src/geometry.rs` (`resize`) | Moves the handle's edges, snaps them to the grid when snapping is on, never goes below one grid cell, and never flips. |
| Cancel | `tools.rs` | Escape puts the one rectangle back. |
| Moving a selection | `tools.rs` (`Gesture::Move`) | Already holds every selected shape's rectangle at the start. The new gesture can follow it. |

## Proposal

### What you do

1. Select two or more shapes, with a box or with Shift+click.
2. A box is drawn around the whole selection, with eight handles on it.
3. Drag a handle. Every selected shape changes as you drag.
4. Let go to keep the change. Press Escape during the drag to cancel it. One Undo puts every shape back.

A single selected shape keeps its handles and behaves as it does now.

### How the shapes resize

The recommended behaviour is that the handles resize the box around the selection, and each shape keeps its place in that box. A shape that filled the left half of the box still fills the left half afterwards. The gaps between the shapes change by the same ratio as the shapes. This is what drawing apps do. See Q1 for the other choice.

| Rule | Behaviour |
|---|---|
| Smallest size | The drag stops when any selected shape would become smaller than one grid cell in the direction of the drag. No shape flips. |
| Snap to grid | The dragged edges of the selection box snap to the grid, as a single shape's edges do. The shapes inside are scaled from the box and are not each snapped, so their inner edges can sit off the grid. See Q3. |
| Lines | A line glued to a resized shape stays glued and is routed again, as it is after a single resize. A selected line does not stop the shapes from being resized. A free end of a selected line is scaled with the box. |
| Kept Mermaid shapes | A shape declared in a Mermaid statement that is kept as is can be moved and resized today, so it resizes with the rest. |
| Text | The size of the text does not change. |

### The indicator

The recommended look is a dashed box around the whole selection, in the accent colour, with round handles on its corners and sides. A single shape keeps its solid outline and square handles. Each selected shape keeps its own solid outline inside the dashed box, so you can still see which shapes are selected. See Q2.

The pointer shows the same resize cursors over the selection's handles as over a single shape's handles.

## Changes

| File | Change |
|---|---|
| `crates/blockliner-core/src/geometry.rs` | A function that takes the selection box at the start, the box now, and a shape's rectangle at the start, and returns the shape's rectangle now. The smallest scale allowed for a set of rectangles. Unit tests for both. |
| `crates/blockliner-egui/src/canvas/tools.rs` | A hit for a handle of the selection box. A gesture that holds every selected shape's rectangle and the selected lines at the start, the handle, and the start point. Apply, commit, and cancel for it. |
| `crates/blockliner-egui/src/canvas/paint.rs` | The dashed box and round handles when two or more shapes are selected. |
| `crates/blockliner-egui/src/canvas/mod.rs` | The resize cursor over the new handles and during the new drag. |
| Help and READMEs | The diagram pages in NoteLiner's help, `apps/noteliner/README.md`, and `apps/blockliner/README.md`. |

## Tests

| Test | Where |
|---|---|
| The scaling arithmetic: each handle, the smallest size, no flip, snapping | `blockliner-core` unit tests |
| One shape selected shows the single-shape handles; two shapes show the selection's handles | `blockliner-egui` or `apps/blockliner/native/src/ui_tests_shapes.rs` |
| Dragging a selection handle resizes both shapes | The same |
| One Undo restores both shapes | The same |
| Escape during the drag restores both shapes | The same |
| A glued line stays glued after the drag | The same |
| The diagram saves and reopens with the new sizes | BlockLiner, and `apps/noteliner/native/src/ui_tests_diagram.rs` for NoteLiner |

The look of the dashed box and the round handles in the light and dark themes has to be checked by hand, in a real window.

## Phases

The work is a single phase. NoteLiner and BlockLiner each get a version increment when it is done.

## Risks

| Risk | What reduces it |
|---|---|
| The selection's handles cover a shape's edge, so a press meant to move a shape starts a resize | The handles sit on the box, which is a few points outside the shapes, and use the same reach as today's handles. |
| Shapes scaled from the box end up off the grid | Q3. Snapping each shape is possible, but it makes the shapes jump during the drag. |
| A report that moving several selected shapes moves only the one at the back, in NoteLiner and BlockLiner, was never reproduced | It touches the same selection code. If it is real, it should be fixed first. See "Found since the list was written" in [plan-remaining-work.md](plan-remaining-work.md). |

## Questions

| # | Question | Recommendation |
|---|---|---|
| Q1 | How do the shapes resize? Either the box around the selection is resized and each shape keeps its place in it, or every shape grows or shrinks by the same amount and stays where it is. | The box. It keeps the layout, and it is what other drawing apps do. |
| Q2 | What does the indicator look like? | A dashed box around the selection with round handles. |
| Q3 | With snapping on, are only the box's dragged edges snapped, or every shape's edges? | Only the box's edges. |
| Q4 | Do selected lines with free ends scale with the box, or stay where they are? | Scale with the box, so a drawing made of shapes and loose lines keeps its form. |
