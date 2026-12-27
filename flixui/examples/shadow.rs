//! A card and its shadow, alone: to see how far the shadow reaches.
use flixui::dom::h;
use flixui::scene::Scene;
use skia_safe::surfaces;

fn main() {
    let css = "html, body { margin: 0; background: #0b0d12; height: 100%; } .c { position: absolute; left: 100px; top: 100px; width: 200px; height: 80px; background: #12151d; border-radius: 16px; box-shadow: 0 8px 24px rgba(0,0,0,.18); }";
    let mut scene = Scene::new(css, &[], |_| None);
    scene.resize(500.0, 400.0, 0.9);
    scene.set(h("html").child(h("body").child(h("div").class("c"))));
    let mut surface = surfaces::raster_n32_premul((500, 400)).unwrap();
    surface.canvas().clear(skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12));
    scene.paint(surface.canvas());
    let image = surface.image_snapshot();
    let mut px = vec![0u8; 500 * 400 * 4];
    let info = skia_safe::ImageInfo::new((500, 400), skia_safe::ColorType::RGBA8888, skia_safe::AlphaType::Unpremul, None);
    image.read_pixels(&info, &mut px, 500 * 4, (0, 0), skia_safe::image::CachingHint::Allow);
    let y = 90 + 36; // the middle of the card, at scale 0.9
    let row: Vec<u8> = (265..300).map(|x| px[(y * 500 + x) * 4 + 2]).collect();
    println!("right of the card, blue: {row:?}");
    for b in &scene.boxes.items { println!("{:?} {:?}", b.rect, scene.tree.nodes[b.node].style.shadows); }
}
