//! The marks around the spectrogram, and the font they are measured with.
//!
//! Where a tick goes is [`argand_core::axis`]'s decision and not this module's:
//! the same ladder of round steps, the same measure-then-accept policy and the
//! same formatter that `aspec` places its own marks with. Only two things are a
//! front end's, and both are here. One is a font, which the policy asks for
//! through [`LabelMeasure`] -- this is the second implementation of that trait,
//! and the reason it exists. The other is the drawing.
//!
//! The layout half decides everything through `argand_core::axis` and a
//! [`LabelMeasure`] it is handed, so where the picture ends up inside a panel
//! is settled and tested with the fixture font and no window in sight. It does
//! name one toolkit type, the panel's [`Size`]; what it does not need is a
//! running one. [`Labels`] and [`paint`] need both.

use argand_core::axis::{self, Axis, AxisKind, LabelMeasure, LabelMetrics, LabelRun, Tick};
use argand_core::frequency::{FrequencyFormat, FrequencyUnit};
use gpui_kit::{
    App, Bounds, Font, FontId, Hsla, Pixels, Point, Size, Window, fill, point, px, size,
};

pub(crate) mod raster;

mod cursor_guides;
pub(crate) use cursor_guides::Readout;
pub use cursor_guides::{BadgeMetrics, CursorGuides};

mod selection_badges;
pub use selection_badges::{AxisBadges, PlacedBadges, SelectionBadges};
pub(crate) use selection_badges::{RING as CALLOUT_RING, callout, tail};

/// Room between a label and whatever it labels.
const LABEL_PAD: f32 = 9.0;
/// Space between the complete axis layout and adjacent panels or window edges.
const OUTER_PAD: f32 = 4.0;
/// How far a tick's mark reaches out of the plot.
const TICK_LEN: f32 = 6.0;
/// Clear space from a bottom-ruler tick to its label.
const BOTTOM_LABEL_GAP: f32 = 4.0;
/// Room between an Alt badge's edges and the ink of its digits, on every side.
pub(crate) const BADGE_PAD: f32 = 3.0;
/// Where a bottom-ruler label starts, past its one-pixel tick and the gap.
const BOTTOM_LABEL_START: f32 = 1.0 + BOTTOM_LABEL_GAP;
/// The size the labels are drawn at.
///
/// A shade under the window's smallest text: an axis is read by glancing at
/// it, and the marks should not compete with the picture they surround.
pub(crate) const LABEL_SIZE: f32 = 11.0;

/// What the axes span: the requested time view and the full frequency range.
///
/// Taken from the file's own description rather than from a finished analysis,
/// so the room the labels need is known before the first transform runs -- and
/// it is that room which decides how many columns the transform is asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extents {
    pub frequency_unit: FrequencyUnit,
    pub orientation: crate::navigation::orientation::Mode,
    pub time: crate::navigation::time_ruler::Ruler,
    pub seconds: (f64, f64),
    pub hertz: (f64, f64),
    pub frequency_offset: f64,
}

impl Extents {
    pub fn displayed_hertz(self) -> (f64, f64) {
        (
            self.hertz.0 + self.frequency_offset,
            self.hertz.1 + self.frequency_offset,
        )
    }

    fn per_pixel(self, plot: Rect, scale: f32) -> (f64, f64) {
        let (time_pixels, frequency_pixels) = self.orientation.axes(plot.width, plot.height);
        let time_units = if self.time.start.is_none()
            && self.time.mode == crate::navigation::time_ruler::Mode::Samples
        {
            self.time.view.len as f64
        } else {
            self.seconds.1 - self.seconds.0
        };
        (
            time_units / f64::from((time_pixels * scale).round().max(1.)),
            (self.hertz.1 - self.hertz.0) / f64::from((frequency_pixels * scale).round().max(1.)),
        )
    }

    pub fn picture(self) -> crate::navigation::PictureView {
        crate::navigation::PictureView {
            time: self.seconds,
            frequency: self.hertz,
        }
    }
}

