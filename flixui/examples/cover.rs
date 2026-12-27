//! How much of a pixel Skia covers with a band 0.9 of a pixel high, drawn in the
//! ways an inset shadow can be: the space between two rounded boxes, a path, a rect.
use skia_safe::{surfaces, Color, ImageInfo, Paint, Path, PathFillType, RRect, Rect};

fn main() {
    for (name, info) in [("8888", ImageInfo::new_n32_premul((40, 40), None)), ("f16", ImageInfo::new((40, 40), skia_safe::ColorType::RGBAF16, skia_safe::AlphaType::Premul, None))] {
        for way in ["drrect", "path", "rect"] {
            let mut surface = surfaces::raster(&info, None, None).expect("surface");
            let canvas = surface.canvas();
            canvas.clear(Color::BLACK);
            let mut p = Paint::default();
            p.set_anti_alias(true);
            p.set_color(Color::WHITE);
            let pad = RRect::new_rect_xy(Rect::from_ltrb(5.0, 10.0, 35.0, 35.0), 6.0, 6.0);
            let hole = pad.with_offset((0.0, 0.9));
            let big = RRect::new_rect(Rect::from_ltrb(0.0, 0.0, 40.0, 40.0));
            canvas.save();
            canvas.clip_rrect(pad, skia_safe::ClipOp::Intersect, true);
            match way {
                "drrect" => canvas.draw_drrect(big, hole, &p),
                "path" => {
                    let mut b = skia_safe::PathBuilder::new();
                    b.add_rrect(big, None, None);
                    b.add_rrect(hole, None, None);
                    b.set_fill_type(PathFillType::EvenOdd);
                    let path: Path = b.detach();
                    canvas.draw_path(&path, &p)
                }
                _ => canvas.draw_rect(Rect::from_ltrb(5.0, 10.0, 35.0, 10.9), &p),
            };
            canvas.restore();
            let mut out = ImageInfo::new_n32_premul((40, 40), None);
            out = out.with_dimensions((40, 40));
            let mut px = vec![0u8; 40 * 40 * 4];
            surface.read_pixels(&out, &mut px, 160, (0, 0));
            let at = |x: usize, y: usize| px[(y * 40 + x) * 4];
            println!("{name} {way:6}: row 10 at x20 = {}, row 11 = {}", at(20, 10), at(20, 11));
        }
    }
}
