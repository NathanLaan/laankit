# BlockLiner

BlockLiner is a desktop diagram editor for software components and architecture, in the style of Visio: rectangles, rounded rectangles, lines, arrows, and text labels that snap to a grid. Each diagram is saved as a Mermaid flowchart, so it renders anywhere Mermaid does and diffs cleanly as text. NoteLiner opens and edits the same files, with the same editor, as the diagrams in a notes project.

It is a pure-Rust desktop app built on [egui](https://github.com/emilk/egui) over the shared `laankit-*` crates, with no webview and no JavaScript. The shipped binary is `blockliner`.

- Run, build, install: see the [root README](../../README.md).
- The native app in depth: see [`native/README.md`](native/README.md).
- How it fits together: [`ARCHITECTURE.md`](../../ARCHITECTURE.md).
- The file format: see [File format](#file-format) below.

## Features

- Shapes: rectangles, rounded rectangles, text boxes, notes, and (under the More Shapes button) diamonds, hexagons, databases, subroutines, stadiums, circles, double circles, parallelograms (leaning either way), trapezoids (wider at the bottom or the top), and asymmetric flags; drag to draw or click for a default size, move and resize on the grid, and edit labels in place. Two or more selected shapes resize together: a dashed box with round handles is drawn around them all, and dragging a handle changes the size of every shape by the same amount. No shape moves.
- Notes: sticky notes for comments on a diagram, drawn as a pale yellow box with a folded top-right corner and dark text in either theme. Lines glue to them like any shape, and they take colours, stroke styles, and bold or italic text; Reset Style makes a note yellow again. In other Mermaid renderers a note is a yellow box without the fold.
- Connectors: straight or right-angle lines and arrows that glue to a shape's sides (fixed) or to the shape (turning as it moves), plus free lines anywhere. Right-angle routes go round shapes in the way, and their middle segment can be dragged. Edge labels ("HTTPS", "reads") are edited in place: double-click the connector or its label.
- Text: change the label of the selected shape or Mermaid edge in the Properties pane's Text field. Enter or a click elsewhere applies what you type, Shift+Enter adds a line, and Esc drops it. The field is off unless one shape or edge is selected.
- Change shape: turn a selected shape into any other (a box into a diamond, a circle into a database, a shape into a text box or a note) from the Properties pane's Change Shape list, the right-click menu's Change Shape ▸, or the palette. The box, label, colours, and attached lines stay; only the outline changes. Lines change the same way: the Properties pane's Change Line list (or the palette's Change Line: …) makes the selected lines a Line, Arrow, Right-Angle Line, or Right-Angle Arrow, arrowhead and route together; the right-click menu also has Add / Remove Arrowhead and Right-Angle / Straight.
- Colours: fill and stroke from eight preset swatches or any hex value, saved as Mermaid `style` lines, with labels kept readable on the fill. Connectors take a colour too, saved as `linkStyle` lines. Set them from the right-click menu, the palette, or the Properties pane (Ctrl+I), which shows "Mixed" when the selected shapes differ.
- Fill opacity: 100% (the default), 75%, 50%, 25%, or 0% for a shape's fill, so what is behind it shows through, from the Properties pane's Fill Opacity list, the right-click menu's Fill Opacity ▸, or the palette. It applies to the default fill and a note's yellow too. The outline and the label stay solid. Saved as `fill-opacity` in the shape's `style` line (the default isn't written). Under 50%, a label colour that came with the fill is dropped, so the label takes the theme's colour and reads on what shows through. A hand-written `fill-opacity` that isn't in the list shows as Custom and is kept until you pick one.
- Stroke styles: draw a shape's outline or a line solid, dashed, or dotted, from the Properties pane's Stroke Style list, the right-click menu's Stroke Style ▸, or the palette. Saved as plain Mermaid: `stroke-dasharray` in a shape's `style` line or an edge's `linkStyle`, and a dotted edge as Mermaid's own `-.->` / `-.-`. A hand-written dash pattern shows as Custom and is kept until you pick a style.
- Stroke weight: 1px (the default, as in Mermaid), 1.5px, 2px, 2.5px, 3px, or 4px for a shape's outline or a line, from the Properties pane's Stroke Weight list, the right-click menu's Stroke Weight ▸, or the palette. Saved as `stroke-width` (the default isn't written). A hand-written `stroke-width` is now drawn; one that isn't in the list shows as Custom and is kept until you pick a weight.
- Bold and italic labels: Text Weight (Normal / Bold) and Text Style (Normal / Italic) for shape and edge labels, from the Properties pane, the right-click menu, or the palette; Ctrl+B toggles Bold. Saved as `font-weight:bold` and `font-style:italic`.
- Label alignment: Label Alignment (Left / Center / Right) and Vertical Alignment (Top / Middle / Bottom) for shape labels, from the Properties pane or the palette. A label is centred both ways unless you set it. The label stays inside the shape's label area, so in a diamond or a circle Top is the top of that area, not of the outline. Saved on the shape's `@shape` line. Other Mermaid tools centre the label.
- Diagram font: Settings has a font for the labels in every diagram you view, Inter or Source Serif 4. PNG and SVG exports use it too. It is a setting and is not saved in a diagram's file, so a diagram keeps its shapes and sizes. The palette has Diagram Font: Inter and Diagram Font: Source Serif 4.
- Reset Style: returns the selection to the theme's colours, a solid 1px stroke, and Normal text.
- Copy and paste: Ctrl+C, Ctrl+X, and Ctrl+V, within a diagram, between diagrams, and between windows. The clipboard holds Mermaid, so a copy also pastes into a README, and a flowchart copied from elsewhere pastes in laid out; other text pastes as a text box.
- Stacking order: Move to Front, Move Up, Move Down, and Move to Back put a shape in front of or behind the ones it overlaps, from the toolbar's Order button, the right-click menu, the palette, or Ctrl+] and Ctrl+[ (with Shift for the front and the back). Move Up and Move Down step over the nearest shape that overlaps the selection. Lines stay in front of shapes. The order is the order of the nodes in the file.
- Editing: box select, nudge with the arrow keys, undo and redo, single-key tools (V, R, O, D, H, C, S, L, A, J, E, T, N, or 1–9 and 0 in toolbar order), a right-click menu, and a command palette (Ctrl+K).
- A folder of diagrams: open any folder; its `.mmd` files are the Project pane's diagrams. Right-click one to rename it, delete it, or open its containing folder in the system file manager. Changes autosave, and edits made elsewhere (an editor, `git pull`) reload as an undoable step. Close Folder saves, closes the folder's own files, and goes back to no folder.
- Files and tabs: the sidebar's Files pane lists every open file, from the project folder or from anywhere else (Open File, Ctrl+Shift+O). Each open file can have a tab above the canvas, with its own undo history, pan, and zoom. Closing a tab (its close button, a middle-click, or Ctrl+W) keeps the file in the Files pane; Close in a file's right-click menu removes it and closes its tab. Ctrl+Tab and Ctrl+Shift+Tab switch tabs. The files and tabs come back at the next start.
- Plain Mermaid in: a flowchart without BlockLiner's layout (pasted from a README, say) is laid out automatically when opened. What BlockLiner doesn't model (subgraphs, styles, other arrow types) is kept as written.
- Units and dimension lines: Settings picks what one grid mark measures (mm, cm, m, in, or ft; cm by default). Dimension lines show each shape's width above it and its height to its right in that unit; turn them on and off with Ctrl+Shift+D or in Settings. They show on the canvas only, not in exports.
- Export: PNG (1×, 2×, or 3×) or SVG, all objects or only the selected ones, with or without the grid (Ctrl+Shift+E).

