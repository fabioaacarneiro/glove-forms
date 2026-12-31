//! Glove Forms (`gforms`): the designer of the screens of Glove apps (`.gform`).
//!
//! Three modes, as in Android Studio: Code (the XML), Split (the XML beside the screen) and
//! Design (the palette, the tree, the screen with its rules and the attributes). All edit the
//! same text, with one undo; each change of the designer touches only its place, so the XML
//! stays the person's, and Glove Code opens the same file. The designer itself is in glove-ui
//! (`glove_ui::designer`), where Glove Code takes it for the tab of a `.gform`.
//!   gforms [screen.gform]

use glove_config::tr;
use glove_ui::designer::xml::{XmlColors, XmlDeco};
use glove_ui::designer::{Panels, Studio};
use glove_ui::code::CodeDoc;
use glove_ui::menu::{Menu, MenuItem};
use glove_ui::paint::Fonts;
use glove_ui::paint::draw::{rgba, rrect, solid};
use glove_ui::{App, Choice, CodeColors, CodeLook, CodeViewState, FileBrowser, Rect, Ui, WindowOptions, run};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const TOOLBAR_H: f32 = 44.0;
const NEW_SCREEN: &str = "<screen title=\"New screen\" width=\"480\" height=\"360\" padding=\"0\">\n  <constraints width=\"fill\" height=\"fill\">\n    <title id=\"heading\" text=\"Nova tela\" top=\"parent.top\" start=\"parent.start\" margin-top=\"16\" margin-start=\"16\"/>\n  </constraints>\n</screen>\n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Code,
    Split,
    Design,
}

struct Designer {
    path: Option<PathBuf>,
    src: String,
    undo: Vec<String>,
    redo: Vec<String>,
    /// The last edit (a key: typing in the same field, a drag) is one undo with the next.
    last_edit: Option<(usize, String)>,
    saved: String,
    mtime: Option<SystemTime>,
    changed_outside: bool,
    sheet: Option<(FileBrowser, bool)>,
    notice: Option<String>,
    notice_at: std::time::Instant,
    studio: Studio,
    mode: Mode,
    doc: CodeDoc,
    view: CodeViewState,
    mono: Fonts,
    /// The code editor has the keyboard (Delete and the arrows are its).
    code_focus: bool,
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

impl Designer {
    fn new(path: Option<PathBuf>, mono: Fonts) -> Self {
        let src = match &path {
            Some(p) if p.exists() => std::fs::read_to_string(p).unwrap_or_default(),
            _ => NEW_SCREEN.to_string(),
        };
        let mut studio = Studio::new();
        studio.sync(&src);
        Designer {
            mtime: path.as_deref().and_then(mtime),
            path,
            saved: src.clone(),
            doc: CodeDoc::new(&src),
            src,
            undo: Vec::new(),
            redo: Vec::new(),
            last_edit: None,
            changed_outside: false,
            sheet: None,
            notice: None,
            notice_at: std::time::Instant::now(),
            studio,
            mode: Mode::Design,
            view: CodeViewState::default(),
            mono,
            code_focus: false,
        }
    }

    /// A new text (from the designer or the code), with its undo.
    fn apply(&mut self, text: String, coalesce: Option<(usize, String)>, from_code: bool) {
        if text == self.src {
            return;
        }
        if coalesce.is_none() || coalesce != self.last_edit {
            self.undo.push(self.src.clone());
            if self.undo.len() > 300 {
                self.undo.remove(0);
            }
        }
        self.last_edit = coalesce;
        self.redo.clear();
        self.src = text;
        if !from_code {
            self.doc.replace_all(&self.src);
        }
    }

    fn restore(&mut self, text: String) {
        self.src = text;
        self.last_edit = None;
        self.doc.replace_all(&self.src);
        self.studio.sync(&self.src);
    }

    fn undo(&mut self) {
        if let Some(t) = self.undo.pop() {
            self.redo.push(self.src.clone());
            self.restore(t);
        }
    }

