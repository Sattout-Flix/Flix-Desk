//! The glass clock of the gallery, as desk/glass.js draws it: numbers of glass
//! over an evening above the hills, each pixel worked out as it is there.
//! Only what the panel's gallery needs: the desktop draws its own.
use skia_safe::gradient::{shaders, Colors, Gradient, Interpolation};
use skia_safe::{image_filters, images, surfaces, AlphaType, Color, Color4f, ColorType, Data, Image, ImageInfo, Paint, Path, Point, SamplingOptions, TileMode};
use std::f32::consts::PI;

fn clamp(v: f32, a: f32, b: f32) -> f32 {
    if v < a {
        a
    } else if v > b {
        b
    } else {
        v
    }
}

fn smooth(a: f32, b: f32, v: f32) -> f32 {
    let t = clamp((v - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

const S: f32 = 0.31;
const GAP: f32 = 0.2;
const DOT_GAP: f32 = 0.34;
const LEAST: f32 = 1.7;
const READ: f32 = 1.02;

/// A line [x1, y1, x2, y2] or an arc [x, y, radius, from, to].
#[derive(Clone, Copy)]
enum Part {
    Line(f32, f32, f32, f32),
    Arc(f32, f32, f32, f32, f32),
}

/// The strokes of a number one wide, in groups that flow into each other.
fn strokes(n: u32, h: f32) -> Vec<Vec<Part>> {
    use Part::{Arc, Line};
    let l = S / 2.0;
    let r = (1.0 - S) / 2.0;
    let rr = 1.0 - l;
    let c = 0.5;
    let t = l;
    let b = h - l;
    let m = t + (2.35 * r).min((b - t) / 2.0);
    let top = Arc(c, t + r, r, PI, 2.0 * PI);
    let bottom = Arc(c, b - r, r, 0.0, PI);
    let hook = Arc(c, b - r, r, 0.0, PI * 0.96);
    match n {
        0 => vec![vec![top, Line(rr, t + r, rr, b - r), bottom, Line(l, b - r, l, t + r)]],
        1 => vec![vec![Line(0.62, t, 0.62, b), Line(0.62, t, l, t + 0.47)]],
        2 => vec![vec![top, Line(rr, t + r, rr, t + 2.0 * r), Line(rr, t + 2.0 * r, l, b), Line(l, b, rr, b)]],
        3 => vec![vec![top, Line(rr, t + r, rr, m - r), Arc(c, m - r, r, 0.0, PI / 2.0)], vec![Arc(c, m + r, r, PI * 1.5, 2.0 * PI), Line(rr, m + r, rr, b - r), hook]],
        4 => vec![vec![Line(0.7, t, l, m + r * 0.5), Line(l, m + r * 0.5, 0.7, m + r * 0.5), Line(0.7, t, 0.7, b)]],
        5 => vec![vec![Line(rr - 0.03, t, l, t), Line(l, t, l, t + r * 1.7)], vec![Arc(c, t + r * 2.2, r, PI * 1.12, 2.0 * PI), Line(rr, t + r * 2.2, rr, b - r), hook]],
        6 => vec![vec![top, Line(l, t + r, l, b - r), bottom, Line(rr, b - r, rr, m + r * 0.6), Arc(c, m + r * 0.6, r, PI, 2.0 * PI)]],
        7 => vec![vec![Line(l, t, rr, t), Line(rr, t, rr, t + r * 0.7), Line(rr, t + r * 0.7, 0.36, b)]],
        8 => vec![vec![top, Line(rr, t + r, rr, m - r), Arc(c, m - r, r, 0.0, PI), Line(l, m - r, l, t + r)], vec![Arc(c, m + r, r, PI, 2.0 * PI), Line(rr, m + r, rr, b - r), bottom, Line(l, b - r, l, m + r)]],
        _ => vec![vec![top, Line(l, t + r, l, m - r * 0.4), Line(rr, t + r, rr, b - r), hook, Arc(c, m - r * 0.4, r, 0.0, PI)]],
    }
}

struct Place {
    c: char,
    x: f32,
    w: f32,
}

/// Where each number stands. The dot between hours and minutes is a number of its own.
fn row(text: &str) -> (Vec<Place>, f32) {
    let mut x = 0.0;
    let mut list: Vec<Place> = Vec::new();
    for c in text.chars() {
        let w = match c {
            ':' => S,
            '1' => 0.62 + S / 2.0,
            '4' => 0.7 + S / 2.0,
            _ => 1.0,
        };
        if let Some(last) = list.last() {
            x += if c == ':' || last.c == ':' { DOT_GAP } else { GAP };
        }
        list.push(Place { c, x, w });
        x += w;
    }
    (list, x)
}

fn far(p: &Part, x: f32, y: f32) -> f32 {
    match *p {
        Part::Line(a, b, c, d) => {
            let (u, v) = (c - a, d - b);
            let len = u * u + v * v;
            let t = clamp(((x - a) * u + (y - b) * v) / if len == 0.0 { 1.0 } else { len }, 0.0, 1.0);
            ((x - a - u * t).powi(2) + (y - b - v * t).powi(2)).sqrt()
        }
        Part::Arc(a, b, r, from, to) => {
            let mut g = (y - b).atan2(x - a);
            while g < from {
                g += 2.0 * PI;
            }
            if g <= to {
                return (((x - a).powi(2) + (y - b).powi(2)).sqrt() - r).abs();
            }
            (x - a - r * from.cos()).hypot(y - b - r * from.sin()).min((x - a - r * to.cos()).hypot(y - b - r * to.sin()))
        }
    }
}

/// How far each pixel is from the edge of the numbers: less than nothing is inside.
fn field(text: &str, unit: f32, h: f32, each: Option<&[f32]>, pad: f32, w: usize, hh: usize) -> Vec<f32> {
    // Large numbers are measured at every other pixel, what is between follows from that.
    if unit > 70.0 {
        let hw = (w >> 1) + 2;
        let half_each: Option<Vec<f32>> = each.map(|e| e.iter().map(|v| v / 2.0).collect());
        let half = field_at(text, unit / 2.0, h / 2.0, half_each.as_deref(), pad / 2.0, hw, (hh >> 1) + 2);
        let mut all = vec![0.0; w * hh];
        for y in 0..hh {
            let v = (y as f32 / 2.0 - 0.25).max(0.0);
            let q = v as usize;
            let fy = v - q as f32;
            for x in 0..w {
                let u = (x as f32 / 2.0 - 0.25).max(0.0);
                let p = u as usize;
                let fx = u - p as f32;
                let i = q * hw + p;
                all[y * w + x] = 2.0 * ((half[i] * (1.0 - fx) + half[i + 1] * fx) * (1.0 - fy) + (half[i + hw] * (1.0 - fx) + half[i + hw + 1] * fx) * fy);
            }
        }
        return all;
    }
    field_at(text, unit, h, each, pad, w, hh)
}

fn field_at(text: &str, unit: f32, h: f32, each: Option<&[f32]>, pad: f32, w: usize, hh: usize) -> Vec<f32> {
    let mut out = vec![unit; w * hh];
    let reach = pad / unit;
    for (n, place) in row(text).0.iter().enumerate() {
        let tall = each.map_or(h, |e| e[n]) / unit;
        let parts = if place.c == ':' {
            let y = (tall * 0.5).min(1.45);
            vec![vec![Part::Line(S / 2.0, y, S / 2.0, y + 0.001)]]
        } else {
            strokes(place.c.to_digit(10).unwrap_or(0), tall)
        };
        let x0 = ((place.x - reach) * unit + pad).floor().max(0.0) as usize;
        let x1 = (((place.x + place.w + reach) * unit + pad).ceil() as usize).min(w);
        for py in 0..hh {
            for px in x0..x1 {
                let u = (px as f32 + 0.5 - pad) / unit - place.x;
                let v = (py as f32 + 0.5 - pad) / unit;
                let mut d: f32 = 9.0;
                for part in &parts {
                    let mut e: f32 = 9.0;
                    for p in part {
                        e = e.min(far(p, u, v));
                    }
                    // Where two strokes meet they flow into each other.
                    let k = 0.15;
                    let m = (k - (d - e).abs()).max(0.0) / k;
                    d = d.min(e) - if parts.len() > 1 { m * m * k / 4.0 } else { 0.0 };
                }
                let i = py * w + px;
                let s = (d - S / 2.0) * unit;
                if s < out[i] {
                    out[i] = s;
                }
            }
        }
    }
    out
}

/// Pixels as ImageData has them: not premultiplied, four to a pixel.
struct Pixels {
    w: usize,
    h: usize,
    data: Vec<u8>,
}

/// How much of the sky each pixel has near the line: a branch or a rock is
/// not a straight cut. `line` is in the picture's rows.
fn matte(image: &Pixels, line: &[f32], t: i32) -> Vec<f32> {
    let (w, h, data) = (image.w, image.h, &image.data);
    let mut see = vec![0.0f32; w * h];
    let far = t * 5;
    for x in 0..w {
        let y = line[x];
        let (mut a, mut b) = ([0.0f32; 3], [0.0f32; 3]);
        let (mut n, mut m) = (0, 0);
        // the colors of the sky above, and of the land below, around this column
        for k in -2..=2 {
            let c = (x as i32 + k * t).clamp(0, w as i32 - 1) as usize;
            let e = line[c];
            let mut q = t;
            while q < far {
                let u = (e - q as f32).round() as i32;
                let v = (e + q as f32).round() as i32;
                if u >= 0 {
                    let i = (u as usize * w + c) * 4;
                    for j in 0..3 {
                        a[j] += data[i + j] as f32;
                    }
                    n += 1;
                }
                if (v as usize) < h && v >= 0 {
                    let i = (v as usize * w + c) * 4;
                    for j in 0..3 {
                        b[j] += data[i + j] as f32;
                    }
                    m += 1;
                }
                q += 2;
            }
        }
        let s = a.map(|v| v / n.max(1) as f32);
        let g = b.map(|v| v / m.max(1) as f32);
        let d = [s[0] - g[0], s[1] - g[1], s[2] - g[2]];
        let size = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let sure = if n > 0 && m > 0 { smooth(300.0, 1500.0, size) } else { 0.0 };
        for k in 0..h {
            let i = k * w + x;
            let away = (k as f32 + 0.5 - y) / t as f32;
            let cut = clamp(0.5 - (k as f32 + 0.5 - y) / (1.5 + (1.0 - sure) * t as f32 * 2.2), 0.0, 1.0);
            if away < -2.5 {
                see[i] = 1.0;
                continue;
            }
            if away > 2.5 {
                break;
            }
            let p = i * 4;
            let dot = (data[p] as f32 - g[0]) * d[0] + (data[p + 1] as f32 - g[1]) * d[1] + (data[p + 2] as f32 - g[2]) * d[2];
            let like = smooth(0.3, 0.75, dot / if size == 0.0 { 1.0 } else { size });
            // Close to the line the color says it, further away the line does.
            let wgt = sure * (1.0 - smooth(1.0, 2.5, away.abs()));
            see[i] = like * wgt + cut * (1.0 - wgt);
        }
    }
    see
}

/// As Uint8ClampedArray keeps a number: the nearest whole one, halves to the even one.
fn byte(v: f32) -> u8 {
    if v.is_nan() {
        return 0;
    }
    let v = v.clamp(0.0, 255.0);
    let f = v.floor();
    let r = if v - f > 0.5 || (v - f == 0.5 && f as u32 % 2 == 1) { f + 1.0 } else { f };
    r as u8
}

/// Paints the numbers. back: the wallpaper behind the sheet, soft; see: how
/// much of each pixel is free (none for all); ink: the color of the glass.
#[allow(clippy::too_many_arguments)]
fn paint(text: &str, unit: f32, h: f32, each: Option<&[f32]>, pad: f32, back: &Pixels, see: Option<&[f32]>, ink: [f32; 3], dpr: f32) -> Pixels {
    let (w, hh) = (back.w, back.h);
    let d = field(text, unit, h, each, pad, w, hh);
    let bb = &back.data;
    let s = S * unit;
    let mut out = vec![0u8; w * hh * 4];
    let half = s / 2.0;
    let bend = s * 0.62;
    let line = 1.05 * dpr;
    let sx = (1.2 * dpr).round() as usize;
    let sy = (4.0 * dpr).round() as usize;
    let soft = 10.0 * dpr;
    for y in 0..hh {
        for x in 0..w {
            let i = y * w + x;
            let free = see.map_or(1.0, |s| s[i]);
            if free <= 0.0 {
                continue;
            }
            let e = d[i];
            let cover = clamp(0.5 - e, 0.0, 1.0);
            // the shadow on the sky, away from the light
            let j = y.saturating_sub(sy) * w + x.saturating_sub(sx);
            let dark = if e < soft * 2.0 { 0.26 * (1.0 - smooth(-soft * 0.5, soft, d[j])) } else { 0.0 };
            if cover == 0.0 && dark < 0.004 {
                continue;
            }
            let (mut r, mut g, mut b) = (0.0f32, 0.0f32, 0.0f32);
            if cover > 0.0 {
                let l = d[y * w + x.saturating_sub(1)];
                let q = d[y * w + (x + 1).min(w - 1)];
                let u = d[y.saturating_sub(1) * w + x];
                let v = d[(y + 1).min(hh - 1) * w + x];
                let (mut nx, mut ny) = (q - l, v - u);
                let n = (nx * nx + ny * ny).sqrt();
                let n = if n == 0.0 { 1.0 } else { n };
                nx /= n;
                ny /= n;
                // A line of glass is round, highest in its middle: t is how far in, flat how level it is there.
                let deep = (-e).max(0.0);
                let t = clamp(deep / half, 0.0, 1.0);
                let side = 1.0 - t;
                let flat = (1.0 - side * side * 0.96).sqrt();
                let edge = side * side * side;
                // It shows the wallpaper from beside it, as a lens does, each color a little differently.
                let at = |c: usize, by: f32| -> f32 {
                    let px = clamp(x as f32 + nx * by, 0.0, w as f32 - 1.01);
                    let py = clamp(y as f32 + ny * by, 0.0, hh as f32 - 1.01);
                    let (ix, iy) = (px as usize, py as usize);
                    let (fx, fy) = (px - ix as f32, py - iy as f32);
                    let p = (iy * w + ix) * 4 + c;
                    let ww = w * 4;
                    (bb[p] as f32 * (1.0 - fx) + bb[p + 4] as f32 * fx) * (1.0 - fy) + (bb[p + ww] as f32 * (1.0 - fx) + bb[p + ww + 4] as f32 * fx) * fy
                };
                let by = bend * edge;
                r = at(0, by * 1.14);
                g = at(1, by);
                b = at(2, by * 0.88);
                let light = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
                let bright = smooth(0.55, 0.95, light);
                let lift = 1.05 + 0.1 * (1.0 - bright);
                let gray = light * 255.0;
                r = (gray + (r - gray) * 1.22) * lift;
                g = (gray + (g - gray) * 1.22) * lift;
                b = (gray + (b - gray) * 1.22) * lift;
                let lit = -(nx * 0.45 + ny * 0.893);
                let rim = (-((deep - line * 0.75).powi(2)) / (line * line * 0.8)).exp();
                // The light runs along each line, on the side that faces it.
                let shine = (-nx * side * 0.4 - ny * side * 0.62 + flat * 0.675).max(0.0).powi(22);
                let shade = clamp(edge * (-lit).max(0.0) * 0.2 + (-((deep - line * 3.0).powi(2)) / (line * line * 2.2)).exp() * (0.05 + 0.16 * bright) + bright * (0.05 + 0.16 * side), 0.0, 0.6);
                let glow = clamp(0.13 + 0.05 * (1.0 - bright) + edge * (0.1 + 0.14 * lit.max(0.0)) + shine * 0.3 + rim * (0.24 + 0.66 * lit.max(0.0).powf(1.3) + 0.4 * (-lit).max(0.0).powi(2)), 0.0, 0.97);
                let z = 1.0 - shade;
                r *= z;
                g *= z;
                b *= z;
                r += (ink[0] - r) * glow;
                g += (ink[1] - g) * glow;
                b += (ink[2] - b) * glow;
            }
            let a = cover + dark * (1.0 - cover);
            let o = i * 4;
            out[o] = byte(r * cover / a);
            out[o + 1] = byte(g * cover / a);
            out[o + 2] = byte(b * cover / a);
            out[o + 3] = byte(a * free * 255.0);
        }
    }
    Pixels { w, h: hh, data: out }
}

/// What fit() or drape() measured: the height of the numbers, the land, each one's height.
struct Measure {
    h: f32,
    ground: bool,
    each: Option<Vec<f32>>,
}

/// The land below the numbers: its row for each column, from x on, k pixels to one.
struct Ground {
    line: Vec<f32>,
    k: f32,
    x: f32,
}

/// How tall the numbers are on that land. A land that would hide more than one of them stays behind them.
fn fit(text: &str, unit: f32, left: f32, room: f32, ground: &Ground) -> Measure {
    let plain = Measure { h: room.min(unit * 2.2), ground: false, each: None };
    let ends: Vec<f32> = row(text).0.iter().filter(|n| n.c != ':').map(|n| {
        let a = ((left - ground.x + n.x * unit) * ground.k).floor().max(0.0) as usize;
        let b = (((left - ground.x + (n.x + n.w) * unit) * ground.k).ceil().max(0.0) as usize).min(ground.line.len());
        let mut part: Vec<f32> = if a < b { ground.line[a..b].to_vec() } else { Vec::new() };
        part.sort_by(|p, q| p.total_cmp(q));
        part.get((part.len() as f32 * 0.75) as usize).copied().unwrap_or(0.0) / ground.k
    }).collect();
    if ends.iter().filter(|e| **e < unit * 1.5).count() > 1 {
        return plain;
    }
    let most = ends.iter().copied().fold(f32::MIN, f32::max);
    Measure { h: room.min(unit * 5.4).min((unit * LEAST).max(most + unit * 0.3)), ground: true, each: None }
}

/// The same for numbers that end above the land, each where the land begins
/// below it. Where that is too high a number is over it, and all there.
fn drape(text: &str, unit: f32, left: f32, room: f32, ground: &Ground) -> Measure {
    let (list, _) = row(text);
    let most = room.min(unit * 4.6);
    let mut each: Vec<f32> = list.iter().map(|n| {
        if n.c == ':' {
            return 0.0;
        }
        let a = ((left - ground.x + n.x * unit) * ground.k).floor().max(0.0) as usize;
        let b = (((left - ground.x + (n.x + n.w) * unit) * ground.k).ceil().max(0.0) as usize).min(ground.line.len());
        let mut part: Vec<f32> = if a < b { ground.line[a..b].to_vec() } else { Vec::new() };
        part.sort_by(|p, q| p.total_cmp(q));
        // A single branch doesn't count.
        let end = part.get((part.len() as f32 * 0.08) as usize).copied().unwrap_or(0.0) / ground.k - unit * 0.1;
        clamp(end, unit * LEAST, most)
    }).collect();
    // They stay one family: none is much taller than the shortest.
    let tall = each.iter().copied().filter(|v| *v != 0.0).fold(f32::MAX, f32::min) * 1.6;
    for v in each.iter_mut() {
        *v = v.min(tall);
    }
    for i in 0..list.len() {
        if list[i].c == ':' {
            each[i] = each[i - 1].min(each[i + 1]);
        }
    }
    // As drape() gives no land: their shadow falls on the hills too.
    Measure { h: each.iter().copied().fold(f32::MIN, f32::max), ground: false, each: Some(each) }
}

/// A piece of the picture behind, k pixels to one, as a canvas copies it: on black.
fn view(wall: &Image, x: f32, y: f32, w: f32, h: f32, k: f32, blur: f32) -> Pixels {
    let (cw, ch) = (((w * k).round() as i32).max(1), ((h * k).round() as i32).max(1));
    let mut surface = surfaces::raster_n32_premul((cw, ch)).expect("surface");
    let canvas = surface.canvas();
    canvas.clear(Color::BLACK);
    let mut p = Paint::default();
    p.set_anti_alias(true);
    if blur > 0.0 {
        p.set_image_filter(image_filters::blur((blur * k, blur * k), TileMode::Decal, None, None));
    }
    let dest = skia_safe::Rect::from_xywh((0.0 - x) * k, (0.0 - y) * k, wall.width() as f32 / 2.0 * k, wall.height() as f32 / 2.0 * k);
    canvas.draw_image_rect_with_sampling_options(wall, None, dest, SamplingOptions::new(skia_safe::FilterMode::Linear, skia_safe::MipmapMode::None), &p);
    pixels_of(&mut surface)
}

fn pixels_of(surface: &mut skia_safe::Surface) -> Pixels {
    let (w, h) = (surface.width() as usize, surface.height() as usize);
    let info = ImageInfo::new((w as i32, h as i32), ColorType::RGBA8888, AlphaType::Unpremul, None);
    let mut data = vec![0u8; w * h * 4];
    surface.read_pixels(&info, &mut data, w * 4, (0, 0));
    Pixels { w, h, data }
}

/// For the panel's gallery, which has no wallpaper behind it: an evening over the hills,
/// with the time in glass on it. 460 by 232 pixels; `ink` the glass's color.
pub fn sample(text: &str, ink: [f32; 3], wavy: bool) -> Option<Image> {
    let (w, h, k) = (230.0f32, 116.0f32, 2.0f32);
    let mut scene = surfaces::raster_n32_premul(((w * k) as i32, (h * k) as i32))?;
    {
        let p = scene.canvas();
        let mut sky = Paint::default();
        let stops = [Color4f::from(Color::from_rgb(0x2c, 0x66, 0xb8)), Color4f::from(Color::from_rgb(0x8f, 0xa9, 0xd8)), Color4f::from(Color::from_rgb(0xf2, 0xb8, 0x94))];
        let places = [0.0f32, 0.45, 0.72];
        sky.set_shader(shaders::linear_gradient(((0.0, 0.0), (0.0, h * k)), &Gradient::new(Colors::new(&stops, Some(&places), TileMode::Clamp, None), Interpolation::default()), None));
        p.draw_rect(skia_safe::Rect::from_wh(w * k, h * k), &sky);
        for (base, high, long, at, color) in [(86.0f32, 9.0f32, 47.0f32, 1.0f32, 0x7a4a45u32), (97.0, 7.0, 33.0, 2.4, 0x4a2a2c), (108.0, 5.0, 61.0, 0.3, 0xd09a68)] {
            let mut fill = Paint::default();
            fill.set_anti_alias(true);
            fill.set_color(Color::from_rgb((color >> 16) as u8, (color >> 8) as u8, color as u8));
            let mut points = vec![Point::new(0.0, h * k)];
            let mut x = 0.0f32;
            while x <= w {
                points.push(Point::new(x * k, (base - high * (x / long + at).sin() - high * 0.3 * (x / long * 3.7 + at).sin()) * k));
                x += 2.0;
            }
            points.push(Point::new(w * k, h * k));
            let path = Path::polygon(&points, true, None, None);
            p.draw_path(&path, &fill);
        }
    }
    let wall = scene.image_snapshot();
    let unit = 24.0f32;
    let (_, width) = row(text);
    let left = (w - width * unit) / 2.0;
    let (top, pad) = (14.0f32, 5.0f32);
    let x0 = w / 2.0 - unit * 3.0;
    let line: Vec<f32> = (0..(unit * 6.0) as usize).map(|i| {
        let x = x0 + i as f32;
        86.0 - 9.0 * (x / 47.0 + 1.0).sin() - 2.7 * (x / 47.0 * 3.7 + 1.0).sin() - top
    }).collect();
    let ground = Ground { line, k: 1.0, x: x0 };
    let measure = if wavy { drape(text, unit, left, 90.0, &ground) } else { fit(text, unit, left, 90.0, &ground) };
    // draw(): the sheet `pad` larger on each side.
    let d = k;
    let sw = width * unit + pad * 2.0;
    let tall = measure.h + pad * 2.0;
    let (sx, sy) = (left - pad, top - pad);
    let mut see = None;
    if measure.ground {
        let sharp = view(&wall, sx, sy, sw, tall, d, 0.0);
        let at: Vec<f32> = (0..sharp.w).map(|i| {
            let c = clamp((sx + (i as f32 + 0.5) / d - ground.x) * ground.k - 0.5, 0.0, ground.line.len() as f32 - 1.001);
            let j = c as usize;
            let (a, b) = (ground.line[j], ground.line[j + 1]);
            let v = if (a - b).abs() > 6.0 { if c - (j as f32) < 0.5 { a } else { b } } else { a + (b - a) * (c - j as f32) };
            (v / ground.k + pad) * d
        }).collect();
        let mut s = matte(&sharp, &at, ((1.6 / ground.k * d).round() as i32).max(3));
        // What makes a number readable is always there, also in front of a mountain.
        for q in 0..sharp.h {
            let keep = 1.0 - smooth(READ * unit, (READ + 0.4) * unit, q as f32 / d - pad);
            if keep > 0.0 {
                for p in 0..sharp.w {
                    let i = q * sharp.w + p;
                    if s[i] < keep {
                        s[i] = keep;
                    }
                }
            }
        }
        see = Some(s);
    }
    let back = view(&wall, sx, sy, sw, tall, d, unit * 0.03);
    let each: Option<Vec<f32>> = measure.each.as_ref().map(|e| e.iter().map(|v| v * d).collect());
    let numbers = paint(text, unit * d, measure.h * d, each.as_deref(), pad * d, &back, see.as_deref(), ink, d);
    // putImageData, then drawImage onto the scene.
    let info = ImageInfo::new((numbers.w as i32, numbers.h as i32), ColorType::RGBA8888, AlphaType::Unpremul, None);
    let picture = images::raster_from_data(&info, Data::new_copy(&numbers.data), numbers.w * 4)?;
    scene.canvas().draw_image(&picture, (((left - pad) * k).round(), (top - pad) * k), None);
    Some(scene.image_snapshot())
}

#[cfg(test)]
mod tests {
    /// The picture, to set beside the browser's (GLASS_OUT=dir).
    #[test]
    fn samples_are_drawn() {
        for (name, wavy) in [("glass", false), ("wave", true)] {
            let image = super::sample("10:47", [255.0, 255.0, 255.0], wavy).expect("picture");
            assert_eq!((image.width(), image.height()), (460, 232));
            if let Ok(dir) = std::env::var("GLASS_OUT") {
                let png = image.encode(None, skia_safe::EncodedImageFormat::PNG, None).unwrap();
                std::fs::write(std::path::Path::new(&dir).join(format!("{name}-native.png")), png.as_bytes()).unwrap();
            }
        }
    }
}
