//! Writes the pictures of the listing, with made-up numbers:
//! `cargo run --example pictures`. They come from the same code as the
//! plugin, over a plain background in place of a scene.

#![allow(dead_code)]

#[path = "../src/digits.rs"]
mod digits;
#[path = "../src/draw.rs"]
mod draw;
#[path = "../src/platforms.rs"]
mod platforms;
#[path = "../src/settings.rs"]
mod settings;

use std::path::PathBuf;

use draw::{Counter, Picture};
use platforms::Platform;
use resvg::tiny_skia::{
    Color, FilterQuality, GradientStop, LinearGradient, Paint, Pixmap, PixmapPaint, Point, Rect,
    SpreadMode, Transform,
};
use settings::{Back, Settings};

fn of(id: &str, count: u64) -> Counter {
    Counter {
        platform: Platform::of(id),
        count: Some(count),
    }
}

fn pixmap(picture: &Picture) -> Pixmap {
    let mut pixels = Pixmap::new(picture.width, picture.height).expect("a size");
    let straight = picture.rgba.as_chunks::<4>().0;
    for (pixel, rgba) in pixels.pixels_mut().iter_mut().zip(straight) {
        let color = resvg::tiny_skia::ColorU8::from_rgba(rgba[0], rgba[1], rgba[2], rgba[3]);
        *pixel = color.premultiply();
    }
    pixels
}

/// A 1280 x 720 background from `one` to `other`.
fn background(one: [u8; 3], other: [u8; 3]) -> Pixmap {
    let mut page = Pixmap::new(1280, 720).expect("a size");
    let stop = |at, [r, g, b]: [u8; 3]| GradientStop::new(at, Color::from_rgba8(r, g, b, 255));
    let paint = Paint {
        shader: LinearGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(1280.0, 720.0),
            vec![stop(0.0, one), stop(1.0, other)],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .expect("a gradient"),
        ..Paint::default()
    };
    let all = Rect::from_xywh(0.0, 0.0, 1280.0, 720.0).expect("a page");
    page.fill_rect(all, &paint, Transform::identity(), None);
    page
}

/// Put `counters` on `page`, `scale` of their size, centred on (`x`, `y`).
fn put(page: &mut Pixmap, counters: &[Counter], settings: &Settings, scale: f32, x: f32, y: f32) {
    let picture = draw::draw(counters, settings, PathBuf::from(".")).expect("a picture");
    let picture = pixmap(&picture);
    let (width, height) = (
        picture.width() as f32 * scale,
        picture.height() as f32 * scale,
    );
    let place =
        Transform::from_translate(x - width / 2.0, y - height / 2.0).pre_scale(scale, scale);
    let paint = PixmapPaint {
        quality: FilterQuality::Bicubic,
        ..PixmapPaint::default()
    };
    page.draw_pixmap(0, 0, picture.as_ref(), &paint, place, None);
}

fn main() {
    let night = background([24, 16, 46], [92, 52, 190]);
    let save = |page: &Pixmap, name: &str| {
        page.save_png(format!("listing/{name}.png"))
            .expect("a file");
    };
    let normal = Settings::default();

    let mut page = night.clone();
    let row = [of("youtube", 1284), of("tiktok", 3920), of("twitch", 847)];
    put(&mut page, &row, &normal, 0.62, 640.0, 250.0);
    let row = [of("kick", 215), of("instagram", 468), of("facebook", 96)];
    put(&mut page, &row, &normal, 0.62, 640.0, 370.0);
    let total = Counter {
        platform: None,
        count: Some(6830),
    };
    put(
        &mut page,
        std::slice::from_ref(&total),
        &normal,
        0.62,
        640.0,
        490.0,
    );
    save(&page, "each-platform");

    let mut page = background([18, 60, 58], [28, 24, 66]);
    let platforms = [
        of("youtube", 1284),
        of("tiktok", 3920),
        of("twitch", 847),
        of("kick", 215),
    ];
    let stacked = |back| Settings {
        stacked: true,
        back,
        ..Settings::default()
    };
    put(
        &mut page,
        &platforms,
        &stacked(Back::Dark),
        0.6,
        250.0,
        360.0,
    );
    put(
        &mut page,
        &platforms,
        &stacked(Back::Light),
        0.6,
        640.0,
        360.0,
    );
    put(
        &mut page,
        &platforms,
        &stacked(Back::Clear),
        0.6,
        1030.0,
        360.0,
    );
    save(&page, "backgrounds");

    let mut page = background([60, 20, 40], [24, 22, 60]);
    let own = Settings {
        logo: Some("listing/sample-logo.png".to_owned()),
        short: true,
        ..Settings::default()
    };
    let large = Counter {
        platform: None,
        count: Some(12_345),
    };
    put(
        &mut page,
        std::slice::from_ref(&large),
        &own,
        1.5,
        640.0,
        270.0,
    );
    let short = Settings {
        short: true,
        ..Settings::default()
    };
    put(&mut page, &[large], &short, 0.62, 420.0, 520.0);
    put(
        &mut page,
        &[of("twitch", 12_345)],
        &normal,
        0.62,
        860.0,
        520.0,
    );
    save(&page, "own-logo");

    let tree = resvg::usvg::Tree::from_str(LOGO, &resvg::usvg::Options::default()).expect("SVG");
    let mut logo = Pixmap::new(512, 512).expect("a size");
    resvg::render(&tree, Transform::identity(), &mut logo.as_mut());
    save(&logo, "logo");
}

/// The plugin's own logo: an eye, and a dot for what is on air.
const LOGO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512">
<defs><linearGradient id="g" x2="1" y2="1"><stop stop-color="#7c3aed"/><stop offset="1" stop-color="#2a1560"/></linearGradient></defs>
<rect width="512" height="512" rx="116" fill="url(#g)"/>
<path d="M78 266C112 190 178 142 256 142s144 48 178 124c-34 76-100 124-178 124S112 342 78 266Z" fill="none" stroke="#fff" stroke-width="34" stroke-linejoin="round"/>
<circle cx="256" cy="266" r="54" fill="#fff"/>
<circle cx="404" cy="112" r="40" fill="#ff3b3b"/>
</svg>"##;