    fn redo(&mut self) {
        if let Some(t) = self.redo.pop() {
            self.undo.push(self.src.clone());
            self.restore(t);
        }
    }

    fn say(&mut self, m: String) {
        self.notice = Some(m);
        self.notice_at = std::time::Instant::now();
    }

    fn dirty(&self) -> bool {
        self.src != self.saved
    }

    fn save(&mut self) {
        match &self.path {
            Some(p) => match std::fs::write(p, &self.src) {
                Ok(()) => {
                    self.saved = self.src.clone();
                    self.mtime = mtime(p);
                    self.changed_outside = false;
                    self.doc.mark_saved();
                    self.say(tr!("Salvo.").to_string());
                }
                Err(e) => self.say(tr!("Não deu para salvar: {}", e).to_string()),
            },
            None => self.sheet = Some((FileBrowser::save(None, tr!("tela.gform")), true)),
        }
    }

    fn reload(&mut self) {
        let Some(p) = self.path.clone() else { return };
        let p = p.as_path();
        if let Ok(t) = std::fs::read_to_string(p) {
            if t != self.src {
                self.undo.push(self.src.clone());
                self.redo.clear();
                self.restore(t.clone());
            }
            self.saved = t;
            self.mtime = mtime(p);
            self.changed_outside = false;
        }
    }

    fn open_in_code(&mut self) {
        match &self.path {
            Some(p) => {
                if std::process::Command::new("gcode").arg(p).spawn().is_err() {
                    self.say(tr!("O Glove Code não está instalado.").to_string());
                }
            }
            None => self.say(tr!("Salve a tela antes de abri-la no Glove Code.").to_string()),
        }
    }

    fn command(&mut self, c: &str) {
        match c {
            "new" => {
                if !self.dirty() {
                    let mono = std::mem::replace(&mut self.mono, Fonts::load_mono().expect("fonte monoespaçada"));
                    *self = Designer::new(None, mono);
                } else {
                    let _ = std::process::Command::new(std::env::current_exe().unwrap_or_else(|_| "gforms".into())).spawn();
                }
            }
            "open" => self.sheet = Some((FileBrowser::open(self.path.as_ref().and_then(|p| p.parent().map(Path::to_path_buf)), &["gform"]), false)),
            "save" => self.save(),
            "save_as" => self.sheet = Some((FileBrowser::save(self.path.as_ref().and_then(|p| p.parent().map(Path::to_path_buf)), &self.path.as_ref().and_then(|p| p.file_name()).map_or_else(|| tr!("tela.gform").to_string(), |n| n.to_string_lossy().into_owned())), true)),
            "undo" => self.undo(),
            "redo" => self.redo(),
            "delete" => self.studio.delete_sel(),
            "test" => {
                let on = !self.studio.testing;
                self.studio.set_testing(on);
                if self.mode == Mode::Code {
                    self.mode = Mode::Design;
                }
            }
            "infer" => self.studio.infer(None),
            "zoom_in" => self.studio.zoom("in"),
            "zoom_out" => self.studio.zoom("out"),
            "zoom_actual" => self.studio.zoom("actual"),
            "zoom_fit" => self.studio.zoom("fit"),
            "rulers" => self.studio.rulers = !self.studio.rulers,
            "mode_code" => self.mode = Mode::Code,
            "mode_split" => self.mode = Mode::Split,
            "mode_design" => self.mode = Mode::Design,
            "code" => self.open_in_code(),
            _ => {}
        }
    }

