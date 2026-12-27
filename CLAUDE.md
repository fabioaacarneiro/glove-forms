# Glove Forms

- The designer of the screens of Glove apps (`.gform`), binary `gforms`, in its own repository (like Glove Code).
- The format and its loader are in glove-ui (`ui/crates/ui/src/form.rs`): a tag or attribute goes there first.
- The designer never rewrites the file from a tree: every change is a text edit in place (`src/edit.rs`),
  so the comments, the order and the indentation of the person stay. Keep it so.
- glove-ui is the submodule `ui` (default branch `main`).
- Texts in the code in Portuguese, translated in `locales/en.po`.
- Visual tests only in the hidden session of the Glove repository (`../glove/target/hidden-session`).
- Release: bump `version` in Cargo.toml, tag `vX.Y.Z`; CI publishes the .deb on the release, and Glove OS
  takes it into its apt by `glove_forms_version` in its `glove-setup-tool.sh`.
