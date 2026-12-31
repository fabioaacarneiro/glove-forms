# Glove Forms: the designer guide

Glove Forms (`gforms`) draws the screens of Glove apps. It works the way the layout editor of
Android Studio does. You drop components on a screen, hold each side to the parent or to
another component, and the screen keeps its shape at any window size.

Every change is a change of the `.gform` text, and only of its place in the text. Comments, the
order of the attributes and your indentation stay as they were. For the format itself (each
tag, attribute and value), see
[docs/gform.md in glove-ui](https://github.com/fabioaacarneiro/glove-ui/blob/main/docs/gform.md).

```
gforms [screen.gform]
```

---

## 1. The window

```
┌───────────────────────────────────────────────────────────────────────────────┐
│ Open  Save   Undo  Redo   Open in Glove Code     [Design|Test] [Code|Split|Design] │
├────────────┬──────────────────────────────────────────────────┬──────────────┤
│ Palette    │ [From the file ▾] [Organize] [Infer rules] [ ] RTL │ <button>     │
│ (search)   │                                                  │ ┌──────────┐ │
│            │          ┌──── the screen ─────────┐             │ │ rules box│ │
│ Tree       │          │                         │             │ └──────────┘ │
│            │          └─────────────────────◢───┘             │ Attributes   │
│            │  warnings (with Fix)                             │ Layout       │
└────────────┴──────────────────────────────────────────────────┴──────────────┘
```

**Modes**, on the top right, as in Android Studio:
- **Code** (Ctrl+1): only the XML, with colors.
- **Split** (Ctrl+2): the XML on the left and the screen on the right. A change on either side
  shows on the other at once.
- **Design** (Ctrl+3): only the designer.

**Design / Test** (Ctrl+T): in Test mode the screen works for real. You can type in the fields,
click the buttons and switch the tabs.

The left panel:
- **Palette:** the components, grouped as Layout, Helpers, Text, Input and Others. Type in the
  search box to find one.
- **Tree:** every component of the file, inside its container. A click selects one, and a dot
  marks one with a warning.
- **The groups of the palette** open and close with a click on their title (a search shows
  them all). The triangle beside a container in the tree closes its children, and the title
  **Tree** closes the whole tree, so the palette gets the room.
- **Drag the right edge** of the panel to make it wider or narrower, and the line between the
  palette and the tree to give one more room than the other, as in the side panel of Glove
  Code.

The right panel:
- **Rules box:** shown for a component inside a `<constraints>` (see §3).
- **Attributes:** the component's own attributes.
- **Layout:** sizes, margins, padding, anchors, chains and weights.
- **Search attribute** filters both lists. **Delete** removes the component.

---

## 2. Adding components

- **Drag from the palette** to the screen:
  - in a `<constraints>`, the component goes where you drop it, already anchored to the top and
    the start of the parent with the margins of that point;
  - in a `<column>` or `<row>`, a blue line shows where it will go between the others.
- **Click in the palette** to add it to the selected container (or after the selected
  component).

A new screen (Ctrl+N) starts with a `<constraints>` that fills the window, as a new layout in
Android Studio does.

---

## 3. Placing by rules (inside `<constraints>`)

Select a component and it shows:
- **four circles, one on each side.** A filled circle has a rule, an empty one has none;
- **the rule lines** going to their targets, with the margin written on them (a zigzag line
  means a margin);
- **the corner handles**, to change the size.

### Anchor a side
1. Drag a circle.
2. The sides it can hold to light up: the edges of the parent, the sides of other components
   and the guides. The target under the pointer turns green.
3. Let go. The rule is made with the margin of where the component already is, so nothing
   jumps.
   - With one side held, the component keeps its distance from that side.
   - With both opposite sides held, it is held between them. Its place becomes the **bias**.

To **take a rule out**, click a filled circle.

**How a rule is drawn** (the same picture as Android Studio):

```
parent |------20------|\/\/\/\/\/\/\/\/[ Button ]
        the margin (fixed)  the spring (free room)
```

- From the target, the **margin** is a straight line with a bar at each end, and its number:
  a fixed length.
- What is left up to the component is a **spring**: room that is not fixed. It appears when
  the component is held between two rules that pull against each other (it is centered, or
  placed by its bias). A component held on one side only shows just the straight line.

### The edge of the parent and its padding
The green box drawn while you drag a circle is where `parent` starts: the inner edge of the
`<constraints>`. When the container has a `padding`, the band between that box and the
window is shaded green and labeled with its value (`padding 20`). A rule to the parent stops
at the box, not at the window.

To make the rules reach the window edge, as in Android Studio, use
**Organize ▸ Remove the padding of the container**. The padding moves into the margins of the
components held to the parent, so nothing moves on the screen, and from then on the parent's
edge is the window's. New screens and new projects already start with no padding.

### Move
Drag the component.
- With one anchor on an axis, the drag changes the margin.
- Held between two anchors, the drag changes the bias.
- Near an edge, a center or another component's side, it **snaps**, and a pink line shows
  where.
- With no anchor on an axis, the designer makes one to the parent.

### Size
Drag a corner handle to set a fixed size. In the rules box, click the line of an axis to
cycle its mode: the whole line across the box (the springs of the sides too) for the width,
the line down for the height. Under the pointer, the line gets thicker and the symbol takes
the color of the accent, and a tip says the mode now:

| Symbol | Mode | XML |
|---|---|---|
| straight lines | fixed | `width="120"` |
| arrows in | as big as the content | `width="wrap"` |
| springs | between the anchors | `width="match"` |
| arrows out | the whole parent | `width="fill"` |

To **undo a stretch**, use **Organize ▸ Stretch ▸ Width of the content** (or **Height of the
content**): the size goes back to `wrap` and the anchors stay. **Stretch** itself keeps the
anchors a component already has, and only holds to the parent the sides without one.

### The rules box
It is a picture of the component with its four sides, like the one in Android Studio:
- click a circle to add or remove the rule of that side (added rules go to the parent);
- type a margin in the field of each side;
- move the **bias** sliders to place a component held between two anchors. The value shows
  over the slider, and the marks at 0, 25, 50, 75 and 100% **hold the thumb**: let it go near
  one (within 3%) and it is exactly that one, so the middle is easy to hit. Dragging the
  component on the screen holds at the same marks.

---

## 4. Organize

To open the menu, use one of these:
- **Organize** in the bar over the screen;
- the **right button** on a component;
- the menu bar: **Screen ▸ Organize**.

**Shift+click** selects more components. The first one stays the main selection: the others
align to it.

| Item | What it does |
|---|---|
| **Anchor to the parent ▸** Left / Right / Top / Bottom / All four sides | Holds that side to the edge of the parent, with the margin of where it is now. |
| **Center ▸** Horizontally / Vertically / Both | Puts the bias in the middle. The anchors and the **margins** the component has stay (the space it keeps from each side); a side without an anchor is held to the parent. |
| **Stretch ▸** Horizontally / Vertically | Sets the size to `match` between the anchors the component has; a side without one is held to the parent. The component fills the space and follows the window. |
| **Stretch ▸** Width / Height of the content | The way back: the size is `wrap` again, the anchors stay. |
| **Align to the first ▸** Left edges / Right edges / Top edges / Bottom edges / Horizontal centers / Vertical centers / Text baselines | Each other selected component gets the rule that puts its side on the same side of the first one (`start="name.start"`, `baseline="name"`…). |
| **Chain ▸** Horizontal or vertical: spread / spread-inside / packed | Links the selection to each other in both directions, in the order they are on the screen, with the ends held to the parent. The first one gets `chain-h` (or `chain-v`). |
| **Wrap in ▸** Column / Row / Stack / Constraints | Puts the selection inside a new container. In a `<constraints>`, the new container is held to the nearest edges of the parent, where the selection was. In a column, row or stack, the components lose their own rules and follow the container instead. The selection must be one after the other in the file (see the tree). |
| **Narrow screens (up to 599) ▸** Hide / Stretch / Put below the first | Writes `<set>` tags in the `<variant max-width="599">` of the screen (made at its end when it is not there): hide the selection on narrow screens, stretch it from edge to edge, or stack it below the first one. |
| **Remove the padding of the container** | The padding of the `<constraints>` goes into the margins of the components held to its edges. Nothing moves, and the rules then reach the edge of the container (the window). |
| **Clear the rules of the selection** | Takes out the anchors, margins, biases and chains of the selection. A `match` size becomes the size it had. |
| **Clear all the rules** | The same, for every component in every `<constraints>`. |
| **Infer rules** | Each component with no rule on an axis gets one: to the nearest component before it, or to the parent. The margin is the distance it has now. |

### Stacking: "one below the other"
Android has LinearLayout, and the `.gform` has `<column>` (vertical) and `<row>`
(horizontal). Select the components and use **Wrap in ▸ Column**. In a column:
- `spacing` sets the space between the children;
- `gravity` places them (`center`, `end`…);
- `weight` on a child shares the space left over;
- `align` on a child places it across the column.

`<stack>` puts the children one over the other, like the FrameLayout. Use it for a badge over a
picture or a button floating on a list.

---

## 5. Seeing other sizes and languages

- **The size menu** (`From the file`) offers:
  - the file's own size;
  - Compact 360×800, Medium 700×900 and Expanded 1280×800 (the size classes of Android);
  - Full HD.
- **The corner of the preview window** can be dragged to any size. The rules follow it, and
  the file does not change.
- **RTL** (right to left) lays the screen out as in Arabic or Hebrew: `start` and `end` change
  sides.

### Zoom and rulers
The screen opens **fitted**: the whole window in view, never above 100%. A Full HD screen is
shown smaller, not squeezed: its rules lay out at its real size.

- **Zoom:** Ctrl with the wheel (or two fingers pinching on the touchpad) zooms about the
  pointer: the point under it stays in place. Ctrl+= and Ctrl+− step through 25%, 33%, 50%,
  67%, 75%, 100%, 125%, 150%, 200%, 300%, 400% and 800% (10% the least). Ctrl+0 fits again.
- **The zoom box**, in the lower right corner of the view: − and +, the percentage (a click
  goes to 100%) and **Fit**. The same items are in the **Screen** menu.
- **Moving the view** when the screen is larger than it: the wheel (Shift with the wheel: to the
  sides), or drag with the middle button.
- **The rulers**, along the top and the left, count points of the screen from its corner (0 is
  the edge of the window, under the title bar). The span of the selection is marked on them in
  the color of the accent, and a line follows the pointer. **Screen ▸ Rulers** hides them.
- Everything works zoomed: selecting, dragging, the anchors, and the Test mode (the fields,
  the lists).

### Variants
A screen can have other values for other sizes (`<variant>`, the alternative layouts of
Android; see §10 of the format). The bar over the screen says which variant holds at the size
of the preview: pick **Compact** to see the narrow one. Editing in the designer always
changes the base attributes. To change a variant, use **Organize ▸ Narrow screens** or write
its `<set>` tags in the code.

## 5b. Menus

The menus of the app go in the menu bar of Glove, at the top of the screen, not inside the
window. The designer draws that bar **above the preview window**:
- the name of the app (the title of the screen), in bold;
- the menus of the file, in their order;
- Window;
- a **+**.

What you see is what the app gets. The parts Glove puts by itself are shown faded: About, Hide
and Quit in the menu of the app, and Minimize and Zoom in Window. Shortcuts are written ⌃⇧S, as
in the bar.

### Making menus

- **The first menu.** Click the **+** of the bar and pick **Menu**. The `<menubar>` is created
  with it, holding a first item.
- **A menu of the bar.** **+ ▸ Menu** again, or **Menu da barra** in the palette.
- **Items in the menu of the app or in Window.** Open it on the bar and use **+ Item** at its
  bottom, or pick **+ ▸ Item no menu do app / Item no menu Janela**. The `<menu role="app">`
  or `role="window"` is made for you.
- **Inside an open menu.** The row at its bottom puts an **Item**, a **Submenu** (with a first
  item) or a **Separator**. The new part is selected.
- **From the palette.** The **Menus** group of the palette does the same: the part goes into
  the selected menu, or after the selected item.

### Changing them

- **Open and select.** Click a title to open its menu. Click a row to select it, and a submenu
  opens beside its row. A part selected in the tree or in a warning opens its menus too.
- **The attributes panel** shows only what matters for the part:
  - an item: text, id, shortcut, kind (plain or with a mark), shown, can be chosen;
  - a menu: title, id, shown, can be chosen; a menu of the bar also has its role.
  - To set the shortcut, click its field and press the keys. **×** takes it out.
- **The id follows the text.** A new item is `item`, `item2`…; as you type its text, the id
  becomes `export_pdf` from "Export PDF". Once you write an id of your own, it stays.
- **"No código"** shows the calls for that item: `form.clicked("save")`, `form.checked(…)`,
  `form.set(…, "enabled", "no")`.
- **Order.** Drag a row up or down; a line shows where it goes. Drag it over another title to
  drop it in that menu. Menus of the bar are dragged sideways. The keys and the right button do
  the same (below).
- **Right button on a part:** move up/down (or left/right on the bar), move to another menu,
  duplicate, delete.

| Key (a part of the menus selected) | Does |
|---|---|
| ↑ ↓ (← → on the bar) | Selects the one before or after |
| → on a submenu (↓ on the bar) | Goes into it |
| ← in a submenu | Back to the submenu row |
| Alt with the arrows | Moves it |
| Ctrl+D, Ctrl+C / Ctrl+V, Delete | Duplicate, copy and paste, delete |

### In Test

The bar works:
- a title opens its menu;
- a submenu opens under the pointer;
- choosing an item is what `form.clicked(id)` sees in the app, and an item with a mark
  changes it.

The status line says which item was chosen and its id. In Test, disabled and hidden parts look
and act as in the app.

The warnings of the menus are in section 6.

### A window of a fixed size, a window that grows

A screen with `resizable="no"` is shown at the size of its file: the box of sizes says "Tamanho
fixo", and the corner of the window cannot be dragged (the app cannot be resized either). A screen
with `resize="scale"` grows as a whole when the corner is dragged: the keys and the letters with
the window, as in the app.

### The properties box

An attribute with known values is not typed:

- Yes/no, visibility, `resize`, the chains, the orientation and the side of a barrier are a
  list to choose from. "—" takes the attribute out of the file, back to the default.
- The size (`wrap`, `fill`, `match`, a percent), the color and the alignment are a field with a
  ▾ list beside it. Choose a value from the list, or type another, such as a number or
  `#ff9f0a`.

## 5c. Style

A screen with a style (`<style src="../styles/main.css"/>`, see `.gform` §11c in glove-ui) is
drawn in the designer as the app draws it: the background of the screen, the colors, the round
keys, the sizes of the letters. The file is read from the folder of the screen: save a new
screen first. Change the `.css` in Glove Code (or in any editor) and save it: the designer draws
the screen again. The `:hover` and `:active` rules work in **Test**: move the mouse over a key
and press it. A mistake in the CSS shows the file and its line. The `class` of a component is in the
properties box with the other common attributes.

## 6. Warnings

The strip under the screen lists what the rules cannot place:
- a component with no anchor on an axis;
- an anchor to an id that does not exist;
- a wrong value;
- a circle of rules (A below B below A).

**Fix** infers the missing rules for that component. A click on a warning selects the component.

The menus have warnings of their own, and the parts with one get an orange dot on the bar and in
the menu:
- an empty menu;
- a loose separator;
- an item without an id;
- the same shortcut twice;
- a shortcut with Super, or a key that writes in the fields;
- a submenu inside a submenu;
- repeated or too long names;
- too many menus for the bar.

The app shows the menus without these faults. The list, and what the app does with each, is in
the format guide, `ui/docs/gform.md` §11b.

## 7. Glove Code

A `.gform` opened in Glove Code has the same three modes on top of the tab: Code, Split and
Design. Split is the default. It is the same designer, editing the text of the tab:
- one drag is one undo step (Ctrl+Z);
- the tab is marked as changed;
- Ctrl+S saves.

**Open in Glove Forms** opens the file in its own window.

In the Code and Split modes, the editor completes the `.gform` as you type, with no language
server needed:
- after `<`: the tags;
- after a blank inside a tag: the attributes that tag takes and does not have yet;
- inside the quotes: the values. Anchors get `parent.top` and `id.bottom` with the ids of the
  screen (after the dot, only the sides). Sizes get `wrap`, `fill`, `match`. You also get
  `yes`/`no`, the chain styles and the theme colors.

The keyboard goes to the designer when your last click was on it, and to the code otherwise.

A new project with a screen: **File ▸ New Project ▸ Rust ▸ Glove Forms**. The screen is
`screens/main.gform`, and the window takes its size from the `<screen>`.

## 8. Keys

| Key | Action |
|---|---|
| Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+Shift+S | New, open, save, save as |
| Ctrl+Z / Ctrl+Shift+Z (Ctrl+Y) | Undo / redo (one step per drag or per change of the menu) |
| Ctrl+1 / Ctrl+2 / Ctrl+3 | Code / Split / Design |
| Ctrl+T | Design or Test |
| Delete | Delete the selection (all of it) |
| Esc | Deselect |
| Shift+click | Add to (or remove from) the selection |
| ← → ↑ ↓ (Shift: 8 points) | Move the selection in a `<constraints>` (its margins or bias follow) |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy, cut and paste components (the text of their tags; repeated ids are dropped from the copy) |
| Ctrl+D | Duplicate the selection (the copy appears a little to the side) |
| Ctrl+= / Ctrl+− / Ctrl+0 | Zoom in / out / fit |
| Ctrl+wheel, pinch | Zoom about the pointer |
| Wheel, Shift+wheel, middle button dragged | Move the view |
| Right button | The Organize menu |

## 9. Old files in Portuguese

Screens written before the format became English (`<tela>`, `<botao texto="…">`,
`topo="pai.topo"`) open as they are. When the designer changes an attribute that is already in
the file, it keeps the name the file uses and writes the value in English. New attributes are
written in English. To convert a whole file at once:

```
python3 ui/tools/gform-en.py screens/main.gform
```
