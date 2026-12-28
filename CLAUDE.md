# Glove Forms

- The designer of the screens of Glove apps (`.gform`), binary `gforms`, in its own repository (like Glove Code).
- The format and its loader are in glove-ui (`ui/crates/ui/src/form.rs`): a tag or attribute goes there first.
- The designer itself (the Studio, its text edits, the XML colors) is `glove_ui::designer` in glove-ui, so
  the `.gform` tab of Glove Code uses the same one; this repo is the window (`src/main.rs`): the modes Code /
  Split / Design, undo, files, menus.
- The designer never rewrites the file from a tree: every change is a text edit in place
  (`ui/crates/ui/src/designer/edit.rs`), so the comments, the order and the indentation of the person stay.
- The format is English-canonical (`<screen>`, `top="logo.bottom"`); Portuguese names are aliases read by
  `glove_layout::vocab`. New tags/attributes/values are English only. Docs: `docs/designer.md` here and
  `ui/docs/gform.md`; keep both up to date with every feature.
- glove-ui is the submodule `ui` (default branch `main`).
- Texts in the code in Portuguese, translated in `locales/en.po`.
- Visual tests only in the hidden session of the Glove repository (`../glove/target/hidden-session`).
- Release: bump `version` in Cargo.toml, tag `vX.Y.Z`; CI publishes the .deb on the release, and Glove OS
  takes it into its apt by `glove_forms_version` in its `glove-setup-tool.sh`.
