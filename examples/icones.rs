//! The icon of Glove Forms for the package: the one Glove draws (glove-paint), as PNG
//! files of the hicolor theme, for the menus of any desktop.
//!   cargo run --release --example icones -- DIR    (DIR/hicolor/<n>x<n>/apps/glove-forms.png)
use glove_ui::paint::{draw::Canvas, icons, Fonts};
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("usage: icones DIR"));
    let fonts = Fonts::load_system().expect("no system font");
    for n in [16u32, 22, 24, 32, 48, 64, 96, 128, 256, 512] {
        let out = dir.join(format!("hicolor/{n}x{n}/apps"));
        std::fs::create_dir_all(&out).unwrap();
        let mut c = Canvas::new(n as f32, n as f32, 1.0).expect("canvas");
        icons::draw(&mut c, &fonts, icons::Icon::Window, 0.0, 0.0, n as f32, None);
        c.pm.save_png(out.join("glove-forms.png")).unwrap();
    }
    println!("{}", dir.display());
}
