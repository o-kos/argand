//! Fixture helpers: a label measure that needs no font.
//!
//! Enabled for this crate's own tests and, via the `testutil` feature, for the
//! cli test suite. Tick layout is decided from measured labels, so testing it
//! at all needs metrics; this crate may not open a font, and a measure that
//! made every character one pixel wide would exercise a policy no front end
//! ever runs.

use crate::axis::LabelMeasure;

/// DejaVu Sans, the face `aspec` embeds, for the glyphs an axis label is made
/// of.
///
/// Advances are the font's own, over the 2384 units between its ascender and
/// its descender, which is the height ab_glyph scales a `PxScale` against. The
/// digit ink height is not a ratio the font states: it is the outline's
/// bounding box rounded outward to whole pixels, so it is taken here as the
/// value measured at the size the plot labels with.
///
/// `crates/cli/src/text_tests.rs` holds both against the real renderer, so a
/// change to the font asset fails there rather than quietly moving every tick
/// this fixture places.
pub struct DejaVuSans;

/// Units between the ascender and the descender.
const HEIGHT: f32 = 2384.0;

/// The size axis labels are drawn at, which is where the ink height was taken.
const MEASURED_AT: f32 = 13.0;

/// Ink a digit puts on the canvas at [`MEASURED_AT`].
const DIGIT_INK: f32 = 10.0;

impl DejaVuSans {
    /// Advance of one label glyph, in font units.
    ///
    /// Every character an axis label can hold is here, and so is every letter
    /// of the unit an axis names itself with -- `Hz`, `kHz`, `MHz`, `GHz`,
    /// `dB` -- because the gutter has to hold the caption as well as the
    /// digits it heads. A new one has to be added deliberately rather than
    /// guessed at, so an unknown glyph is a failure and not a plausible width.
    fn advance(c: char) -> f32 {
        match c {
            '0'..='9' => 1303.0,
            '.' | ',' | ' ' => 651.0,
            'h' => 1298.0,
            'm' => 1995.0,
            's' => 1067.0,
            '#' => 1716.0,
            ':' => 690.0,
            '-' => 739.0,
            'H' => 1540.0,
            'z' => 1075.0,
            'k' => 1186.0,
            'M' => 1767.0,
            'G' => 1587.0,
            'd' => 1300.0,
            'B' => 1405.0,
            'Z' => 1403.0,
            'U' => 1499.0,
            'T' => 1251.0,
            'C' => 1430.0,
            'A' => 1401.0,
            'R' => 1423.0,
            '/' => 690.0,
            other => panic!("no advance recorded for {other:?}"),
        }
    }
}

impl LabelMeasure for DejaVuSans {
    fn width(&self, text: &str, size: f32) -> f32 {
        // Scaled per glyph and then added, which is the order ab_glyph works
        // in. Summing the font units first and scaling once is the same
        // number in arithmetic and a slightly different one in `f32`, and a
        // fixture that has to be held against the real renderer is worth
        // nothing if it only nearly matches.
        //
        // Digits, separators and the minus sign kern against nothing in this
        // face. Captions are checked as whole strings because their letters
        // may kern, including the explicit UTC pair below.
        let factor = size / HEIGHT;
        let mut previous = None;
        let mut width = 0.;
        for c in text.chars() {
            // The UTC caption introduces this font's only kerning pair used
            // by axis labels. Keep the same addition order as the renderer.
            if previous == Some('T') && c == 'C' {
                width += -120. * factor;
            }
            width += Self::advance(c) * factor;
            previous = Some(c);
        }
        width
    }

    fn digit_height(&self, size: f32) -> f32 {
        size * DIGIT_INK / MEASURED_AT
    }
}
