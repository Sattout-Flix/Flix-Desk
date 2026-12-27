//! Where SkParagraph's glyphs land when the paragraph is painted a tenth of a pixel
//! further right each time, to set beside Chromium's quarter pixels.
use flixui::style::{LineHeight, Style};
use flixui::text::{Fonts, Piece};
use flixui::values::Color;
use skia_safe::{surfaces, Color as SkColor};
use std::rc::Rc;

fn main() {
    let fonts = Fonts::new(&[("Archivo", include_bytes!("../../ui/fonts/Regular.ttf"))]);
    let style = Style { font_family: Rc::new(vec!["Archivo".into()]), font_size: 15.0, line_height: LineHeight::Number(1.5), color: Color { r: 255.0, g: 255.0, b: 255.0, a: 1.0 }, ..Style::default() };
    let key = fonts.paragraph(&style, &[Piece::Words("lllll", &style, None)], true, 0.9);
    for i in 0..10 {
        let left = 18.0 + i as f32 / 10.0;
        let mut surface = surfaces::raster_n32_premul((80, 30)).expect("surface");
        surface.canvas().clear(SkColor::BLACK);
        fonts.with(key, 100.0, |p| p.paint(surface.canvas(), (left, 2.0)));
        let image = surface.image_snapshot();
        let info = image.image_info();
        let mut px = vec![0u8; (info.width() * info.height() * 4) as usize];
        image.read_pixels(&info, &mut px, (info.width() * 4) as usize, (0, 0), skia_safe::image::CachingHint::Allow);
        let (mut s, mut sx, mut first) = (0f64, 0f64, None);
        for y in 0..info.height() {
            for x in 0..info.width() {
                let v = px[((y * info.width() + x) * 4) as usize] as f64;
                s += v;
                sx += v * x as f64;
                if v > 40.0 && first.map_or(true, |f| x < f) {
                    first = Some(x);
                }
            }
        }
        println!("left {left:.2}: ink centroid x {:.3}, first ink col {:?}", sx / s.max(1.0), first);
    }
}
