//! Glove Forms (`gforms`): the designer of the screens of Glove apps (`.gform`).
//!
//! The palette on the left, the screen in the middle (drawn by the same loader the apps use,
//! glove_ui::form) and the inspector on the right. Each change edits the text of the file in
//! its place (edit.rs): the XML stays the person's, and Glove Code opens the same file.
//!   gforms [screen.gform]

mod edit;

use edit::{Drop, is_container};
use glove_config::tr;
use glove_ui::form::{COMMON, Form, FormError, TAGS};
use glove_ui::menu::{Menu, MenuItem};
use glove_ui::paint::draw::{circle, rgba, rrect, solid};
use glove_ui::{App, Choice, FileBrowser, Rect, Ui, WindowOptions, run};
use glove_ui::Cursor;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const TOOLBAR_H: f32 = 44.0;
const PALETTE_W: f32 = 190.0;
const INSPECTOR_W: f32 = 290.0;
const NEW_SCREEN: &str = "<tela titulo=\"Nova tela\" largura=\"440\" altura=\"320\" margem=\"20\">\n  <titulo texto=\"Nova tela\"/>\n</tela>\n";

/// The palette: groups of (tag, name).
fn palette() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    vec![
        (tr!("Contêineres"), vec![("coluna", tr!("Coluna")), ("linha", tr!("Linha")), ("grade", tr!("Grade")), ("painel", tr!("Painel")), ("rolagem", tr!("Rolagem")), ("abas", tr!("Abas"))]),
        (tr!("Texto"), vec![("titulo", tr!("Título")), ("rotulo", tr!("Rótulo")), ("pequeno", tr!("Texto pequeno")), ("paragrafo", tr!("Parágrafo"))]),
        (
            tr!("Entrada"),
            vec![
                ("botao", tr!("Botão")),
                ("campo", tr!("Campo")),
                ("senha", tr!("Senha")),
                ("busca", tr!("Busca")),
                ("texto", tr!("Texto longo")),
                ("caixa", tr!("Caixa de marcar")),
                ("opcoes", tr!("Opções")),
                ("menu", tr!("Menu")),
                ("deslizante", tr!("Deslizante")),
                ("lista", tr!("Lista")),
            ],
        ),
        (tr!("Outros"), vec![("progresso", tr!("Progresso")), ("separador", tr!("Separador")), ("espaco", tr!("Espaço"))]),
    ]
}

enum Drag {
    /// A component of the palette being dragged.
    New(&'static str),
    /// A component of the screen (by where it starts in the text) pressed at a point: it
    /// starts to move after a few pixels.
    Press(usize, (f32, f32)),
    Move(usize),
    /// The width of a component (its start, the width at the press, the x of the press).
    Width(usize, f32, f32),
}

struct Designer {
    path: Option<PathBuf>,
    src: String,
    form: Option<Form>,
    error: Option<FormError>,
    /// The component selected: where it starts in the text.
    sel: Option<usize>,
    undo: Vec<String>,
    redo: Vec<String>,
    /// The last attribute edited (node start and name): typing in the same field is one undo.
    last_edit: Option<(usize, String)>,
    saved: String,
    mtime: Option<SystemTime>,
    changed_outside: bool,
    testing: bool,
    drag: Option<Drag>,
    /// The fields of the inspector for the selection (attribute → text).
    fields: HashMap<String, String>,
    fields_for: Option<usize>,
    sheet: Option<(FileBrowser, bool)>,
    notice: Option<String>,
    /// The height the screen used in the last frame: the window follows it without `altura`.
    content_h: f32,
    notice_at: std::time::Instant,
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

impl Designer {
    fn new(path: Option<PathBuf>) -> Self {
        let src = match &path {
            Some(p) if p.exists() => std::fs::read_to_string(p).unwrap_or_default(),
            _ => NEW_SCREEN.to_string(),
        };
        let mut d = Designer { mtime: path.as_deref().and_then(mtime), path, saved: src.clone(), src, form: None, error: None, sel: None, undo: Vec::new(), redo: Vec::new(), last_edit: None, changed_outside: false, testing: false, drag: None, fields: HashMap::new(), fields_for: None, sheet: None, notice: None, content_h: 0.0, notice_at: std::time::Instant::now() };
        d.reparse();
        d
    }

