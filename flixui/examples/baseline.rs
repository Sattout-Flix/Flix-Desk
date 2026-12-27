//! Where SkParagraph's glyphs land when the paragraph is painted a fraction of a
//! pixel lower each time: the rows of ink, to set beside Chromium's.
use flixui::style::{LineHeight, Style};
use flixui::text::{Fonts, Piece};
use flixui::values::Color;
use skia_safe::{surfaces, Color as SkColor};
use std::rc::Rc;

fn main() {
    let fonts = Fonts::new(&[("Archivo", include_bytes!("../../ui/fonts/Regular.ttf")), ("Archivo", include_bytes!("../../ui/fonts/Bold.ttf"))]);
    let cases = [(15.0f32, 400u16, "HHHH"), (13.0, 700, "HHHH"), (15.5, 700, "HHHH"), (13.5, 400, "HHHH"), (18.0, 700, "HHHH"), (15.0, 400, "HHHH كل شيء"), (13.0, 700, "HHHH شكل")];
    for (size, weight, words) in cases {
        let style = Style { font_family: Rc::new(vec!["Archivo".into(), "Segoe UI".into()]), font_size: size, font_weight: weight, line_height: LineHeight::Number(1.5), rtl: true, color: Color { r: 255.0, g: 255.0, b: 255.0, a: 1.0 }, ..Style::default() };
        let key = fonts.paragraph(&style, &[Piece::Words(words, &style, None)], false, 0.9);
        let lines = fonts.lines(key);
        let skia = fonts.with(key, 400.0, |p| p.get_line_metrics()[0].baseline).unwrap_or(0.0);
        println!("{words} {size}px {weight}: browser baseline {} line {}; skia baseline {skia:.3}", lines.baseline, lines.height);
        for tenth in [0, 4, 5, 9] {
            let top = 10.0 + tenth as f32 / 10.0;
            let mut surface = surfaces::raster_n32_premul((420, 50)).expect("surface");
            surface.canvas().clear(SkColor::BLACK);
            fonts.with(key, 400.0, |p| p.paint(surface.canvas(), (0.0, top)));
            let image = surface.image_snapshot();
            let info = image.image_info();
            let mut px = vec![0u8; (info.width() * info.height() * 4) as usize];
            image.read_pixels(&info, &mut px, (info.width() * 4) as usize, (0, 0), skia_safe::image::CachingHint::Allow);
            let rows: Vec<u32> = (0..info.height()).map(|y| (0..info.width()).map(|x| px[((y * info.width() + x) * 4) as usize] as u32).sum()).collect();
            let inked: Vec<usize> = rows.iter().enumerate().filter(|(_, &v)| v > 0).map(|(y, _)| y).collect();
            let most = rows.iter().enumerate().max_by_key(|(_, &v)| v).map(|(y, _)| y).unwrap_or(0);
            println!("  top {top:5.2}: skia baseline at {:6.2}, ink rows {}..{}, most ink in row {most}", top + skia as f32, inked.first().unwrap_or(&0), inked.last().unwrap_or(&0));
        }
    }
}
