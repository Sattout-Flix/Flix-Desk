//! How many shades of gray a line of words gets with each way Skia can draw it:
//! hinting, subpixel positions, edging, linear metrics.
use skia_safe::{font, surfaces, Color, Font, FontHinting, FontMgr, Paint};

fn main() {
    let mgr = FontMgr::new();
    let face = mgr.new_from_data(skia_safe::Data::new_copy(include_bytes!("../../ui/fonts/Regular.ttf")), None).expect("font");
    for (edging, name) in [(font::Edging::AntiAlias, "gray"), (font::Edging::SubpixelAntiAlias, "lcd")] {
        for hinting in [FontHinting::None, FontHinting::Normal] {
            for subpixel in [false, true] {
                let mut f = Font::from_typeface(face.clone(), 13.5);
                f.set_hinting(hinting);
                f.set_subpixel(subpixel);
                f.set_edging(edging);
                // A surface that cannot show colored edges, as a layer of the page.
                let props = skia_safe::SurfaceProps::new_with_text_properties(Default::default(), skia_safe::PixelGeometry::Unknown, 0.2, 1.2);
                let mut surface = surfaces::raster(&skia_safe::ImageInfo::new_n32_premul((260, 30), None), None, Some(&props)).expect("surface");
                surface.canvas().clear(Color::BLACK);
                let mut paint = Paint::default();
                paint.set_color(Color::WHITE);
                paint.set_anti_alias(true);
                surface.canvas().draw_str("Taskbar size llll", (4.3, 20.0), &f, &paint);
                let image = surface.image_snapshot();
                let info = image.image_info();
                let mut px = vec![0u8; (info.width() * info.height() * 4) as usize];
                image.read_pixels(&info, &mut px, (info.width() * 4) as usize, (0, 0), skia_safe::image::CachingHint::Allow);
                let colored = px.chunks(4).filter(|p| p[0] != p[1] || p[1] != p[2]).count();
                let inked = px.chunks(4).filter(|p| p[1] > 20).count();
                let mut levels: Vec<u8> = px.chunks(4).map(|p| p[1]).collect();
                levels.sort();
                levels.dedup();
                println!("{name} hinting {hinting:?} subpixel {subpixel}: {} levels, {inked} inked, {colored} colored {:?}", levels.len(), &levels[..levels.len().min(12)]);
            }
        }
    }
}