## Data model

A diagram is one Mermaid file (`.mmd`). The folder holds nothing else:

```
<any folder>/
├── Checkout flow.mmd
└── System context.mmd
```

There is no index file and no git integration: the folder is yours to sync however you like. The app's own settings (`ui-preferences.json`: the last folder, the open files and tabs, the grid and its unit, dimension lines, export options) live in the platform config folder, `~/.config/BlockLiner` on Linux.

## File format

Mermaid flowcharts have no coordinates; Mermaid lays them out itself. To keep the file valid Mermaid while recording exact positions, BlockLiner writes the layout in `%%` comment lines at the end of the file, which Mermaid ignores:

```mermaid
flowchart LR
  api["API Gateway"]
  orders("Orders Service")
  orders_db[("Orders DB")]
  note_1["Payments are async"]:::bl_text
  api --> orders
  orders --- orders_db
  classDef bl_text fill:none,stroke:none

%% blockliner 1 grid=20
%% @shape api x=40 y=80 w=160 h=60
%% @shape orders x=280 y=80 w=160 h=60
%% @shape orders_db x=520 y=80 w=160 h=60
%% @shape note_1 x=280 y=180 w=200 h=40
%% @edge api->orders from=E to=W
%% @line arrow from=600,240 to=orders:S
```

