//! Arabic and Latin text, an icon, a shadow and a blur, drawn to a picture:
//! that the engine does what the page needs before anything is built on it.
use skia_safe::textlayout::{FontCollection, ParagraphBuilder, ParagraphStyle, TextAlign, TextDirection, TextStyle, TypefaceFontProvider};
use skia_safe::gradient::{Colors, Gradient, Interpolation};
use skia_safe::{image_filters, surfaces, Color4f, Color, EncodedImageFormat, FontMgr, FontStyle, Paint, PaintStyle, Path, Point, RRect, Rect, TileMode};

fn main() {
    let fonts = concat!(env!("CARGO_MANIFEST_DIR"), "/../ui/fonts/");
    let mgr = FontMgr::new();
    let mut provider = TypefaceFontProvider::new();
    for (file, name) in [("Regular.ttf", "Archivo"), ("SemiBold.ttf", "Archivo"), ("Bold.ttf", "Archivo"), ("ItalicBlack.ttf", "ArchivoBlack")] {
        let bytes = std::fs::read(format!("{fonts}{file}")).unwrap();
        let face = mgr.new_from_data(skia_safe::Data::new_copy(&bytes), None).unwrap();
        provider.register_typeface(face, Some(name));
    }
    let mut collection = FontCollection::new();
    collection.set_asset_font_manager(Some(provider.into()));
    collection.set_default_font_manager(mgr, None);

    let mut surface = surfaces::raster_n32_premul((640, 320)).unwrap();
    let canvas = surface.canvas();
    canvas.clear(Color::from_rgb(0x0b, 0x0d, 0x12));

    // A card with a shadow.
    let card = RRect::new_rect_xy(Rect::from_xywh(20.0, 20.0, 600.0, 280.0), 16.0, 16.0);
    let mut shadow = Paint::default();
    shadow.set_color(Color::from_rgb(0x12, 0x15, 0x1d));
    shadow.set_image_filter(image_filters::drop_shadow((0.0, 8.0), (12.0, 12.0), Color::from_argb(46, 0, 0, 0), None, None, None));
    canvas.draw_rrect(card, &shadow);

    // Arabic, right to left, with Latin falling back as the page does.
    let mut style = ParagraphStyle::new();
    style.set_text_direction(TextDirection::RTL);
    style.set_text_align(TextAlign::Start);
    let mut text = TextStyle::new();
    text.set_font_families(&["Archivo", "Segoe UI", "Tahoma"]);
    text.set_font_size(15.0);
    text.set_color(Color::from_rgb(0xd6, 0xcf, 0xe2));
    let mut builder = ParagraphBuilder::new(&style, &collection);
    builder.push_style(&text);
    builder.add_text("كل شيء يعمل. أي تغيير يُطبَّق فورًا. Flix Desk 2.14.1");
    let mut paragraph = builder.build();
    paragraph.layout(400.0);
    paragraph.paint(canvas, (200.0, 40.0));

    // The name, italic black, with its colors from top to bottom.
    let mut name = TextStyle::new();
    name.set_font_families(&["ArchivoBlack"]);
    name.set_font_style(FontStyle::bold_italic());
    name.set_font_size(44.0);
    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    let stops = [Color4f::from(Color::WHITE), Color4f::from(Color::from_rgb(0xc9, 0xce, 0xd9))];
    let premul = Interpolation { in_premul: skia_safe::gradient::interpolation::InPremul::Yes, ..Default::default() };
    fill.set_shader(skia_safe::gradient::shaders::linear_gradient((Point::new(0.0, 90.0), Point::new(0.0, 140.0)), &Gradient::new(Colors::new(&stops, None, TileMode::Clamp, None), premul), None));
    name.set_foreground_paint(&fill);
    let mut builder = ParagraphBuilder::new(&ParagraphStyle::new(), &collection);
    builder.push_style(&name);
    builder.add_text("FLIX DESK");
    let mut title = builder.build();
    title.layout(600.0);
    title.paint(canvas, (40.0, 90.0));

    // An icon of the page, as its SVG has it.
    let mut icon = Path::from_svg("M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z").unwrap();
    icon = icon.make_transform(&skia_safe::Matrix::scale((40.0 / 24.0, 40.0 / 24.0)));
    icon = icon.make_offset((40.0, 180.0));
    let mut line = Paint::default();
    line.set_anti_alias(true);
    line.set_style(PaintStyle::Stroke);
    line.set_stroke_width(1.9 * 40.0 / 24.0);
    line.set_stroke_cap(skia_safe::paint::Cap::Round);
    line.set_stroke_join(skia_safe::paint::Join::Round);
    line.set_color(Color::from_rgb(47, 125, 246));
    canvas.draw_path(&icon, &line);

    // Blurred glass over color.
    let mut dot = Paint::default();
    dot.set_color(Color::from_rgb(255, 122, 0));
    canvas.draw_circle((300.0, 220.0), 40.0, &dot);
    let glass = RRect::new_rect_xy(Rect::from_xywh(260.0, 190.0, 200.0, 80.0), 25.0, 25.0);
    canvas.save();
    canvas.clip_rrect(glass, None, true);
    let blur = image_filters::blur((24.0, 24.0), TileMode::Clamp, None, None).unwrap();
    canvas.save_layer(&skia_safe::canvas::SaveLayerRec::default().backdrop(&blur));
    let mut over = Paint::default();
    over.set_color(Color::from_argb(140, 32, 34, 44));
    canvas.draw_paint(&over);
    canvas.restore();
    canvas.restore();

    let picture = surface.image_snapshot().encode(None, EncodedImageFormat::PNG, None).unwrap();
    let out = std::env::args().nth(1).unwrap_or_else(|| "probe.png".into());
    std::fs::write(&out, picture.as_bytes()).unwrap();
    println!("{out}");
}