    fn reparse(&mut self) {
        match Form::parse(&self.src) {
            Ok(mut f) => {
                f.set_design(!self.testing);
                self.form = Some(f);
                self.error = None;
            }
            Err(e) => {
                self.form = None;
                self.error = Some(e);
            }
        }
        self.fields_for = None;
    }

    fn sel_index(&self) -> Option<usize> {
        let f = self.form.as_ref()?;
        let s = self.sel?;
        f.nodes().iter().position(|n| n.start == s)
    }

    /// A new text from an edit (with its undo).
    fn apply(&mut self, text: String, sel: Option<usize>, coalesce: Option<(usize, String)>) {
        if text == self.src {
            return;
        }
        if coalesce.is_none() || coalesce != self.last_edit {
            self.undo.push(self.src.clone());
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
        self.last_edit = coalesce;
        self.redo.clear();
        self.src = text;
        self.sel = sel;
        self.reparse();
    }

    fn undo(&mut self) {
        if let Some(t) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.src, t));
            self.last_edit = None;
            self.reparse();
            self.keep_sel();
        }
    }

    fn redo(&mut self) {
        if let Some(t) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.src, t));
            self.last_edit = None;
            self.reparse();
            self.keep_sel();
        }
    }

    /// The selection is lost when no component starts there any more.
    fn keep_sel(&mut self) {
        if self.sel_index().is_none() {
            self.sel = None;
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
                    self.say(tr!("Salvo.").to_string());
                }
                Err(e) => self.say(tr!("Não deu para salvar: {}", e).to_string()),
            },
            None => self.sheet = Some((FileBrowser::save(None, &tr!("tela.gform")), true)),
        }
    }

    fn reload(&mut self) {
        let Some(p) = &self.path else { return };
        if let Ok(t) = std::fs::read_to_string(p) {
            if t != self.src {
                self.undo.push(std::mem::replace(&mut self.src, t.clone()));
                self.redo.clear();
            }
            self.saved = t;
            self.mtime = mtime(p);
            self.changed_outside = false;
            self.reparse();
            self.keep_sel();
        }
    }

    /// Where the selection's new component goes: inside it when it is a container, after it
    /// otherwise, at the end of the screen without a selection.
    fn drop_for_click(&self) -> Drop {
        let (Some(f), Some(i)) = (self.form.as_ref(), self.sel_index()) else {
            let n = self.form.as_ref().map_or(0, |f| f.nodes()[0].children.len());
            return Drop { parent: 0, index: n };
        };
        let n = &f.nodes()[i];
        if is_container(&n.tag) {
            return Drop { parent: i, index: n.children.len() };
        }
        let p = n.parent.unwrap_or(0);
        let pos = f.nodes()[p].children.iter().position(|c| *c == i).map_or(0, |k| k + 1);
        Drop { parent: p, index: pos }
    }

    fn insert(&mut self, tag: &str, drop: Drop) {
        let Some(f) = &self.form else { return };
        let e = edit::insert(&self.src, f, drop, &edit::snippet(tag));
        self.apply(e.text, Some(e.start), None);
    }

    fn delete_sel(&mut self) {
        let (Some(f), Some(i)) = (self.form.as_ref(), self.sel_index()) else { return };
        if let Some(t) = edit::remove(&self.src, f, i) {
            self.apply(t, None, None);
        }
    }

    fn set_attr(&mut self, i: usize, key: &str, value: &str) {
        let Some(f) = &self.form else { return };
        let start = f.nodes()[i].start;
        let t = edit::set_attr(&self.src, f, i, key, value);
        self.apply(t, Some(start), Some((start, key.to_string())));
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
                    *self = Designer::new(None);
                } else {
                    let _ = std::process::Command::new(std::env::current_exe().unwrap_or_else(|_| "gforms".into())).spawn();
                }
            }
            "open" => self.sheet = Some((FileBrowser::open(self.path.as_ref().and_then(|p| p.parent().map(Path::to_path_buf)), &["gform"]), false)),
            "save" => self.save(),
            "save_as" => self.sheet = Some((FileBrowser::save(self.path.as_ref().and_then(|p| p.parent().map(Path::to_path_buf)), &self.path.as_ref().and_then(|p| p.file_name()).map_or_else(|| tr!("tela.gform").to_string(), |n| n.to_string_lossy().into_owned())), true)),
            "undo" => self.undo(),
            "redo" => self.redo(),
            "delete" => self.delete_sel(),
            "test" => {
                self.testing = !self.testing;
                self.drag = None;
                self.reparse();
            }
            "code" => self.open_in_code(),
            _ => {}
        }
    }

    /// The window around the screen, as the app will have it; gives the area of the screen.
    fn window(&self, ui: &mut Ui, r: Rect, title: &str, w: f32, h: f32) -> Rect {
        let t = ui.theme.clone();
        let bar = 26.0;
        let ww = w.min(r.w - 40.0).max(160.0);
        let wh = (h + bar).min(r.h - 40.0).max(80.0);
        let wr = Rect::new((r.x + (r.w - ww) / 2.0).round(), (r.y + 24.0).round(), ww, wh);
        ui.c.fill(rrect(wr.x + 2.0, wr.y + 4.0, wr.w, wr.h, 9.0), &solid(rgba(0, 0, 0, 40)));
        ui.c.fill(rrect(wr.x, wr.y, wr.w, wr.h, 8.0), &solid(t.body_a));
        ui.c.stroke(rrect(wr.x + 0.5, wr.y + 0.5, wr.w - 1.0, wr.h - 1.0, 8.0), &solid(t.separator), 1.0);
        ui.c.fill_rect(wr.x + 1.0, wr.y + bar, wr.w - 2.0, 1.0, &solid(t.separator));
        for (i, c) in [t.close, t.minimize, t.zoom].iter().enumerate() {
            ui.c.fill(circle(wr.x + 16.0 + i as f32 * 18.0, wr.y + bar / 2.0, 5.5), &solid(*c));
        }
        let title = ui.fonts.ellipsize(title, 12.5, true, wr.w - 140.0);
        let tw = ui.fonts.measure(&title, 12.5, true);
        ui.fonts.draw(ui.c, &title, wr.x + (wr.w - tw) / 2.0, wr.y + 17.0, 12.5, true, t.title_text);
        Rect::new(wr.x + 1.0, wr.y + bar + 1.0, wr.w - 2.0, wr.h - bar - 2.0)
    }

    /// Where something dropped at `p` goes, and the line that shows it.
    fn drop_at(&self, p: (f32, f32), body: Rect) -> Option<(Drop, Rect)> {
        let f = self.form.as_ref()?;
        let rects = f.rects();
        let nodes = f.nodes();
        // The deepest component under the pointer (the rects come from the outer to the inner).
        let Some(&(hit, hr)) = rects.iter().filter(|(_, r)| r.contains(p)).next_back() else {
            // The empty part of the window, below what is there: the end of the screen.
            let kids = &nodes[0].children;
            let last = kids.last().and_then(|c| rects.iter().find(|(k, _)| k == c)).map(|(_, r)| *r);
            let line = match last {
                Some(l) => Rect::new(l.x, l.y + l.h + 1.0, l.w.max(40.0), 2.0),
                None => Rect::new(body.x + 20.0, body.y + 20.0, body.w - 40.0, 2.0),
            };
            return Some((Drop { parent: 0, index: kids.len() }, line));
        };
        let horiz = |i: usize| matches!(nodes[i].tag.as_str(), "linha" | "grade");
        let rect_of = |i: usize| rects.iter().find(|(k, _)| *k == i).map(|(_, r)| *r);
        if is_container(&nodes[hit].tag) && nodes[hit].tag != "abas" {
            let kids = &nodes[hit].children;
            if kids.is_empty() {
                return Some((Drop { parent: hit, index: 0 }, Rect::new(hr.x, hr.y, hr.w, 2.0)));
            }
            // Among the children: before the first one past the pointer.
            for (k, &c) in kids.iter().enumerate() {
                let Some(cr) = rect_of(c) else { continue };
                let before = if horiz(hit) { p.1 < cr.y + cr.h && p.0 < cr.x + cr.w / 2.0 } else { p.1 < cr.y + cr.h / 2.0 };
                if before {
                    let line = if horiz(hit) { Rect::new(cr.x - 3.0, cr.y, 2.0, cr.h) } else { Rect::new(cr.x, cr.y - 3.0, cr.w.max(40.0), 2.0) };
                    return Some((Drop { parent: hit, index: k }, line));
                }
            }
            let last = rect_of(*kids.last()?)?;
            let line = if horiz(hit) { Rect::new(last.x + last.w + 1.0, last.y, 2.0, last.h) } else { Rect::new(last.x, last.y + last.h + 1.0, last.w.max(40.0), 2.0) };
            return Some((Drop { parent: hit, index: kids.len() }, line));
        }
        // On a component: before or after it, in its container.
        let parent = nodes[hit].parent?;
        let pos = nodes[parent].children.iter().position(|c| *c == hit)?;
        let after = if horiz(parent) { p.0 > hr.x + hr.w / 2.0 } else { p.1 > hr.y + hr.h / 2.0 };
        let line = match (horiz(parent), after) {
            (true, false) => Rect::new(hr.x - 3.0, hr.y, 2.0, hr.h),
            (true, true) => Rect::new(hr.x + hr.w + 1.0, hr.y, 2.0, hr.h),
            (false, false) => Rect::new(hr.x, hr.y - 3.0, hr.w.max(40.0), 2.0),
            (false, true) => Rect::new(hr.x, hr.y + hr.h + 1.0, hr.w.max(40.0), 2.0),
        };
        Some((Drop { parent, index: pos + after as usize }, line))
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
        // Designing or trying the screen, on the right.
        let modes = [tr!("Desenhar"), tr!("Testar")];
        let mw = ui.segmented_text_width(&modes);
        let mut pick = None;
        ui.area(Rect::new(w - 12.0 - mw, 9.0, mw, 28.0), |ui| pick = ui.segmented_text(&modes, Some(self.testing as usize)));
        if let Some(k) = pick {
            if (k == 1) != self.testing {
                cmd = Some("test");
            }
        }
        if let Some(c) = cmd {
            self.command(c);
        }
    }

    fn palette_ui(&mut self, ui: &mut Ui, r: Rect) {
        let t = ui.theme.clone();
        ui.c.fill_rect(r.x, r.y, r.w, r.h, &solid(t.list_bg));
        ui.c.fill_rect(r.x + r.w - 1.0, r.y, 1.0, r.h, &solid(t.separator));
        let mut y = r.y + 10.0;
        let mut add = None;
        for (group, items) in palette() {
            ui.fonts.draw(ui.c, &group.to_uppercase(), r.x + 14.0, y + 12.0, 10.5, true, t.text_dim);
            y += 18.0;
            for (tag, name) in items {
                let ir = Rect::new(r.x + 6.0, y, r.w - 12.0, 22.0);
                let hit = ui.hit(ir);
                if hit.hover {
                    ui.c.fill(rrect(ir.x, ir.y, ir.w, ir.h, 5.0), &solid(rgba(128, 128, 128, 40)));
                    ui.set_cursor(Cursor::Hand);
                }
                ui.fonts.draw(ui.c, name, ir.x + 10.0, ir.y + 15.5, 12.5, false, t.text);
                let tw = ui.fonts.measure(tag, 10.5, false);
                ui.fonts.draw(ui.c, tag, ir.x + ir.w - tw - 8.0, ir.y + 15.0, 10.5, false, t.text_dim);
                if hit.pressed && !self.testing {
                    self.drag = Some(Drag::New(tag));
                }
                if hit.clicked && !self.testing {
                    add = Some(tag);
                }
                y += 22.0;
            }
            y += 6.0;
        }
        // A click (without dragging out of the item): where the selection says.
        if let Some(tag) = add {
            if matches!(self.drag, Some(Drag::New(_)) | None) {
                self.drag = None;
                let d = self.drop_for_click();
                self.insert(tag, d);
            }
        }
    }

    fn canvas(&mut self, ui: &mut Ui, r: Rect) {
        let t = ui.theme.clone();
        ui.c.fill_rect(r.x, r.y, r.w, r.h, &solid(if t.dark { rgba(28, 28, 31, 255) } else { rgba(226, 227, 231, 255) }));
        if let Some(e) = &self.error {
            // The message of the parser ends with the place again ("… at 16:3"): once is enough.
            let m = e.msg.strip_suffix(&format!(" at {}:{}", e.line, e.col)).unwrap_or(&e.msg);
            let msg = tr!("O XML tem um erro na linha {}, coluna {}: {}", e.line, e.col, m).to_string();
            ui.area(Rect::new(r.x + 30.0, r.y + 30.0, r.w - 60.0, 120.0), |ui| {
                ui.heading(tr!("A tela não abre"));
                ui.small_wrapped(&msg);
                ui.space(8.0);
                if ui.button(tr!("Abrir no Glove Code")) {
                    self.open_in_code();
                }
            });
            return;
        }
        let Some(form) = self.form.as_mut() else { return };
        let root = &form.nodes()[0];
        let (w, h) = (root.attr("largura").and_then(|v| v.parse().ok()).unwrap_or(440.0), root.attr("altura").and_then(|v| v.parse().ok()).unwrap_or(self.content_h.max(120.0)));
        let title = form.title().to_string();
        let body = self.window(ui, r, &title, w, h);
        // The screen stays inside its window (what does not fit is cut, as in the app).
        let sc = ui.c.scale;
        let old_clip = ui.c.clip();
        let mut clip = [(body.x * sc).round() as i32, (body.y * sc).round() as i32, ((body.x + body.w) * sc).round() as i32, ((body.y + body.h) * sc).round() as i32];
        if let Some(o) = old_clip {
            clip = [clip[0].max(o[0]), clip[1].max(o[1]), clip[2].min(o[2]), clip[3].min(o[3])];
        }
        let p = ui.pointer();
        let over = body.contains(p);
        let form = self.form.as_mut().unwrap();
        if self.testing {
            ui.c.set_clip(Some(clip));
            let (_, ch) = ui.area_size(body, |ui| form.show(ui));
            ui.c.set_clip(old_clip);
            self.content_h = ch;
            return;
        }
        // The screen does not take the mouse while it is designed: the designer takes it.
        ui.reserve(body);
        ui.c.set_clip(Some(clip));
        let (_, ch) = ui.area_size(body, |ui| form.show(ui));
        ui.c.set_clip(old_clip);
        if (ch - self.content_h).abs() > 0.5 {
            self.content_h = ch;
            ui.redraw = true;
        }
        let sel = self.sel_index();
        let rects = self.form.as_ref().map(|f| f.rects().to_vec()).unwrap_or_default();
        let accent = t.accent;
        // The selection: its outline, and the handle of its width on the right.
        let mut handle = None;
        if let Some(i) = sel {
            if let Some((_, sr)) = rects.iter().find(|(k, _)| *k == i) {
                ui.c.stroke(rrect(sr.x - 2.5, sr.y - 2.5, sr.w + 5.0, sr.h + 5.0, 3.0), &solid(accent), 2.0);
                if i != 0 {
                    let hr = Rect::new(sr.x + sr.w + 1.0, sr.y + sr.h / 2.0 - 7.0, 6.0, 14.0);
                    ui.c.fill(rrect(hr.x, hr.y, hr.w, hr.h, 2.0), &solid(accent));
                    handle = Some((Rect::new(hr.x - 3.0, hr.y - 3.0, hr.w + 6.0, hr.h + 6.0), *sr));
                }
            }
        }
        // The component under the pointer.
        let under = rects.iter().filter(|(_, r)| r.contains(p)).next_back().copied();
        if over && self.drag.is_none() {
            if let Some((i, hr)) = under {
                if Some(i) != sel && i != 0 {
                    ui.c.stroke(rrect(hr.x - 1.5, hr.y - 1.5, hr.w + 3.0, hr.h + 3.0, 3.0), &solid(rgba(128, 128, 128, 160)), 1.0);
                }
            }
        }
        let on_handle = handle.is_some_and(|(h, _)| h.contains(p));
        if on_handle || matches!(self.drag, Some(Drag::Width(..))) {
            ui.set_cursor(Cursor::ColResize);
        }
        if ui.mouse_pressed() && self.drag.is_none() {
            if on_handle {
                let (_, sr) = handle.unwrap();
                self.drag = Some(Drag::Width(self.sel.unwrap_or(0), sr.w, p.0));
            } else if over {
                // The keyboard leaves the inspector: Delete and Ctrl+Z are for the screen.
                ui.drop_focus();
                match under {
                    Some((i, _)) => {
                        let start = self.form.as_ref().unwrap().nodes()[i].start;
                        self.sel = Some(start);
                        if i != 0 {
                            self.drag = Some(Drag::Press(start, p));
                        }
                    }
                    None => self.sel = None,
                }
            }
        }
        // A press that moves becomes a move.
        if let Some(Drag::Press(s, at)) = self.drag {
            if (p.0 - at.0).abs() + (p.1 - at.1).abs() > 5.0 {
                self.drag = Some(Drag::Move(s));
            }
        }
        // The width, live.
        if let Some(Drag::Width(s, w0, x0)) = self.drag {
            if let Some(i) = self.form.as_ref().and_then(|f| f.nodes().iter().position(|n| n.start == s)) {
                let nw = (w0 + p.0 - x0).round().max(20.0);
                if self.form.as_ref().unwrap().nodes()[i].attr("largura") != Some(&nw.to_string()) {
                    self.set_attr(i, "largura", &nw.to_string());
                }
            }
        }
        // Dragging something: where it would go.
        let dragging = matches!(self.drag, Some(Drag::New(_) | Drag::Move(_)));
        let target = if dragging && over { self.drop_at(p, body) } else { None };
        if let Some((_, line)) = target {
            ui.c.fill(rrect(line.x, line.y, line.w, line.h, 1.0), &solid(accent));
        }
        if ui.mouse_released() {
            match self.drag.take() {
                Some(Drag::New(tag)) => {
                    if let Some((d, _)) = target {
                        self.insert(tag, d);
                    }
                }
                Some(Drag::Move(s)) => {
                    if let (Some((d, _)), Some(f)) = (target, self.form.as_ref()) {
                        if let Some(i) = f.nodes().iter().position(|n| n.start == s) {
                            if let Some(e) = edit::move_node(&self.src, f, i, d) {
                                self.apply(e.text, Some(e.start), None);
                            }
                        }
                    }
                }
                _ => {}
            }
            self.last_edit = None;
        }
    }

    fn inspector(&mut self, ui: &mut Ui, r: Rect) {
        let t = ui.theme.clone();
        ui.c.fill_rect(r.x, r.y, r.w, r.h, &solid(t.list_bg));
        ui.c.fill_rect(r.x, r.y, 1.0, r.h, &solid(t.separator));
        let sel = self.sel_index().or(self.form.as_ref().map(|_| 0));
        let Some(i) = sel else { return };
        let Some(f) = self.form.as_ref() else { return };
        let n = f.nodes()[i].clone();
        let own: &[&str] = TAGS.iter().find(|(tg, _)| *tg == n.tag).map_or(&[], |(_, a)| a);
        let keys: Vec<&str> = own.iter().chain(COMMON.iter()).copied().filter(|k| !(n.tag == "tela" && matches!(*k, "visivel" | "ativo" | "dica"))).collect();
        if self.fields_for != Some(n.start) {
            self.fields = keys.iter().map(|k| (k.to_string(), n.attr(k).unwrap_or("").to_string())).collect();
            self.fields_for = Some(n.start);
        }
        let lw = 96.0;
        let mut change = None;
        let mut delete = false;
        ui.area(Rect::new(r.x + 16.0, r.y + 14.0, r.w - 32.0, r.h - 28.0), |ui| {
            ui.heading(&format!("<{}>", n.tag));
            ui.small(&tr!("Linha {} do arquivo", n.line));
            ui.space(8.0);
            ui.push_id(n.start, |ui| {
                for k in &keys {
                    let v = self.fields.entry(k.to_string()).or_default();
                    ui.form_row(k, lw, |ui| {
                        if ui.text_field(v, r.w - 32.0 - lw - 12.0) {
                            change = Some((k.to_string(), v.clone()));
                        }
                    });
                }
            });
            if i != 0 {
                ui.space(10.0);
                if ui.button(tr!("Apagar")) {
                    delete = true;
                }
            }
        });
        if let Some((k, v)) = change {
            self.set_attr(i, &k, &v);
            // The fields stay as typed (the text kept its start).
            self.fields_for = self.sel;
        }
        if delete {
            self.delete_sel();
        }
    }
}

