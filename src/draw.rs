//! Draws the counters: an SVG written for what is shown, turned into
//! pixels.

use std::path::PathBuf;

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};

use crate::digits;
use crate::platforms::Platform;
use crate::settings::{Back, Settings};

/// The height of one counter, in pixels: sharp up to a sixth of a 1080p
/// scene. The user makes the source smaller.
const HEIGHT: f32 = 160.0;
const PADDING: f32 = 44.0;
const LOGO: f32 = 84.0;
const FIGURES: f32 = 76.0;
const BETWEEN: f32 = 24.0;

/// An eye, for the total: 24 x 24 like the logos.
const EYE: &str = "M12 4.5C6.6 4.5 2.4 8 .6 12c1.8 4 6 7.5 11.4 7.5s9.6-3.5 11.4-7.5C21.6 8 17.4 4.5 12 4.5Zm0 12.4a4.9 4.9 0 1 1 0-9.8 4.9 4.9 0 0 1 0 9.8Zm0-2.4a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z";

/// One counter to draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counter {
    /// The platform, or `None` for the total.
    pub platform: Option<&'static Platform>,
    /// The number, or `None` when it is not known.
    pub count: Option<u64>,
}

/// A picture: red, green, blue and straight alpha.
#[derive(Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// `counters` as SVG.
fn svg(counters: &[Counter], settings: &Settings) -> String {
    let (ink, plate) = match settings.back {
        Back::Dark => ("#ffffff", Some("#0b0a12\" fill-opacity=\"0.82")),
        Back::Light => ("#14121c", Some("#ffffff\" fill-opacity=\"0.92")),
        Back::Clear => ("#ffffff", None),
    };
    let mut body = String::new();
    let (mut x, mut y, mut width) = (0.0_f32, 0.0_f32, 0.0_f32);
    for counter in counters {
        let text = counter.count.map_or_else(
            || "-".to_owned(),
            |count| digits::number(count, settings.short),
        );
        let (figures, long) = digits::draw(&text);
        let scale = FIGURES / 100.0;
        let whole = PADDING + LOGO + BETWEEN + long * scale + PADDING;
        body.push_str(&format!("<g transform=\"translate({x} {y})\">"));
        if let Some(plate) = plate {
            body.push_str(&format!(
                "<rect width=\"{whole}\" height=\"{HEIGHT}\" rx=\"{}\" fill=\"{plate}\"/>",
                HEIGHT / 2.0
            ));
        }
        let top = (HEIGHT - LOGO) / 2.0;
        // Alone, or for the total, the user's logo takes the place of the
        // platform's. Several counters keep theirs, to be told apart.
        let own = settings.logo.as_deref().filter(|_| counters.len() == 1);
        if let Some(own) = own {
            body.push_str(&format!(
                "<image x=\"{PADDING}\" y=\"{top}\" width=\"{LOGO}\" height=\"{LOGO}\" href=\"{own}\"/>"
            ));
        } else {
            let path = counter.platform.map_or(EYE, Platform::path);
            let color = counter.platform.map_or("", |platform| platform.color);
            let color = if settings.colored && !color.is_empty() {
                color
            } else {
                ink
            };
            body.push_str(&format!(
                "<path transform=\"translate({PADDING} {top}) scale({})\" fill=\"{color}\" d=\"{path}\"/>",
                LOGO / 24.0
            ));
        }
        // A thin dark edge keeps the figures readable over any scene.
        let edge = if settings.back == Back::Clear {
            format!(
                "<g stroke=\"#000000\" stroke-opacity=\"0.55\" stroke-width=\"26\">{figures}</g>"
            )
        } else {
            String::new()
        };
        body.push_str(&format!(
            "<g transform=\"translate({} {}) scale({scale})\" fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{edge}<g stroke=\"{ink}\" stroke-width=\"15\">{figures}</g></g></g>",
            PADDING + LOGO + BETWEEN,
            (HEIGHT - FIGURES) / 2.0,
        ));
        width = width.max(x + whole);
        if settings.stacked {
            y += HEIGHT + BETWEEN;
        } else {
            x += whole + BETWEEN;
        }
    }
    let height = if settings.stacked {
        y - BETWEEN
    } else {
        HEIGHT
    };
    let (width, height) = (width.ceil(), height.ceil());
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\">{body}</svg>")
}