The layout block goes at the end because Mermaid front matter (`---`) must be the first line of the file. The Mermaid part says what each shape is, so `@shape` lines carry only geometry and where the label sits.

### Layout comments

| Comment | Meaning |
|---|---|
| `%% blockliner <version> grid=<px>` | Format version (1) and grid size. |
| `%% @shape <id> x= y= w= h= [align=left\|right] [valign=top\|bottom]` | Every shape's rectangle, in model order, which is the stacking order from back to front. `align` and `valign` say where its label sits, and are written only when it is not centred. |
| `%% @edge <from>-><to>[#n] [from=<anchor>] [to=<anchor>] [route=elbow [mid=x:<n>\|y:<n>]]` | Fixed anchors and the route of the nth edge between two nodes. Written only when an anchor is fixed or the route is right-angle; otherwise the glue is dynamic and the edge straight. Keyed by endpoints, not position, so a hand-inserted edge doesn't shift the others. |
| `%% @line <line\|arrow> from=<end> to=<end> [route=elbow [mid=…]] [stroke=<colour>] [dash=dashed\|dotted\|<dasharray>] [weight=<px>] [text=bold\|italic\|bold-italic]` | A connector with at least one free end. An end is `x,y` or `id[:anchor]`. `stroke=` is its colour, `dash=` its stroke style, `weight=` its stroke weight, and `text=` its label's weight and style. |

Any other `%% @…` line is reserved and dropped. Other `%%` comments are kept.

### Mapping to Mermaid