/// A rectangle inside the panel, in the panel's own logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    fn right(self) -> f32 {
        self.x + self.width
    }

    fn bottom(self) -> f32 {
        self.y + self.height
    }
}

/// A unit caption's measured hover area and expanded meaning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitHint {
    pub bounds: Rect,
    pub text: &'static str,
    pub units: &'static str,
    pub per_pixel: f64,
    pub dates: Option<(argand_core::RecordingTime, argand_core::RecordingTime)>,
}

impl UnitHint {
    pub fn date_context(self) -> Option<String> {
        let (first, last) = self.dates?;
        let first = first.format(9)[..10].to_owned();
        let last = last.format(9)[..10].to_owned();
        Some(if first == last {
            first
        } else {
            format!("{first} … {last}")
        })
    }

    pub fn resolution(self) -> String {
        let frequency_scale = match self.units {
            "Hz" => Some(1.),
            "kHz" => Some(1e3),
            "MHz" => Some(1e6),
            "GHz" => Some(1e9),
            _ => None,
        };
        let (value, units) = (self.per_pixel, self.units);
        let mut number = if value > 0. && !(1e-9..1e9).contains(&value) {
            format!("{value:.3e}")
        } else {
            let hertz = frequency_scale.map_or(value, |scale| value * scale);
            let physical_decimals = (3. - hertz.log10().floor()).clamp(0., 12.) as usize;
            let exponent = frequency_scale.map_or(0, |scale| scale.log10() as usize);
            let decimals = physical_decimals + exponent;
            format!("{value:.decimals$}")
        };
        if frequency_scale.is_some() && number.contains('.') {
            let end = number.find('e').unwrap_or(number.len());
            let keep = number[..end]
                .trim_end_matches('0')
                .trim_end_matches('.')
                .len();
            number.replace_range(keep..end, "");
        }
        crate::numbers::text(&format!("Resolution: {number} {units}/px"))
    }
}

/// What a plot keeps from its previous layouts while the view changes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Held {
    /// Tick spacing kept for the time axis while panning.
    pub time: Option<axis::TickScheme>,
    /// Tick spacing kept for the frequency axis while panning.
    pub frequency: Option<axis::TickScheme>,
    /// The right ruler never narrows below this while zooming.
    pub gutter: f32,
}

/// Where the picture goes inside a panel, and what is drawn around it.
pub struct Frame {
    pub orientation: crate::navigation::orientation::Mode,
    /// The spectrogram's own rectangle, which is what a transform is sized to.
    pub plot: Rect,
    pub time: Vec<Tick>,
    pub time_scheme: Option<axis::TickScheme>,
    pub frequency: Vec<Tick>,
    pub frequency_scheme: Option<axis::TickScheme>,
    /// The unit the frequency labels are in, named once above them instead of
    /// on every tick.
    pub caption: Option<&'static str>,
    /// The right ruler's width from the plot edge, without the outer margin.
    pub gutter: f32,
    /// Where the ink of a time label is centred, under the plot.
    time_row: f32,
    time_caption: &'static str,
    time_date: Option<String>,
    utc_dates: Option<(argand_core::RecordingTime, argand_core::RecordingTime)>,
    per_pixel: (f64, f64),
}