/// Draw `counters`; `folder` holds the user's logo. `None` with nothing to
/// draw.
pub fn draw(counters: &[Counter], settings: &Settings, folder: PathBuf) -> Option<Picture> {
    if counters.is_empty() {
        return None;
    }
    let options = Options {
        resources_dir: Some(folder),
        ..Options::default()
    };
    let tree = Tree::from_str(&svg(counters, settings), &options).ok()?;
    let size = tree.size().to_int_size();
    let mut pixels = Pixmap::new(size.width(), size.height())?;
    resvg::render(&tree, Transform::identity(), &mut pixels.as_mut());
    let straight = pixels.pixels().iter().flat_map(|pixel| {
        let pixel = pixel.demultiply();
        [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()]
    });
    Some(Picture {
        width: size.width(),
        height: size.height(),
        rgba: straight.collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platforms::PLATFORMS;

    fn counter(id: &str, count: Option<u64>) -> Counter {
        Counter {
            platform: Platform::of(id),
            count,
        }
    }

    fn drawn(counters: &[Counter], settings: &Settings) -> Picture {
        draw(counters, settings, PathBuf::from(".")).expect("a picture")
    }

    /// The pixels of `picture` near `color`, fully opaque.
    fn pixels_of(picture: &Picture, color: [u8; 3]) -> usize {
        let near = |a: u8, b: u8| a.abs_diff(b) < 6;
        let pixels = picture.rgba.as_chunks::<4>().0.iter();
        let same = pixels.filter(|p| {
            p[3] == 255 && near(p[0], color[0]) && near(p[1], color[1]) && near(p[2], color[2])
        });
        same.count()
    }

    #[test]
    fn the_logo_has_its_colour_and_the_figures_are_white() {
        let picture = drawn(&[counter("twitch", Some(1234))], &Settings::default());
        assert_eq!(picture.height, 160);
        assert!(pixels_of(&picture, [0x91, 0x46, 0xff]) > 500);
        assert!(pixels_of(&picture, [255, 255, 255]) > 500);
        assert_eq!(picture.rgba[3], 0, "round corners let the scene through");
    }

    #[test]
    fn a_number_that_changes_moves_nothing() {
        let settings = Settings::default();
        let one = drawn(&[counter("kick", Some(1111))], &settings);
        let other = drawn(&[counter("kick", Some(9999))], &settings);
        assert_eq!(one.width, other.width);
        assert_ne!(one.rgba, other.rgba);
    }

    #[test]
    fn counters_stand_side_by_side_or_stacked() {
        let all: Vec<Counter> = PLATFORMS
            .iter()
            .map(|one| counter(one.id, Some(5)))
            .collect();
        let row = drawn(&all, &Settings::default());
        let stacked = Settings {
            stacked: true,
            ..Settings::default()
        };
        let column = drawn(&all, &stacked);
        assert_eq!(row.height, 160);
        assert!(row.width > column.width && column.height > 6 * 160);
        assert!(row.width <= 3840, "OpenRecord takes no wider picture");
    }

    #[test]
    fn an_unknown_number_is_a_dash_and_nothing_is_no_picture() {
        let unknown = drawn(&[counter("tiktok", None)], &Settings::default());
        let zero = drawn(&[counter("tiktok", Some(0))], &Settings::default());
        assert_ne!(unknown.rgba, zero.rgba);
        assert_eq!(draw(&[], &Settings::default(), PathBuf::new()), None);
    }
}