| BlockLiner | Mermaid | Notes |
|---|---|---|
| Rectangle | `id["label"]` | |
| Round rectangle | `id("label")` | |
| Text box | `id["label"]:::bl_text` + `classDef bl_text fill:none,stroke:none` | Renders as bare text in Mermaid. |
| Note | `id["label"]:::bl_note` + `classDef bl_note fill:#fef9c3,stroke:#eab308,color:#111827` | Renders as a yellow box in Mermaid; the folded corner is BlockLiner's own. A note's own colours are a `style` line, which Mermaid applies over the class. Like a text box, a note can't also keep a `:::class` of its own. |
| Diamond, hexagon, database, subroutine | `id{"label"}`, `id{{"label"}}`, `id[("label")]`, `id[["label"]]` | Written with the delimiters files already used, so those files don't change. |
| Stadium, circle, parallelogram, trapezoid | `id(["label"])`, `id(("label"))`, `id[/"label"/]`, `id[/"label"\]` | The mirrored `[\ \]` and `[\ /]` stay kept shapes. |
| Any other node shape | Its own delimiters, kept | Drawn as a dashed box with a badge naming the brackets. |
| Glued line | `a --- b` | |
| Glued arrow | `a --> b` | |
| Free line/arrow (either end not glued) | `%% @line …` only | Mermaid can't draw a line that isn't attached to nodes, so it appears in BlockLiner but not in other Mermaid renderers. The status bar shows a hint when the diagram has such lines. |
| Multi-line label | `<br>` inside the quoted label | `"` is escaped as `#quot;`. `#` and `<br` are escaped (`#35;`, `#lt;`) only where they would otherwise be decoded, so `C#` stays `C#`. |
| Edge label | `a -->\|"label"\| b` | Also reads `a -- label --> b`. |
| Shape colours | `style id fill:#dbeafe,stroke:#3b82f6,color:#111827` | One line per styled shape, after the edges. Other properties are kept. |
| Edge colours | `linkStyle 2 stroke:#3b82f6` | One line per styled edge, after the `style` lines, numbered among the edges BlockLiner writes (which come first). Other properties are kept. |
| Fill opacity | `fill-opacity:0.5` | In a shape's `style` line. 100% is the default and isn't written. Other values are kept as written, and drawn when they are a number or a percentage. |
| Stroke styles | `stroke-dasharray:6 4` (dashed), `stroke-dasharray:2 3` (dotted) | In a shape's `style` line or a dashed edge's `linkStyle`. A dotted edge is written `a -.-> b` (or `-.-`) instead, so it is dotted in any Mermaid renderer. Other `stroke-dasharray` values are kept as written. |
| Stroke weight | `stroke-width:2.5px` | In a shape's `style` line or an edge's `linkStyle` (a dotted edge's too). 1px is the default (Mermaid's own) and isn't written. Other values are kept as written, and drawn when they are a number of pixels from 0.5 to 8. |
| Bold and italic labels | `font-weight:bold`, `font-style:italic` | In the same places. `bold`, `bolder`, and 600–900 read as Bold; `italic` and `oblique` as Italic. A hand-written value is kept until you pick another. |

New diagrams default to `LR`. A file's own direction is kept. `graph` is written back as `flowchart`.

### Round-trip rules

- The Mermaid part is the source of truth for what exists. The comments only add geometry. A comment naming a node that no longer exists (after a hand edit, say) is dropped; a node with no comment gets an automatic position.
- Statements BlockLiner doesn't model are kept verbatim and in order: `classDef`, `class`, `style` (except a shape's own), `click`, `linkStyle` (except one naming only modelled edges), other `%%` comments, whole `subgraph … end` blocks, and edges with other link styles (`==>`, `<-->`, `--o`, `a & b --> c`, …). Dotted edges (`-.->`, `-.-`, `-. text .->`) are modelled, as dotted connectors. They are written after the nodes and edges. Nodes declared only inside them are *external*: positioned and drawn (with a lock badge), and movable and resizable, but not relabelled or deleted, because their declaration stays in the kept statement.
- Writing is deterministic: nodes in model order, then edges, then kept statements, then the layout block. Shapes are read back in `@shape` order, so a hand-written file is normalised by its first save and is byte-identical from then on. Opening a file writes nothing.
- Known limitation: the first save moves modelled edges ahead of kept ones. A hand-written `linkStyle <index>` that names a kept edge (or mixes kept and modelled ones) may then point at a different edge. One naming only modelled edges is read as theirs and renumbered.

### Plain Mermaid

When a file has nodes without `@shape` lines (pasted from a README, or hand edited), they are laid out automatically with a basic layered (Sugiyama-style) layout: nodes are ranked by longest path along the flowchart direction (counting edges inside kept statements too), ordered within each rank by their parents' average position, spaced by cell size and snapped to the grid, and each rank is centred across the widest. Cycles are broken at the edge that closes them. There is no crossing minimisation, so a long edge can cross a box in between; the layout is a starting point to rearrange.