impl Frame {
    pub fn unit_hints(&self, measure: &dyn LabelMeasure) -> [Option<UnitHint>; 2] {
        let contexts = self.contexts();
        [0, 1].map(|index| {
            let right = (index == 0) == self.orientation.vertical();
            let caption = contexts[index].unit;
            (!caption.is_empty()).then(|| UnitHint {
                bounds: if right {
                    Rect {
                        x: self.plot.right() + self.gutter / 2. - LINE_HEIGHT / 2.,
                        y: OUTER_PAD,
                        width: LINE_HEIGHT,
                        height: contexts[index].width(measure),
                    }
                } else {
                    Rect {
                        x: self.plot.right() - OUTER_PAD - contexts[index].width(measure),
                        y: self.time_row - LINE_HEIGHT / 2.,
                        width: contexts[index].width(measure),
                        height: LINE_HEIGHT,
                    }
                },
                text: match caption {
                    "hms" => "Time in hours, minutes and seconds",
                    "s" => "Time in seconds",
                    "#" => "Time in samples",
                    "Hz" => "Frequency in Hz",
                    "kHz" => "Frequency in kHz",
                    "MHz" => "Frequency in MHz",
                    "GHz" => "Frequency in GHz",
                    _ => caption,
                },
                units: match caption {
                    "hms" => "s",
                    "#" => "samples",
                    _ => caption,
                },
                dates: (caption == "UTC").then_some(self.utc_dates).flatten(),
                per_pixel: [self.per_pixel.0, self.per_pixel.1][index]
                    / match caption {
                        "kHz" => 1e3,
                        "MHz" => 1e6,
                        "GHz" => 1e9,
                        _ => 1.,
                    },
            })
        })
    }

    pub fn measure_view(
        panel: Size<Pixels>,
        scale: f32,
        extents: Extents,
        measure: &dyn LabelMeasure,
        held: Held,
    ) -> Option<Self> {
        let orientation = extents.orientation;
        let vertical = orientation.vertical();
        let caption = extents.frequency_unit.symbol();
        let band = ruler_band(measure).max(held.gutter);
        let scale = if scale > 0. { scale } else { 1. };
        let ceil = |value: f32| (value * scale).ceil() / scale;
        let floor = |value: f32| (value * scale).floor() / scale;
        let height = floor(f32::from(panel.height) - band);
        let utc_dates = extents.time.start.and_then(|start| {
            Some((
                start.shifted_seconds(extents.seconds.0)?,
                start.shifted_seconds(extents.seconds.1)?,
            ))
        });
        let time_date = (!vertical)
            .then_some(utc_dates)
            .flatten()
            .map(|(first, _)| first.format(9)[..10].to_owned());
        let time_caption = if extents.time.start.is_some() {
            "UTC"
        } else {
            extents.time.mode.caption()
        };
        let time_context = Caption {
            date: time_date.as_deref(),
            unit: time_caption,
        };
        let frequency_context = Caption {
            date: None,
            unit: caption,
        };
        let right_context = if vertical {
            time_context
        } else {
            frequency_context
        };
        let bottom_context = if vertical {
            frequency_context
        } else {
            time_context
        };
        let right_ticks = right_axis(extents, held, height, right_context.width(measure), measure);
        let gutter = ceil(band);
        let left = if vertical { 0. } else { ceil(OUTER_PAD) };
        let right = floor(f32::from(panel.width) - gutter);
        let plot = Rect {
            x: left,
            y: 0.,
            width: right - left,
            height,
        };
        if plot.width < 1. || plot.height < 1. {
            return None;
        }
        let bottom_ticks = bottom_axis(extents, held, plot, bottom_context.width(measure), measure);
        let (time, frequency) = if vertical {
            (right_ticks, bottom_ticks)
        } else {
            (bottom_ticks, right_ticks)
        };
        let bottom_row = plot.bottom() + (f32::from(panel.height) - plot.bottom()) / 2.;
        Some(Self {
            orientation,
            plot,
            time: time.ticks,
            time_scheme: time.scheme,
            frequency: frequency.ticks,
            frequency_scheme: frequency.scheme,
            caption: Some(caption),
            gutter,
            time_caption: if extents.time.start.is_some() {
                "UTC"
            } else {
                extents.time.mode.caption()
            },
            time_date,
            utc_dates,
            time_row: bottom_row,
            per_pixel: extents.per_pixel(plot, scale),
        })
    }
}

