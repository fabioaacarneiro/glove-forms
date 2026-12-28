# Glove Forms

The screen designer of the apps of [Glove OS](https://github.com/fabioaacarneiro/glove): `gforms`.

Screens are `.gform` files. They are XML in English (`<screen>`, `<constraints>`,
`<button text="…">`, `top="logo.bottom"`), and the Portuguese names of the first screens still
work as aliases. Apps read them with the same loader the designer uses (`glove_ui::form`, in
[glove-ui](https://github.com/fabioaacarneiro/glove-ui)). The app reaches each component by its
`id` and reacts to it in its own Rust code.

```
gforms [screen.gform]
```

It works like the layout editor of Android Studio:

- **Code, Split and Design** modes (Ctrl+1/2/3), and **Test** to use the screen for real
  (Ctrl+T).
- **`<constraints>`**: each side of a component has a circle. Drag the circle to the parent, to
  another component or to a guide to make a rule. Drag the component to change its margins or
  its bias, with snapping. The handles change its size, and the rules box sets the size mode
  (fixed, `wrap`, `match`, `fill`).
- **Organize** (the button, the right button or Screen ▸ Organize):
  - anchor to each side;
  - center, stretch;
  - align to the first (Shift+click selects more);
  - chains;
  - wrap in a column, a row, a stack or constraints;
  - clear the rules, infer the rules.
- **Preview** at the Android size classes, or at any size by dragging the corner. There is also
  a right-to-left preview.
- **Warnings** for a missing anchor or a circle of rules, each with **Fix**.
- **Undo** in one step per drag. Every change touches only its place in the text.
- The same designer is in the **`.gform` tab of Glove Code**, with the same three modes.

Documentation:
- [docs/designer.md](docs/designer.md): the designer, step by step;
- [docs/gform.md in glove-ui](https://github.com/fabioaacarneiro/glove-ui/blob/main/docs/gform.md):
  the format, every tag and attribute.

A new project with a screen ready: in Glove Code, File ▸ New Project ▸ Rust ▸ Glove Forms.

## Instalar

No Glove OS ele vem do repositório apt do sistema (`sudo apt install glove-forms`). Em outro
Debian/Ubuntu com Wayland, o `.deb` fica nas [releases](https://github.com/fabioaacarneiro/glove-forms/releases).

## Construir

```
git clone --recursive https://github.com/fabioaacarneiro/glove-forms
cd glove-forms
cargo run --release -- ui/crates/ui/examples/forms/cadastro.gform
sh packaging/deb.sh      # o .deb em pacotes/
```

Licença GPL-3.0-or-later.
