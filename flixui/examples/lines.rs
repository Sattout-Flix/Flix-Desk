//! Where SkParagraph puts the baseline of a line, against where the browser puts it.
use flixui::style::{LineHeight, Style};
use flixui::text::{Fonts, Piece};
use std::rc::Rc;
fn main() {
    let fonts = Fonts::new(&[("Archivo", include_bytes!("../../ui/fonts/Regular.ttf")), ("Archivo", include_bytes!("../../ui/fonts/Bold.ttf"))]);
    for (size, lh, words) in [(15.5f32, 1.5f32, "Taskbar"), (15.5, 1.5, "حجم شريط المهام"), (18.0, 1.35, "46 px"), (13.0, 1.5, "يعمل")] {
        let style = Style { font_family: Rc::new(vec!["Archivo".into(), "Segoe UI".into()]), font_size: size, line_height: LineHeight::Number(lh), rtl: true, ..Style::default() };
        let key = fonts.paragraph(&style, &[Piece::Words(words, &style, None)], false, 0.9);
        let fs = size * 0.9;
        let browser = (lh * fs - 1.088 * fs) / 2.0 + 0.878 * fs;
        fonts.with(key, 1000.0, |p| {
            let m = &p.get_line_metrics()[0];
            println!("{words:16} {size}px x{lh}: skia baseline {:.2} height {:.2} (ascent {:.2} descent {:.2}); browser baseline {:.2} height {:.2}", m.baseline, m.height, m.ascent, m.descent, browser, lh * fs);
        });
    }
}