    fn toolbar(&mut self, ui: &mut Ui, w: f32) {
        let t = ui.theme.clone();
        ui.c.fill_rect(0.0, TOOLBAR_H - 1.0, w, 1.0, &solid(t.separator));
        let mut cmd = None;
        ui.area(Rect::new(12.0, 9.0, w - 24.0, 28.0), |ui| {
            ui.horizontal(|ui| {
                ui.spacing(6.0);
                if ui.button(tr!("Abrir…")) {
                    cmd = Some("open");
                }
                if ui.button(tr!("Salvar")) {
                    cmd = Some("save");
                }
                ui.space(10.0);
                if ui.button(tr!("Desfazer")) {
                    cmd = Some("undo");
                }
                if ui.button(tr!("Refazer")) {
                    cmd = Some("redo");
                }
                ui.space(10.0);
                if ui.button(tr!("Abrir no Glove Code")) {
                    cmd = Some("code");
                }
            });
        });
        // The modes on the right, as in Android Studio; trying the screen beside them.
        let modes = [tr!("Código"), tr!("Dividido"), tr!("Desenho")];
        let mw = ui.segmented_text_width(&modes);
        let cur = match self.mode {
            Mode::Code => 0,
            Mode::Split => 1,
            Mode::Design => 2,
        };
        let mut pick = None;
        ui.area(Rect::new(w - 12.0 - mw, 9.0, mw, 28.0), |ui| pick = ui.segmented_text(&modes, Some(cur)));
        if let Some(k) = pick {
            cmd = Some(["mode_code", "mode_split", "mode_design"][k]);
        }
        if self.mode != Mode::Code {
            let tests = [tr!("Desenhar"), tr!("Testar")];
            let tw = ui.segmented_text_width(&tests);
            let mut tp = None;
            ui.area(Rect::new(w - 24.0 - mw - tw, 9.0, tw, 28.0), |ui| tp = ui.segmented_text(&tests, Some(self.studio.testing as usize)));
            if let Some(k) = tp {
                if (k == 1) != self.studio.testing {
                    cmd = Some("test");
                }
            }
        }
        if let Some(c) = cmd {
            self.command(c);
        }
    }

