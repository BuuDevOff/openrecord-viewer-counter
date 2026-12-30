//! The figures of the counter, drawn as strokes in a box 100 high: no font
//! to ship. Every figure has the same width, so the counter does not move
//! when the number changes.

/// The path of `character` and how wide it is.
const fn glyph(character: char) -> (&'static str, f32) {
    match character {
        '0' => ("M30 8C46 8 52 24 52 50S46 92 30 92S8 76 8 50S14 8 30 8Z", 60.0),
        '1' => ("M13 25L33 8V92", 60.0),
        '2' => ("M9 30C9 16 18 8 30 8S51 16 51 30C51 47 35 60 9 92H52", 60.0),
        '3' => (
            "M10 20C14 12 21 8 30 8C42 8 50 16 50 28S41 47 27 47C42 47 52 56 52 70S42 92 30 92C20 92 12 88 8 79",
            60.0,
        ),
        '4' => ("M41 92V8L7 67H54", 60.0),
        '5' => (
            "M49 8H17L13 45C18 40 24 38 31 38C44 38 52 48 52 65S43 92 29 92C19 92 12 88 8 80",
            60.0,
        ),
        '6' => (
            "M44 10C24 18 8 40 8 65C8 82 17 92 30 92S52 82 52 66S43 41 30 41S9 51 8 65",
            60.0,
        ),
        '7' => ("M8 8H52L24 92", 60.0),
        '8' => (
            "M30 47C19 47 11 39 11 28S19 8 30 8S49 17 49 28S41 47 30 47C17 47 8 57 8 70S17 92 30 92S52 83 52 70S43 47 30 47Z",
            60.0,
        ),
        '9' => (
            "M16 90C36 82 52 60 52 35C52 18 43 8 30 8S8 18 8 34S17 59 30 59S51 49 52 35",
            60.0,
        ),
        'K' => ("M10 8V92M50 8L10 57M24 41L53 92", 62.0),
        'M' => ("M9 92V8L36 58L63 8V92", 72.0),
        '.' => ("M10 91V92", 20.0),
        '-' => ("M10 50H50", 60.0),
        // Between the thousands.
        _ => ("", 22.0),
    }
}

/// Space between two characters.
const GAP: f32 = 13.0;

/// `text` as SVG paths from (0, 0), and its width.
pub fn draw(text: &str) -> (String, f32) {
    let mut paths = String::new();
    let mut at = 0.0;
    for character in text.chars() {
        let (path, width) = glyph(character);
        if !path.is_empty() {
            paths.push_str(&format!(
                "<path transform=\"translate({at} 0)\" d=\"{path}\"/>"
            ));
        }
        at += width + GAP;
    }
    (paths, (at - GAP).max(0.0))
}

/// `count` as it reads: `12 345`, or `12.3K` when `short`.
pub fn number(count: u64, short: bool) -> String {
    if short && count >= 1_000 {
        let (unit, suffix) = if count >= 1_000_000 {
            (1_000_000, 'M')
        } else {
            (1_000, 'K')
        };
        // Cut, not rounded: 999,999 is not a million yet.
        let (whole, tenth) = (count / unit, count % unit / (unit / 10));
        return if whole >= 100 || tenth == 0 {
            format!("{whole}{suffix}")
        } else {
            format!("{whole}.{tenth}{suffix}")
        };
    }
    let digits = count.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(' ');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_whole_or_short() {
        for (count, whole, short) in [
            (0, "0", "0"),
            (999, "999", "999"),
            (1_000, "1 000", "1K"),
            (12_345, "12 345", "12.3K"),
            (123_456, "123 456", "123K"),
            (999_999, "999 999", "999K"),
            (1_250_000, "1 250 000", "1.2M"),
        ] {
            assert_eq!(number(count, false), whole);
            assert_eq!(number(count, true), short);
        }
    }

    #[test]
    fn every_figure_is_drawn_and_as_wide_as_the_others() {
        let (_, one) = draw("111");
        for digit in '0'..='9' {
            let (paths, width) = draw(&String::from_iter([digit; 3]));
            assert_eq!(paths.matches("<path").count(), 3);
            assert!((width - one).abs() < f32::EPSILON);
        }
    }
}