/// Keep human time ticks on the millisecond grid even when samples zoom closer.
fn time_tick_layout(
    kind: AxisKind,
    axis: Axis,
    labels: &LabelMetrics<'_>,
    held: Option<axis::TickScheme>,
    unit: FrequencyUnit,
) -> axis::TickLayout {
    let layout = axis::tick_layout_in(kind, axis, labels, held, Some(unit));
    let time = matches!(
        kind,
        AxisKind::PreciseTime | AxisKind::Seconds | AxisKind::UtcTime(_)
    );
    match layout.scheme {
        Some(scheme) if time && scheme.step < 0.001 => axis::tick_layout_in(
            kind,
            axis,
            labels,
            Some(axis::TickScheme::new(0.001, scheme.span)),
            Some(unit),
        ),
        _ => layout,
    }
}

fn bottom_axis(
    extents: Extents,
    held: Held,
    plot: Rect,
    context_width: f32,
    measure: &dyn LabelMeasure,
) -> axis::TickLayout {
    let (bottom_kind, bottom_min, bottom_max, bottom_held) = if extents.orientation.vertical() {
        (
            AxisKind::Frequency,
            extents.displayed_hertz().0,
            extents.displayed_hertz().1,
            held.frequency,
        )
    } else {
        (
            extents.time.kind(),
            extents.time.bounds(extents.seconds).0,
            extents.time.bounds(extents.seconds).1,
            held.time,
        )
    };
    let across = LabelMetrics::new(measure, LABEL_SIZE, LabelRun::Across)
        .keep_edge_marks()
        .after_tick(BOTTOM_LABEL_START);
    let mut bottom_ticks = time_tick_layout(
        bottom_kind,
        Axis {
            length: plot.width as i64,
            min: bottom_min,
            max: bottom_max,
            lead: 0,
            trail: 0,
        },
        &across,
        bottom_held,
        extents.frequency_unit,
    );
    let context_left = plot.width - OUTER_PAD - context_width;
    for tick in &mut bottom_ticks.ticks {
        let label_end =
            tick.offset as f32 + BOTTOM_LABEL_START + measure.width(&tick.label, LABEL_SIZE);
        if label_end + LABEL_PAD > context_left {
            tick.label.clear();
        }
    }
    bottom_ticks
}

fn right_axis(
    extents: Extents,
    held: Held,
    height: f32,
    context_width: f32,
    measure: &dyn LabelMeasure,
) -> axis::TickLayout {
    let vertical = extents.orientation.vertical();
    let ((min, max), kind, scheme) = if vertical {
        (
            extents.time.bounds(extents.seconds),
            extents.time.kind(),
            held.time,
        )
    } else {
        (
            extents.displayed_hertz(),
            AxisKind::Frequency,
            held.frequency,
        )
    };
    // Width is the ink extent along BOTH rulers, even though one is rotated.
    let vertical_labels = VerticalLabels(measure);
    let labels =
        LabelMetrics::new(&vertical_labels, LABEL_SIZE, LabelRun::Across).keep_edge_marks();
    let context_room = (context_width + OUTER_PAD + LABEL_PAD).ceil() as i64;
    let edge = OUTER_PAD.ceil() as i64;
    time_tick_layout(
        kind,
        Axis {
            length: height as i64,
            min,
            max,
            lead: if vertical { -context_room } else { -edge },
            trail: if vertical { -edge } else { -context_room },
        },
        &labels,
        scheme,
        extents.frequency_unit,
    )
}

/// Vertical UTC has date context in its passive unit hint, never in tick ink.
struct VerticalLabels<'a>(&'a dyn LabelMeasure);
impl LabelMeasure for VerticalLabels<'_> {
    fn localize(&self, text: &str, kind: AxisKind) -> String {
        let text = if matches!(kind, AxisKind::UtcTime(_)) {
            text.rsplit_once(' ').map_or(text, |(_, clock)| clock)
        } else {
            text
        };
        self.0.localize(text, kind)
    }
    fn width(&self, text: &str, size: f32) -> f32 {
        self.0.width(text, size)
    }
    fn digit_height(&self, size: f32) -> f32 {
        self.0.digit_height(size)
    }
}