    fn code(&mut self, ui: &mut Ui, r: Rect) {
        let dark = ui.theme.dark;
        let colors = if dark { CodeColors::dark() } else { CodeColors::light() };
        let look = CodeLook {
            font: &self.mono,
            px: 13.0,
            line_height: 1.45,
            colors,
            line_numbers: true,
            highlight_line: true,
            show_whitespace: false,
            cursor_on: true,
            rulers: Vec::new(),
            indent_guides: true,
            wrap: None,
            minimap: false,
            sticky_scroll: false,
            folding: true,
            bracket_match: true,
        };
        let mut deco = XmlDeco { colors: XmlColors::new(dark) };
        // The undo is the window's (one for the code and the designer).
        let skip = |k: &glove_ui::ui::KeyPress| matches!(k.combo.as_str(), "Ctrl+Z" | "Ctrl+Shift+Z" | "Ctrl+Y" | "Ctrl+S" | "Ctrl+Shift+S" | "Ctrl+O" | "Ctrl+N");
        let resp = ui.code_view(&mut self.doc, &mut self.view, &look, &mut deco, &skip, r);
        self.code_focus = resp.focused;
        if resp.changed {
            let t = self.doc.text();
            self.apply(t, Some((usize::MAX, "code".into())), true);
        }
    }
}

impl App for Designer {
    fn ui(&mut self, ui: &mut Ui) {
        let (w, h) = (ui.c.w, ui.c.h);
        let name = self.path.as_ref().and_then(|p| p.file_name()).map_or_else(|| tr!("Sem título").to_string(), |n| n.to_string_lossy().into_owned());
        ui.set_title(&format!("{}{} — Glove Forms", if self.dirty() { "● " } else { "" }, name));
        let code_keys = self.code_focus && self.mode != Mode::Design;
        for k in ui.keys().to_vec() {
            match k.combo.as_str() {
                "Ctrl+S" => self.command("save"),
                "Ctrl+Shift+S" => self.command("save_as"),
                "Ctrl+O" => self.command("open"),
                "Ctrl+N" => self.command("new"),
                "Ctrl+1" => self.command("mode_code"),
                "Ctrl+2" => self.command("mode_split"),
                "Ctrl+3" => self.command("mode_design"),
                "Ctrl+T" => self.command("test"),
                "Ctrl+Z" if !ui.has_focus() => self.command("undo"),
                "Ctrl+Shift+Z" | "Ctrl+Y" if !ui.has_focus() => self.command("redo"),
                "Delete" | "BackSpace" if !ui.has_focus() && !code_keys && !self.studio.testing && self.mode != Mode::Code => self.command("delete"),
                "Escape" if !code_keys => self.studio.deselect(),
                _ => {}
            }
        }
        for a in ui.menu_actions().to_vec() {
            self.command(&a);
        }
        self.toolbar(ui, w);
        let body = Rect::new(0.0, TOOLBAR_H, w, h - TOOLBAR_H);
        // The `<style src>` of the screen are read from its folder.
        self.studio.set_dir(self.path.as_deref().and_then(Path::parent));
        match self.mode {
            Mode::Code => self.code(ui, body),
            Mode::Split => {
                let cw = (body.w * 0.42).round();
                self.code(ui, Rect::new(body.x, body.y, cw, body.h));
                ui.c.fill_rect(cw, body.y, 1.0, body.h, &solid(ui.theme.separator));
                let src = self.src.clone();
                if let Some(e) = self.studio.show(ui, Rect::new(cw + 1.0, body.y, body.w - cw - 1.0, body.h), &src, Panels { left: false, right: true }) {
                    self.apply(e.text, e.coalesce, false);
                }
            }
            Mode::Design => {
                let src = self.src.clone();
                if let Some(e) = self.studio.show(ui, body, &src, Panels { left: true, right: true }) {
                    self.apply(e.text, e.coalesce, false);
                }
            }
        }
        if ui.mouse_released() {
            // A drag or a typing ends: the next change is a new step of undo.
            if !matches!(&self.last_edit, Some((_, k)) if k == "code") {
                self.last_edit = None;
            }
        }
        if let Some(m) = self.studio.notice.take() {
            self.say(m);
        }
        // The file changed on disk (saved in Glove Code): it comes back here when nothing
        // is waiting to be saved; otherwise a notice.
        let msg = if self.changed_outside { Some(tr!("O arquivo mudou fora do Glove Forms.").to_string()) } else { self.notice.clone() };
        if let Some(m) = msg {
            let mw = ui.fonts.measure(&m, 12.0, false) + 28.0 + if self.changed_outside { 110.0 } else { 0.0 };
            let r = Rect::new((w - mw) / 2.0, h - 46.0, mw, 32.0);
            ui.c.fill(rrect(r.x, r.y, r.w, r.h, 8.0), &solid(rgba(30, 30, 34, 230)));
            ui.fonts.draw(ui.c, &m, r.x + 14.0, r.y + 20.5, 12.0, false, rgba(255, 255, 255, 255));
            if self.changed_outside {
                let mut again = false;
                ui.area(Rect::new(r.x + r.w - 106.0, r.y + 4.0, 100.0, 24.0), |ui| again = ui.small_button(tr!("Recarregar")));
                if again {
                    self.reload();
                }
            } else if ui.mouse_pressed() {
                self.notice = None;
            }
        }
        // The file sheet (open, save as).
        if let Some((fb, saving)) = &mut self.sheet {
            let saving = *saving;
            if let Some(c) = ui.file_sheet(fb) {
                if let Choice::Picked(p) = c {
                    if saving {
                        let p = if p.extension().is_none() { p.with_extension("gform") } else { p };
                        self.path = Some(p);
                        self.sheet = None;
                        self.save();
                    } else if self.dirty() {
                        let _ = std::process::Command::new(std::env::current_exe().unwrap_or_else(|_| "gforms".into())).arg(&p).spawn();
                    } else {
                        let mono = std::mem::replace(&mut self.mono, Fonts::load_mono().expect("fonte monoespaçada"));
                        let mode = self.mode;
                        *self = Designer::new(Some(p), mono);
                        self.mode = mode;
                    }
                }
                self.sheet = None;
            }
        }
    }

