//! How far Skia's blur of this sigma reaches: black on white, beside a tall box.
use skia_safe::{surfaces, BlurStyle, Color, MaskFilter, Paint, Rect};
fn main() {
    for sigma in [5.0f32, 10.0] {
        let mut surface = surfaces::raster_n32_premul((400, 400)).unwrap();
        let canvas = surface.canvas();
        canvas.clear(Color::WHITE);
        let mut p = Paint::default();
        p.set_anti_alias(true);
        p.set_color(Color::BLACK);
        p.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, sigma, false));
        canvas.draw_rect(Rect::from_ltrb(100.0, 0.0, 200.0, 400.0), &p);
        let image = surface.image_snapshot();
        let mut px = vec![0u8; 400 * 400 * 4];
        let info = skia_safe::ImageInfo::new((400, 400), skia_safe::ColorType::RGBA8888, skia_safe::AlphaType::Unpremul, None);
        image.read_pixels(&info, &mut px, 400 * 4, (0, 0), skia_safe::image::CachingHint::Allow);
        let cover: Vec<String> = (195..235).step_by(2).map(|x| format!("{:.2}", 1.0 - px[(200 * 400 + x) * 4] as f32 / 255.0)).collect();
        println!("sigma {sigma}: coverage from x=195 by 2: {}", cover.join(" "));
    }
    // As the card: black at .18 on the window's ground, a rounded box and a plain one.
    for (round, way) in [(true, 0), (true, 3), (true, 2)] {
        let mut surface = if way == 3 {
            surfaces::raster(&skia_safe::ImageInfo::new((400, 400), skia_safe::ColorType::BGRA8888, skia_safe::AlphaType::Premul, Some(skia_safe::ColorSpace::new_srgb())), None, None).unwrap()
        } else if way == 2 {
            surfaces::raster(&skia_safe::ImageInfo::new((400, 400), skia_safe::ColorType::RGBAF16, skia_safe::AlphaType::Premul, None), None, None).unwrap()
        } else {
            surfaces::raster_n32_premul((400, 400)).unwrap()
        };
        let canvas = surface.canvas();
        canvas.clear(Color::from_rgb(0x0b, 0x0d, 0x12));
        let mut p = Paint::default();
        p.set_anti_alias(true);
        p.set_color4f(skia_safe::Color4f::new(0.0, 0.0, 0.0, 0.18), None);
        p.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, 10.8, false));
        if way == 1 {
            p.set_shader(skia_safe::shaders::color(Color::from_argb(46, 0, 0, 0)));
        }
        let r = Rect::from_ltrb(100.0, 107.2, 280.0, 179.2);
        if round { canvas.draw_rrect(skia_safe::RRect::new_rect_xy(r, 14.4, 14.4), &p); } else { canvas.draw_rect(r, &p); }
        let image = surface.image_snapshot();
        let mut px = vec![0u8; 400 * 400 * 4];
        let info = skia_safe::ImageInfo::new((400, 400), skia_safe::ColorType::RGBA8888, skia_safe::AlphaType::Unpremul, None);
        image.read_pixels(&info, &mut px, 400 * 4, (0, 0), skia_safe::image::CachingHint::Allow);
        let row: Vec<u8> = (280..305).map(|x| px[(136 * 400 + x) * 4 + 2]).collect();
        println!("way {way} (0 plain, 3 srgb space, 2 half floats): {row:?}");
    }
}