/// Common cross-axis band for either ruler and the upright stock corner control.
pub(crate) fn ruler_band(measure: &dyn LabelMeasure) -> f32 {
    // Stock xsmall outline: 0.75rem text, 0.25rem side padding, one-pixel border.
    let corner = ["A/A", "A/R", "R/A", "R/R"]
        .into_iter()
        .map(|text| measure.width(text, 12.))
        .fold(0., f32::max)
        + 10.;
    (1. + 2. * LABEL_PAD + measure.digit_height(LABEL_SIZE))
        .max(corner)
        .ceil()
}

#[derive(Clone, Copy)]
struct Caption<'a> {
    date: Option<&'a str>,
    unit: &'static str,
}
impl Caption<'_> {
    fn width(self, measure: &dyn LabelMeasure) -> f32 {
        measure.width(self.unit, LABEL_SIZE)
            + self
                .date
                .map_or(0., |date| measure.width(date, LABEL_SIZE) + LABEL_PAD)
    }
}

/// The window's font, measured the way the tick policy needs it measured.
///
/// [`LabelMeasure::width`] has to answer the same for any digit standing in
/// any place, because the gutter is reserved from a row of zeros before a
/// single tick has been chosen. Most faces give that, and none is obliged to:
/// a font with proportional figures would make that reservation a guess, and a
/// label would then run into the plot beside it.
///
/// Two things are done about it, and neither is a proof. Tabular figures are
/// asked for through the `tnum` feature, which every face that has one uses to
/// give its digits a single advance and no kerning between them. And every
/// digit is then measured as the widest digit the face reports, so a face
/// without the feature is still measured on its widest rather than on whichever
/// digits the value happened to have.
///
/// What is left is contextual shaping between a pair of digits in a face that
/// has neither `tnum` nor uniform advances. Bounding that would mean measuring
/// every number the axis could print, and no measure can. The residue is a
/// label a pixel or two wider than the gutter allowed for, on a desktop font
/// chosen for a user interface, which is why it is named here rather than
/// solved.
pub struct Labels {
    text: std::rc::Rc<gpui_kit::WindowTextSystem>,
    font: Font,
    font_id: FontId,
    /// The digit every other digit is measured as.
    widest: char,
}

impl Labels {
    /// Take the font the window is drawing with, asking it for tabular
    /// figures.
    pub fn new(window: &Window) -> Self {
        let text = window.text_system().clone();
        let mut font = window.text_style().font();
        font.features = tabular(&font.features);
        let font_id = text.resolve_font(&font);
        let widest = crate::numbers::current()
            .digits()
            .into_iter()
            .max_by(|a, b| advance(&text, font_id, *a).total_cmp(&advance(&text, font_id, *b)))
            .unwrap_or('0');
        Self {
            text,
            font,
            font_id,
            widest,
        }
    }