    fn tick(&self) -> Option<Duration> {
        Some(Duration::from_millis(if self.path.is_some() { 1000 } else { 3000 }))
    }

    fn on_tick(&mut self) {
        // "Salvo." and the like go away by themselves.
        if self.notice.is_some() && self.notice_at.elapsed() > Duration::from_secs(3) {
            self.notice = None;
        }
        let Some(p) = &self.path else { return };
        let m = mtime(p);
        if m.is_some() && m != self.mtime {
            if self.dirty() {
                self.changed_outside = true;
                self.mtime = m;
            } else {
                self.reload();
            }
        }
    }

    fn tick_redraw(&mut self) -> bool {
        true
    }

    fn menus(&self) -> Vec<Menu> {
        let item = |id: &str, label: &str, k: &str| MenuItem::new(id, label, k);
        vec![
            Menu::new(
                tr!("Arquivo"),
                vec![
                    item("new", tr!("Nova Tela"), "Ctrl+N"),
                    item("open", tr!("Abrir…"), "Ctrl+O"),
                    MenuItem::Separator,
                    item("save", tr!("Salvar"), "Ctrl+S"),
                    item("save_as", tr!("Salvar Como…"), "Ctrl+Shift+S"),
                    MenuItem::Separator,
                    item("code", tr!("Abrir no Glove Code"), ""),
                ],
            ),
            Menu::new(tr!("Editar"), vec![item("undo", tr!("Desfazer"), "Ctrl+Z"), item("redo", tr!("Refazer"), "Ctrl+Shift+Z"), MenuItem::Separator, item("delete", tr!("Apagar"), "Delete")]),
            Menu::new(
                tr!("Tela"),
                vec![
                    item("mode_code", tr!("Código"), "Ctrl+1"),
                    item("mode_split", tr!("Dividido"), "Ctrl+2"),
                    item("mode_design", tr!("Desenho"), "Ctrl+3"),
                    MenuItem::Separator,
                    item("test", tr!("Desenhar ou Testar"), "Ctrl+T"),
                    item("infer", tr!("Inferir Regras"), ""),
                    MenuItem::submenu(tr!("Organizar"), self.studio.organize_items()),
                    MenuItem::Separator,
                    // Without the shortcuts in the menu: the keys are the designer's (Ctrl+=,
                    // Ctrl+−, Ctrl+0), and a menu with them would take them twice.
                    item("zoom_in", tr!("Aumentar o Zoom (Ctrl+=)"), ""),
                    item("zoom_out", tr!("Diminuir o Zoom (Ctrl+−)"), ""),
                    item("zoom_actual", tr!("Tamanho Real (100%)"), ""),
                    item("zoom_fit", tr!("Ajustar à Vista (Ctrl+0)"), ""),
                    item("rulers", tr!("Réguas"), "").checked(self.studio.rulers),
                ],
            ),
        ]
    }
}

fn main() {
    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("--version") => {
            println!("gforms {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("--help" | "-h") => {
            println!("{}", tr!("uso: gforms [tela.gform]"));
            return;
        }
        _ => {}
    }
    let path = arg.map(|a| std::fs::canonicalize(&a).unwrap_or_else(|_| PathBuf::from(a)));
    let Some(mono) = Fonts::load_mono() else {
        eprintln!("{}", tr!("gforms: nenhuma fonte monoespaçada no sistema"));
        return;
    };
    let opts = WindowOptions { title: "Glove Forms".into(), app_id: "glove.Forms".into(), size: (1280, 800), fixed: false, min_size: Some((960, 560)) };
    if let Err(e) = run(opts, Designer::new(path, mono)) {
        eprintln!("{e}");
    }
}