impl App for Designer {
    fn ui(&mut self, ui: &mut Ui) {
        let (w, h) = (ui.c.w, ui.c.h);
        let name = self.path.as_ref().and_then(|p| p.file_name()).map_or_else(|| tr!("Sem título").to_string(), |n| n.to_string_lossy().into_owned());
        ui.set_title(&format!("{}{} — Glove Forms", if self.dirty() { "● " } else { "" }, name));
        for k in ui.keys().to_vec() {
            match k.combo.as_str() {
                "Ctrl+S" => self.command("save"),
                "Ctrl+Shift+S" => self.command("save_as"),
                "Ctrl+O" => self.command("open"),
                "Ctrl+N" => self.command("new"),
                "Ctrl+Z" if !ui.has_focus() => self.command("undo"),
                "Ctrl+Shift+Z" | "Ctrl+Y" if !ui.has_focus() => self.command("redo"),
                "Delete" | "BackSpace" if !ui.has_focus() && !self.testing => self.command("delete"),
                "Escape" => {
                    self.sel = None;
                    self.drag = None;
                }
                _ => {}
            }
        }
        for a in ui.menu_actions().to_vec() {
            self.command(&a);
        }
        self.toolbar(ui, w);
        let body = Rect::new(0.0, TOOLBAR_H, w, h - TOOLBAR_H);
        self.palette_ui(ui, Rect::new(0.0, body.y, PALETTE_W, body.h));
        let insp = Rect::new(w - INSPECTOR_W, body.y, INSPECTOR_W, body.h);
        let canvas = Rect::new(PALETTE_W, body.y, w - PALETTE_W - INSPECTOR_W, body.h);
        self.canvas(ui, canvas);
        ui.unreserved(|ui| self.inspector(ui, insp));
        // The component being dragged from the palette, beside the pointer.
        if let Some(Drag::New(tag)) = &self.drag {
            let p = ui.pointer();
            let label = format!("<{tag}>");
            let tw = ui.fonts.measure(&label, 12.0, false);
            ui.c.fill(rrect(p.0 + 12.0, p.1 + 8.0, tw + 16.0, 22.0, 5.0), &solid(ui.theme.accent));
            ui.fonts.draw(ui.c, &label, p.0 + 20.0, p.1 + 23.0, 12.0, false, rgba(255, 255, 255, 255));
            ui.redraw = true;
            if ui.mouse_released() {
                self.drag = None;
            }
        }
        if matches!(self.drag, Some(Drag::Move(_) | Drag::Width(..) | Drag::Press(..))) {
            ui.redraw = true;
        }
        // The file changed on disk (saved in Glove Code): it comes back here when nothing
        // is waiting to be saved; otherwise a notice.
        let msg = if self.changed_outside { Some(tr!("O arquivo mudou fora do Glove Forms.").to_string()) } else { self.notice.clone() };
        if let Some(m) = msg {
            let mw = ui.fonts.measure(&m, 12.0, false) + 28.0 + if self.changed_outside { 110.0 } else { 0.0 };
            let r = Rect::new(PALETTE_W + (canvas.w - mw) / 2.0, h - 46.0, mw, 32.0);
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
                        *self = Designer::new(Some(p));
                    }
                }
                self.sheet = None;
            }
        }
    }

    fn tick(&self) -> Option<Duration> {
        self.path.as_ref().map(|_| Duration::from_secs(1))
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
            Menu::new(tr!("Tela"), vec![item("test", tr!("Desenhar ou Testar"), "")]),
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
    let opts = WindowOptions { title: "Glove Forms".into(), app_id: "glove.Forms".into(), size: (1280, 800), fixed: false, min_size: Some((960, 560)) };
    if let Err(e) = run(opts, Designer::new(path)) {
        eprintln!("{e}");
    }
}