    /// One label, shaped and ready to paint.
    fn shape(&self, text: &str, color: Hsla) -> gpui_kit::ShapedLine {
        let run = gpui_kit::TextRun {
            len: text.len(),
            font: self.font.clone(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        self.text
            .shape_line(text.to_owned().into(), px(LABEL_SIZE), &[run], None)
    }

    /// Where the top of a line box goes for its ink to sit centred on `y`.
    ///
    /// A label is placed by the ink a digit puts on the canvas, which is
    /// neither the line box nor the em: a row of figures carries no descender
    /// and no ascender, so centring the box would sit every label low.
    fn line_top(&self, y: f32, line: &gpui_kit::ShapedLine) -> f32 {
        let size = px(LABEL_SIZE);
        let cap = f32::from(self.text.cap_height(self.font_id, size));
        // Painting uses the shaped line's metrics, which can differ from the
        // font metrics (notably on Linux).
        let baseline = (LINE_HEIGHT + f32::from(line.ascent) - f32::from(line.descent)) / 2.0;
        y + cap / 2.0 - baseline
    }
}

/// The box a single label is laid out in.
const LINE_HEIGHT: f32 = LABEL_SIZE * 1.4;

/// The window's own font features with `tnum` added.
///
/// Whatever the theme asked for is kept: this adds one feature rather than
/// replacing the set, so a face configured with ligatures off stays that way.
fn tabular(features: &gpui_kit::FontFeatures) -> gpui_kit::FontFeatures {
    const TABULAR: &str = "tnum";
    let mut tags: Vec<(String, u32)> = features
        .tag_value_list()
        .iter()
        .filter(|(tag, _)| tag != TABULAR)
        .cloned()
        .collect();
    tags.push((TABULAR.to_owned(), 1));
    gpui_kit::FontFeatures(std::sync::Arc::new(tags))
}

fn advance(text: &gpui_kit::WindowTextSystem, font_id: FontId, digit: char) -> f32 {
    text.advance(font_id, px(LABEL_SIZE), digit)
        .map_or(0.0, |size| f32::from(size.width))
}

impl LabelMeasure for Labels {
    fn localize(&self, text: &str, kind: AxisKind) -> String {
        crate::numbers::current().axis_label(text, kind)
    }

    fn width(&self, text: &str, size: f32) -> f32 {
        // Digits normalized, so that what a row of zeros measures bounds what
        // any number in their place will measure. Nothing else is touched: the
        // separators and the sign shape as they will be drawn.
        let uniform: String = text
            .chars()
            .map(|c| {
                if crate::numbers::current().digits().contains(&c) {
                    self.widest
                } else {
                    c
                }
            })
            .collect();
        let run = gpui_kit::TextRun {
            len: uniform.len(),
            font: self.font.clone(),
            color: Hsla::default(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        f32::from(
            self.text
                .layout_line(&uniform, px(size), &[run], None)
                .width,
        )
    }

    fn digit_height(&self, size: f32) -> f32 {
        // Cap height rather than line height: lining figures reach exactly as
        // high as a capital and no lower than the baseline, and an axis spaced
        // by the line box would leave a third of itself empty for strokes no
        // label draws.
        f32::from(self.text.cap_height(self.font_id, px(size)))
    }
}

/// Text position in the panel, independent of value-growth direction.
pub(crate) struct TextPlacement<'a> {
    pub text: &'a str,
    pub x: f32,
    pub y: f32,
    pub rotated: bool,
}

impl Frame {
    fn contexts(&self) -> [Caption<'_>; 2] {
        [
            Caption {
                date: self.time_date.as_deref(),
                unit: self.time_caption,
            },
            Caption {
                date: None,
                unit: self.caption.unwrap_or(""),
            },
        ]
    }

    pub(crate) fn text_placements(&self, measure: &dyn LabelMeasure) -> Vec<TextPlacement<'_>> {
        let mut placed = Vec::new();
        for (ticks, bottom, increasing_down) in [
            (&self.time, !self.orientation.vertical(), true),
            (&self.frequency, self.orientation.vertical(), false),
        ] {
            for tick in ticks.iter().filter(|tick| !tick.label.is_empty()) {
                let along = if increasing_down {
                    self.plot.y + tick.offset as f32
                } else {
                    self.plot.bottom() - tick.offset as f32
                };
                let (x, y) = if bottom {
                    (
                        self.plot.x + tick.offset as f32 + BOTTOM_LABEL_START,
                        self.time_row,
                    )
                } else {
                    (self.plot.right() + self.gutter / 2., along + 0.5)
                };
                placed.push(TextPlacement {
                    text: &tick.label,
                    x,
                    y,
                    rotated: !bottom,
                });
            }
        }
        for (index, context) in self.contexts().into_iter().enumerate() {
            let rotated = (index == 0) == self.orientation.vertical();
            let unit_width = measure.width(context.unit, LABEL_SIZE);
            let unit = if rotated {
                TextPlacement {
                    text: context.unit,
                    x: self.plot.right() + self.gutter / 2.,
                    y: OUTER_PAD + unit_width / 2.,
                    rotated,
                }
            } else {
                TextPlacement {
                    text: context.unit,
                    x: self.plot.right() - OUTER_PAD - unit_width,
                    y: self.time_row,
                    rotated,
                }
            };
            if let Some(date) = context.date {
                let width = measure.width(date, LABEL_SIZE);
                placed.push(TextPlacement {
                    text: date,
                    x: if rotated {
                        unit.x
                    } else {
                        unit.x - LABEL_PAD - width
                    },
                    y: if rotated {
                        OUTER_PAD + unit_width + LABEL_PAD + width / 2.
                    } else {
                        unit.y
                    },
                    rotated,
                });
            }
            placed.push(unit);
        }
        placed
    }
}

/// The Shell supplies only images shaped for the current request and style.
pub(crate) trait RotatedLabels {
    fn paint(&self, text: &str, color: Hsla, center: Point<Pixels>, window: &mut Window);
}

#[derive(Clone, Copy)]
pub(crate) struct Text<'a> {
    pub labels: &'a Labels,
    pub rotated: Option<&'a dyn RotatedLabels>,
}

/// The colours the marks are drawn in, taken from the window's theme.
#[derive(Debug, Clone, Copy)]
pub struct Colors {
    /// Lines crossing the picture.
    pub grid: Option<Hsla>,
    /// The ticks outside it.
    pub tick: Hsla,
    pub label: Hsla,
}

/// Paint one shaped label left-aligned at `at`, the only way axis text is
/// drawn here.
fn paint_label(
    shaped: &gpui_kit::ShapedLine,
    at: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let _ = shaped.paint(
        at,
        px(LINE_HEIGHT),
        gpui_kit::TextAlign::Left,
        None,
        window,
        cx,
    );
}

/// Draw the grid, the ticks and the labels around a plot.
///
/// `origin` is where the panel sits in the window; everything in [`Frame`] is
/// relative to it.
pub fn paint(
    frame: &Frame,
    origin: Point<Pixels>,
    text: Text<'_>,
    colors: Colors,
    window: &mut Window,
    cx: &mut App,
) {
    let Text { labels, rotated } = text;
    let plot = frame.plot;
    let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    let line = |window: &mut Window, x: f32, y: f32, w: f32, h: f32, color: Hsla| {
        window.paint_quad(fill(
            Bounds {
                origin: at(x, y),
                size: size(px(w), px(h)),
            },
            color,
        ));
    };

    for (ticks, bottom, increasing_down) in [
        (&frame.time, !frame.orientation.vertical(), true),
        (&frame.frequency, frame.orientation.vertical(), false),
    ] {
        for tick in ticks {
            let (x, y) = if bottom {
                (plot.x + tick.offset as f32, plot.bottom())
            } else {
                (
                    plot.right(),
                    if increasing_down {
                        plot.y + tick.offset as f32
                    } else {
                        plot.bottom() - tick.offset as f32
                    },
                )
            };
            if let Some(grid) = colors.grid {
                let (gx, gy, width, height) = if bottom {
                    (x, plot.y, 1., plot.height)
                } else {
                    (plot.x, y, plot.width, 1.)
                };
                line(window, gx, gy, width, height, grid);
            }
            let (width, height) = if bottom {
                (1., TICK_LEN)
            } else {
                (TICK_LEN, 1.)
            };
            line(window, x, y, width, height, colors.tick);
        }
    }

    line(window, plot.x, plot.bottom(), plot.width, 1.0, colors.tick);
    // Join the minimap divider and close the ruler corner below.
    line(
        window,
        plot.right(),
        -1.0,
        1.0,
        plot.bottom() + 2.0,
        colors.tick,
    );

    for placed in frame.text_placements(labels) {
        if placed.rotated {
            if let Some(rotated) = rotated {
                rotated.paint(placed.text, colors.label, at(placed.x, placed.y), window);
            }
        } else {
            let shaped = labels.shape(placed.text, colors.label);
            paint_label(
                &shaped,
                at(placed.x, labels.line_top(placed.y, &shaped)),
                window,
                cx,
            );
        }
    }
}

#[cfg(test)]
include!("axes_support_test.rs");

#[cfg(test)]
#[path = "axes_test.rs"]
mod tests;
