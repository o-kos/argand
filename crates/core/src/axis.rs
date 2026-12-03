//! Where an axis puts its marks, and what they read as.
//!
//! A tick count picked in advance cannot know how long the axis is or how wide
//! its labels are, so it is wrong at both ends: eight marks across two thousand
//! pixels leave the plot empty, and the same eight across four hundred put
//! `12.579887 MHz` on top of `12.581887 MHz`.
//!
//! This module decides the other way round. It walks a ladder of round steps
//! from dense to sparse, formats what each one would print, measures it with
//! the font the plot draws with, and stops at the first step whose labels still
//! clear each other and the edge of the canvas. Only the accepted values come
//! back, so a caller cannot draw a grid line that no label agreed to.

use crate::frequency::{FrequencyFormat, FrequencyUnit};

/// What a label costs on the canvas, asked of whatever will draw it.
///
/// The layout below has to measure a candidate label before it can know
/// whether the step that produced it fits, and only the front end owns a font.
/// Two questions are enough for that, and neither of them names a glyph, an
/// image or a toolkit, so the policy stays here and the font stays there.
pub trait LabelMeasure {
    /// Front-end presentation, applied before measuring or selecting ticks.
    fn localize(&self, text: &str, _kind: AxisKind) -> String {
        text.to_owned()
    }

    /// Width of `text` in pixels at `size`.
    ///
    /// Putting any digit where any other digit stands must leave this
    /// unchanged, kerning and shaping included -- not merely equal advances
    /// glyph by glyph, since a pair kerned one way and not another moves the
    /// width of the string without moving the width of either glyph. A face
    /// with tabular figures and no digit kerning gives it.
    ///
    /// [`widest_labels`] reserves a gutter before any tick is chosen, and it
    /// can only do that by standing a row of zeros in for a number nobody has
    /// picked yet. Where the substitution moves the measurement, that bound is
    /// not a bound, and a label runs into the plot beside it.
    fn width(&self, text: &str, size: f32) -> f32;

    /// Height of the ink a numeric label puts on the canvas at `size`.
    fn digit_height(&self, size: f32) -> f32;
}

/// A chosen tick: the value, the label measured for it, and where it lands.
#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    pub value: f64,
    pub label: String,
    /// Pixels from the low-value end of the axis, in `0..length`.
    pub offset: i64,
}

/// An unlabeled intermediate tick between neighbouring major marks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinorTick {
    pub value: f64,
    /// Pixels from the low-value end of the axis, in `0..length`.
    pub offset: i64,
}

/// Minimum nominal on-screen spacing between neighbouring major marks (in
/// logical pixels, derived from `scheme.span` and axis length) before minor
/// ticks are inserted.
///
/// The threshold check applies a `1e-9` relative comparison slack so a spacing
/// that is mathematically exactly on the threshold stays excluded. Multiples of
/// the major step are excluded by index here; coinciding rounded offsets are
/// removed by GUI ruler painting.
pub const MINOR_TICK_THRESHOLD_PX: f64 = 24.0;

/// Minimum nominal on-screen spacing between neighbouring minor ticks (in
/// logical pixels, derived from `scheme.span` and axis length).
///
/// The qualification check applies a `1e-9` relative comparison slack so a
/// spacing that is mathematically exactly on the minimum gap is accepted.
pub const MINOR_TICK_MIN_GAP_PX: f64 = 10.0;

/// Relative tolerance for minor-tick spacing and floor comparisons.
const MINOR_SPACING_SLACK: f64 = 1e-9;

/// One axis to lay out.
///
/// `min` sits at offset 0 and `max` at offset `length - 1`, in that order, so a
/// frequency axis drawn upwards passes the room *below* the plot as `lead`.
/// Both give the pixels a label's ink may borrow past the end of the axis
/// before the canvas, or a panel sharing the same row, would clip it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis {
    pub length: i64,
    pub min: f64,
    pub max: f64,
    pub lead: i64,
    pub trail: i64,
}

/// What an axis prints, which fixes its ladder, its labels and its unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisKind {
    /// Seconds, on a clock ladder no finer than one second.
    Time,
    /// Clock labels with decimal subsecond steps for interactive time zoom.
    PreciseTime,
    /// UTC calendar labels with tick values kept in seconds from this origin.
    UtcTime(crate::RecordingTime),
    /// Elapsed seconds on a decimal ladder, with fractional tick precision.
    Seconds,
    /// Nonnegative integer sample indices on a decimal ladder.
    Samples,
    /// Hertz, scaled to one unit chosen for the whole axis.
    Frequency,
    /// Whole decibels.
    Decibels,
}

fn utc_tick(start: crate::RecordingTime, value: f64, first: f64, precision: usize) -> String {
    let Some(time) = start.shifted_seconds(value) else {
        return "Out of range".into();
    };
    let stamp = time.format(precision);
    let clock = stamp[11..].trim_end_matches('Z');
    let first = start.shifted_seconds(first).map(|time| time.format(9));
    if first.is_some_and(|first| first[..10] != stamp[..10]) {
        format!("{} {clock}", &stamp[5..10])
    } else {
        clock.to_owned()
    }
}

/// How labels sit on the axis, which decides what has to clear what.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelRun {
    /// Side by side along the axis: the measured width of each label decides
    /// how close two ticks may be.
    Across,
    /// Stacked across it: a digit's ink height decides, whatever they say.
    Down,
}

/// The font the labels will be drawn with, and the spacing measured from it.
pub struct LabelMetrics<'a> {
    measure: &'a dyn LabelMeasure,
    size: f32,
    run: LabelRun,
    start_offset: Option<f32>,
    keep_edge_marks: bool,
}

impl<'a> LabelMetrics<'a> {
    pub fn new(measure: &'a dyn LabelMeasure, size: f32, run: LabelRun) -> Self {
        Self {
            measure,
            size,
            run,
            start_offset: None,
            keep_edge_marks: false,
        }
    }

    /// Place labels after their tick in the increasing-offset direction.
    /// `gap` is the distance from the tick to the start of the label.
    pub fn after_tick(mut self, gap: f32) -> Self {
        self.start_offset = Some(gap);
        self
    }

    /// Keep valid marks when an edge label cannot fit, without changing spacing.
    pub fn keep_edge_marks(mut self) -> Self {
        self.keep_edge_marks = true;
        self
    }

    fn bounds(&self, offset: f64, extent: f64) -> (f64, f64) {
        let start = offset + self.start_offset.map_or(-extent / 2.0, f64::from);
        (start, start + extent)
    }

    /// Ink the label occupies along the axis.
    fn extent(&self, label: &str) -> f64 {
        match self.run {
            LabelRun::Across => f64::from(self.measure.width(label, self.size)),
            LabelRun::Down => f64::from(self.measure.digit_height(self.size)),
        }
    }

    /// Clear space two neighbouring labels have to keep.
    ///
    /// Two digits at the label size. Below that, `12` and `14` a few pixels
    /// apart read as one four-digit number; deriving it from the font rather
    /// than writing a pixel count down means it still holds if the label size
    /// changes.
    fn gap(&self) -> f64 {
        f64::from(self.measure.width("00", self.size))
    }
}

/// Steps to try, densest first, until one fits.
///
/// Both ladders start at the densest step the axis could possibly hold and
/// climb from there, so the search ends on a candidate rather than on running
/// out of them.
const CANDIDATES: usize = 40;

/// A day, where the clock stops naming steps and starts doubling.
const DAY: f64 = 86_400.0;

/// Whole-second steps a clock actually uses.
///
/// Decimal steps put marks at 250-second intervals, which read as `4.10` and
/// tell nobody anything.
const CLOCK_STEPS: [f64; 18] = [
    1.0, 2.0, 5.0, 10.0, 15.0, 30.0, // seconds
    60.0, 120.0, 300.0, 600.0, 900.0, 1800.0, // minutes
    3600.0, 7200.0, 10800.0, 21600.0, 43200.0, // hours
    DAY,
];

/// Tick spacing and clock format retained while panning a view.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TickScheme {
    pub step: f64,
    pub span: f64,
    frequency_unit: Option<FrequencyUnit>,
}

impl TickScheme {
    pub fn new(step: f64, span: f64) -> Self {
        Self {
            step,
            span,
            frequency_unit: None,
        }
    }

    pub fn with_frequency_unit(mut self, unit: FrequencyUnit) -> Self {
        self.frequency_unit = Some(unit);
        self
    }

    pub fn frequency_unit(self) -> Option<FrequencyUnit> {
        self.frequency_unit
    }

    /// Format an exact integer sample index without a floating-point conversion.
    pub fn sample_label(value: i128) -> String {
        format!("#{value}")
    }

    /// Format another value with this ruler's selected unit and precision.
    /// `min` and `max` are the same visible bounds used to select the ticks.
    pub fn label(self, kind: AxisKind, value: f64, min: f64, max: f64) -> String {
        let step = self.step;
        match kind {
            AxisKind::PreciseTime => format_time(value, self.span, step),
            AxisKind::UtcTime(start) => utc_tick(start, value, min, decimal_precision(step).min(9)),
            AxisKind::Seconds => {
                format!("{value:.precision$} s", precision = decimal_precision(step))
            }
            AxisKind::Samples => format!("#{value:.0}"),
            AxisKind::Frequency => FrequencyFormat::step(
                self.frequency_unit
                    .unwrap_or_else(|| FrequencyUnit::magnitude(min, max)),
                step,
            )
            .format(value),
            _ => format_label(kind, value, min, max, step),
        }
    }
}

pub struct TickLayout {
    pub ticks: Vec<Tick>,
    pub scheme: Option<TickScheme>,
}

/// The ticks this axis accepts: the densest round step whose labels still read.
/// For a captioned frequency axis, use tick_layout and caption with its accepted scheme.
pub fn ticks(kind: AxisKind, axis: Axis, labels: &LabelMetrics<'_>) -> Vec<Tick> {
    tick_layout(kind, axis, labels, None).ticks
}

/// Reuse a scheme during panning, or choose the densest readable spacing.
/// A retained scheme keeps every grid mark, hiding only colliding labels.
pub fn tick_layout(
    kind: AxisKind,
    axis: Axis,
    labels: &LabelMetrics<'_>,
    held: Option<TickScheme>,
) -> TickLayout {
    let unit = (kind == AxisKind::Frequency).then(|| {
        FrequencyUnit::coordinates(
            axis.min,
            axis.max,
            (axis.max - axis.min) / axis.length.max(1) as f64,
        )
    });
    tick_layout_in(kind, axis, labels, held, unit)
}

/// Lay out ticks in the document/report's already selected common frequency unit.
pub fn tick_layout_in(
    kind: AxisKind,
    axis: Axis,
    labels: &LabelMetrics<'_>,
    held: Option<TickScheme>,
    unit: Option<FrequencyUnit>,
) -> TickLayout {
    let unit = (kind == AxisKind::Frequency).then_some(unit).flatten();
    let empty = || TickLayout {
        ticks: Vec::new(),
        scheme: None,
    };
    let span = axis.max - axis.min;
    if kind == AxisKind::Samples && (axis.min < 0. || axis.max > u64::MAX as f64) {
        return empty();
    }
    if axis.length < 2 || !axis.min.is_finite() || !span.is_finite() || span <= 0.0 {
        return empty();
    }
    if let Some(mut scheme) = held.filter(|s| {
        s.step.is_finite()
            && s.step > 0.
            && s.span.is_finite()
            && s.span > 0.
            && (kind != AxisKind::Samples || (s.step >= 1. && s.step.fract() == 0.))
    }) {
        if scheme.frequency_unit.is_none() {
            scheme.frequency_unit = unit;
        }
        let mut placed = place(kind, axis, scheme, labels, true);
        let mut end = f64::NEG_INFINITY;
        for item in &mut placed {
            if item.tick.label.is_empty() {
                continue;
            }
            if item.start - end < labels.gap() {
                item.tick.label.clear();
            } else {
                end = item.end;
            }
        }
        return TickLayout {
            ticks: placed.into_iter().map(|p| p.tick).collect(),
            scheme: Some(scheme),
        };
    }
    let length = axis.length as f64;
    let most = (length / labels.gap()).clamp(1.0, length);
    for step in ladder(kind, span / most) {
        let mut scheme = TickScheme::new(step, span);
        scheme.frequency_unit = unit;
        let placed = place(kind, axis, scheme, labels, false);
        if !placed.is_empty() && readable(&placed, labels.gap()) {
            let placed = if labels.keep_edge_marks {
                place(kind, axis, scheme, labels, true)
            } else {
                placed
            };
            return TickLayout {
                ticks: placed.into_iter().map(|p| p.tick).collect(),
                scheme: Some(scheme),
            };
        }
    }
    empty()
}

/// Allowed subdivisions (densest first) for each whole-second clock step.
const CLOCK_MINOR_DIVISORS: &[(f64, &[u32])] = &[
    (1.0, &[5, 2]),
    (2.0, &[4, 2]),
    (5.0, &[5, 2]),
    (10.0, &[5, 2]),
    (15.0, &[3]),
    (30.0, &[6, 3]),
    (60.0, &[6, 3, 2]),
    (120.0, &[4, 2]),
    (300.0, &[5, 2]),
    (600.0, &[5, 2]),
    (900.0, &[3]),
    (1800.0, &[6, 3, 2]),
    (3600.0, &[6, 4, 3, 2]),
    (7200.0, &[4, 2]),
    (10800.0, &[6, 3]),
    (21600.0, &[6, 3, 2]),
    (43200.0, &[6, 4, 3, 2]),
    (DAY, &[4, 3, 2]),
];

fn minor_divisors(kind: AxisKind, step: f64) -> &'static [u32] {
    let uses_clock = matches!(kind, AxisKind::Time)
        || (matches!(kind, AxisKind::PreciseTime | AxisKind::UtcTime(_)) && step >= 1.0);
    if uses_clock {
        if step > DAY * (1.0 + 1e-9) {
            return &[4, 2];
        }
        return CLOCK_MINOR_DIVISORS
            .iter()
            .find(|(clock_step, _)| (step - clock_step).abs() <= clock_step * 1e-9)
            .map_or(&[], |(_, divisors)| *divisors);
    }
    let exponent = step.log10().floor() as i32;
    let mantissa = (step / 10f64.powi(exponent)).round() as u32;
    match mantissa {
        1 | 10 => &[5, 2],
        2 => &[4, 2],
        5 => &[5, 2],
        _ => &[],
    }
}

fn select_minor_divisor(kind: AxisKind, scheme: TickScheme, axis_length: i64) -> Option<u32> {
    let last_px = (axis_length - 1) as f64;
    let product = scheme.step * last_px;
    let major_spacing = if product.is_finite() {
        product / scheme.span
    } else {
        (scheme.step / scheme.span) * last_px
    };
    if !major_spacing.is_finite()
        || major_spacing <= MINOR_TICK_THRESHOLD_PX * (1.0 + MINOR_SPACING_SLACK)
    {
        return None;
    }
    let is_time = matches!(
        kind,
        AxisKind::Time | AxisKind::PreciseTime | AxisKind::UtcTime(_) | AxisKind::Seconds
    );
    let sample_step = (kind == AxisKind::Samples).then_some(scheme.step as i128);
    minor_divisors(kind, scheme.step)
        .iter()
        .copied()
        .find(|&divisor| {
            let minor_step = scheme.step / f64::from(divisor);
            if !minor_step.is_finite() || minor_step <= 0.0 {
                return false;
            }
            if is_time && minor_step < 0.001 * (1.0 - MINOR_SPACING_SLACK) {
                return false;
            }
            if let Some(step_int) = sample_step
                && step_int % i128::from(divisor) != 0
            {
                return false;
            }
            major_spacing / f64::from(divisor)
                >= MINOR_TICK_MIN_GAP_PX * (1.0 - MINOR_SPACING_SLACK)
        })
}

/// Unlabeled intermediate ticks for an accepted major [`TickScheme`].
///
/// The subdivision divisor is chosen from the nominal on-screen major spacing
/// derived from `scheme.span` (the span `scheme.step` was selected for) and
/// `axis.length`, when that spacing exceeds [`MINOR_TICK_THRESHOLD_PX`] and the
/// minor spacing is at least [`MINOR_TICK_MIN_GAP_PX`] logical pixels (both
/// comparisons apply a `1e-9` relative slack so exact-boundary ratios behave
/// consistently; rounded pixel offsets may come one pixel closer). Using
/// `scheme.span` keeps minor density constant while a
/// scheme is held during panning. Marks are never emitted at a multiple of the
/// major step; at magnitudes where `f64` spacing exceeds the minor step,
/// distinct indices can round to one offset, and the ruler painting drops any
/// minor mark that coincides with a placed major mark. Like [`tick_layout_in`],
/// a mark may lie outside `[axis.min, axis.max]` by up to one pixel. For
/// [`AxisKind::Samples`], any exact integer index that cannot be represented
/// without loss in `f64` is skipped.
pub fn minor_ticks(kind: AxisKind, axis: Axis, scheme: TickScheme) -> Vec<MinorTick> {
    let span = axis.max - axis.min;
    if axis.length < 2
        || !axis.min.is_finite()
        || !span.is_finite()
        || span <= 0.0
        || !scheme.step.is_finite()
        || scheme.step <= 0.0
        || !scheme.span.is_finite()
        || scheme.span <= 0.0
    {
        return Vec::new();
    }
    if kind == AxisKind::Samples
        && (axis.min < 0.0
            || axis.max > u64::MAX as f64
            || scheme.step < 1.0
            || scheme.step.fract() != 0.0)
    {
        return Vec::new();
    }
    let Some(divisor) = select_minor_divisor(kind, scheme, axis.length) else {
        return Vec::new();
    };

    let sample_minor_step =
        (kind == AxisKind::Samples).then(|| scheme.step as i128 / i128::from(divisor));
    let minor_step = sample_minor_step.map_or(scheme.step / f64::from(divisor), |s| s as f64);
    if !minor_step.is_finite() || minor_step <= 0.0 {
        return Vec::new();
    }
    let slack = |quotient: f64| (quotient.abs().max(1.0) * 8.0 * f64::EPSILON).min(1.0 / 1024.0);
    let (lower, upper) = (axis.min / minor_step, axis.max / minor_step);
    if !lower.is_finite() || !upper.is_finite() {
        return Vec::new();
    }
    let low = (lower - slack(lower)).ceil();
    let high = (upper + slack(upper)).floor();

    const INDEX_LIMIT: f64 = 9_007_199_254_740_992.0;
    if low.abs() > INDEX_LIMIT || high.abs() > INDEX_LIMIT {
        return Vec::new();
    }
    if !(0.0..axis.length as f64).contains(&(high - low)) {
        return Vec::new();
    }

    let (first, last) = (low as i64, high as i64);
    let last_px = (axis.length - 1) as f64;
    let scale = last_px / span;
    let pixel = span / last_px;
    let mut marks = Vec::new();
    for k in first..=last {
        if k.rem_euclid(i64::from(divisor)) == 0 {
            continue;
        }
        let (value, delta) = match sample_minor_step {
            Some(step_int) => {
                let exact = i128::from(k) * step_int;
                let value = exact as f64;
                if !value.is_finite() || value.fract() != 0.0 || value as i128 != exact {
                    continue;
                }
                let delta = if axis.min.fract() == 0.0 {
                    (exact - axis.min as i128) as f64
                } else {
                    value - axis.min
                };
                (value, delta)
            }
            None => {
                let value = k as f64 * minor_step;
                (value, value - axis.min)
            }
        };
        if !value.is_finite() || escape(value, axis) > pixel {
            continue;
        }
        let pos = if scale.is_finite() {
            delta * scale
        } else {
            (delta / span) * last_px
        };
        if !pos.is_finite() {
            continue;
        }
        let offset = pos.round().clamp(0.0, last_px) as i64;
        marks.push(MinorTick { value, offset });
    }
    marks
}

/// The unit this axis prints in, named once instead of on every tick.
///
/// Frequency captions consume the accepted layout scheme, including retained units.
/// `None` without an accepted frequency scheme, or where labels carry their own meaning.
pub fn caption(kind: AxisKind, scheme: Option<TickScheme>) -> Option<&'static str> {
    match kind {
        AxisKind::Time
        | AxisKind::PreciseTime
        | AxisKind::UtcTime(_)
        | AxisKind::Seconds
        | AxisKind::Samples => None,
        AxisKind::Frequency => scheme
            .and_then(|scheme| scheme.frequency_unit())
            .map(FrequencyUnit::symbol),
        AxisKind::Decibels => Some("dB"),
    }
}

/// The widest label an axis of this kind could print over `min..max`.
///
/// A gutter has to be reserved before any tick is chosen, so this bounds the
/// label rather than predicting it. The bound is built from zeros, which stand
/// in exactly for the value they replace as long as the measure keeps its side
/// of [`LabelMeasure::width`] and measures one digit like any other.
///
/// More than one candidate comes back where more than one could be the widest,
/// because the caller has the font and this does not: which of two strings takes
/// more room is a question about glyphs, not about characters.
pub fn widest_labels(kind: AxisKind, min: f64, max: f64) -> Vec<String> {
    let sign = if min < 0.0 { "-" } else { "" };
    let peak = min.abs().max(max.abs());
    match kind {
        AxisKind::Time => match clock_of(min, max) {
            Clock::HoursMinutesSeconds => vec![format!("{sign}{}:00:00", (peak / 3600.0) as u64)],
            Clock::MinutesSeconds => vec![format!("{sign}{}.00", (peak / 60.0) as u64)],
        },
        AxisKind::Seconds => vec![format!("{sign}{peak:.9} s")],
        AxisKind::Samples => vec![format!("#{peak:.0}")],
        AxisKind::UtcTime(_) => vec!["00:00:00.000000000".into()],
        AxisKind::PreciseTime => vec![format!("{sign}{}:00.000000000", (peak / 60.0) as u64)],
        // One unit for the whole axis, so the widest label is simply the
        // largest magnitude with every decimal that unit resolves to in use.
        AxisKind::Frequency => [
            FrequencyUnit::Hz,
            FrequencyUnit::KHz,
            FrequencyUnit::MHz,
            FrequencyUnit::GHz,
        ]
        .into_iter()
        .map(|unit| format!("{sign}{:.9}", peak / unit.divisor()))
        .collect(),
        AxisKind::Decibels => vec![
            format_label(kind, min, min, max, 1.),
            format_label(kind, max, min, max, 1.),
        ],
    }
}

/// A tick with the ink its label puts on the axis.
struct Placed {
    tick: Tick,
    start: f64,
    end: f64,
}

/// Every round multiple of `step` inside the axis, minus the outermost labels
/// the canvas cannot hold whole.
///
/// Values are `k * step` rather than a running sum: a tick at zero then comes
/// out exactly zero, and the last one has not drifted by an accumulated epsilon.
fn place(
    kind: AxisKind,
    axis: Axis,
    scheme: TickScheme,
    labels: &LabelMetrics<'_>,
    keep_edge_marks: bool,
) -> Vec<Placed> {
    let step = scheme.step;
    let span = axis.max - axis.min;
    let scale = (axis.length - 1) as f64 / span;
    // The slack absorbs the last bit of the division, so a range whose end sits
    // on a multiple keeps that tick even when the quotient comes back a hair
    // short of the whole number it should be. It is measured in multiples
    // rather than in seconds or hertz -- a slack in values wide enough to cover
    // the division at one end of a long axis reaches right past a narrow range
    // at the other -- and capped, so that at a large quotient it cannot grow
    // into a whole multiple and push the index count over the guard below.
    //
    // The cap is not itself a promise about where a tick lands: past about
    // `2^40 / step` the division's own error is already wider than it. What a
    // tick may not do is checked on the finished value, further down.
    let slack = |quotient: f64| (quotient.abs().max(1.0) * 8.0 * f64::EPSILON).min(1.0 / 1024.0);
    let (lower, upper) = (axis.min / step, axis.max / step);
    let low = (lower - slack(lower)).ceil();
    let high = (upper + slack(upper)).floor();
    // Both ends are checked before either is cast. Past `2^53` an index no
    // longer round-trips through `f64`, and past `i64` the cast saturates into
    // a tick at some arbitrary value; more marks than pixels is refused for the
    // same reason.
    const INDEX_LIMIT: f64 = 9_007_199_254_740_992.0;
    if low.abs() > INDEX_LIMIT || high.abs() > INDEX_LIMIT {
        return Vec::new();
    }
    if !(0.0..axis.length as f64).contains(&(high - low)) {
        return Vec::new();
    }
    let (first, last) = (low as i64, high as i64);

    let mut placed = Vec::new();
    for k in first..=last {
        let value = k as f64 * step;
        let label = if kind == AxisKind::Samples {
            // Preserve exact indexed tick multiplication past f64 integer precision.
            TickScheme::sample_label(k as i128 * step as i128)
        } else {
            scheme.label(kind, value, axis.min, axis.max)
        };
        let label = labels.measure.localize(&label, kind);
        let extent = labels.extent(&label);
        let offset = ((value - axis.min) * scale)
            .round()
            .clamp(0.0, (axis.length - 1) as f64);
        let (start, end) = labels.bounds(offset, extent);
        placed.push(Placed {
            tick: Tick {
                value,
                label,
                offset: offset as i64,
            },
            start,
            end,
        });
    }

    // Whatever the division, the addition and the multiplication did between
    // them, the finished value has to land where the axis can show it. Inside a
    // pixel of an end is a rounding artefact of that end, and keeping it is
    // what stops a range stopping at 0.3 with a step of 0.1 losing its last
    // tick to arithmetic nobody can see. Further out than a pixel is not an
    // artefact: it is a coordinate the caller never asked for.
    //
    // The distance is measured, not the widened end. `max + pixel` is itself a
    // sum that rounds, and where the pixel is small against the value it is
    // added to, that rounding swallows the very allowance being made.
    let pixel = span / (axis.length - 1) as f64;
    placed.retain(|p| escape(p.tick.value, axis) <= pixel);

    let lo = -(axis.lead as f64);
    let hi = (axis.length - 1 + axis.trail) as f64;
    if keep_edge_marks {
        for item in &mut placed {
            if item.start < lo || item.end > hi {
                item.tick.label.clear();
            }
        }
    } else {
        placed.retain(|p| p.start >= lo && p.end <= hi);
    }
    placed
}

/// How far a value lies outside the axis, and zero when it lies inside.
///
/// Subtracting two nearby values is exact where adding a small allowance to a
/// large end is not, which is why the comparison is made this way round.
fn escape(value: f64, axis: Axis) -> f64 {
    if value < axis.min {
        axis.min - value
    } else if value > axis.max {
        value - axis.max
    } else {
        0.0
    }
}

/// Whether neighbouring labels stay apart and stay distinct.
///
/// The equality test is one rule where a resolution floor per axis would be
/// three: it stops a half-decibel step printing `-60` twice and a sub-hertz
/// step printing the same megahertz value twice, and it keeps holding if a
/// formatter changes.
fn readable(placed: &[Placed], gap: f64) -> bool {
    placed.windows(2).all(|pair| {
        let (a, b) = (&pair[0], &pair[1]);
        a.tick.label != b.tick.label && b.start - a.end >= gap
    })
}

/// Round steps for this kind of axis, densest first, starting at `from`.
fn ladder(kind: AxisKind, from: f64) -> Vec<f64> {
    match kind {
        AxisKind::Time => clock_ladder(from),
        AxisKind::PreciseTime | AxisKind::UtcTime(_) => decimal_ladder(from.max(1e-9))
            .into_iter()
            .take_while(|step| *step < 1.0)
            .chain(clock_ladder(from.max(1.0)))
            .collect(),
        AxisKind::Seconds => decimal_ladder(from.max(1e-9)),
        AxisKind::Samples => decimal_ladder(from.max(1.)),
        _ => decimal_ladder(from),
    }
}

/// `1`, `2` or `5` times a power of ten, from the first one at least `from`.
fn decimal_ladder(from: f64) -> Vec<f64> {
    // The decade is held inside the normal range. Below it, `powi` underflows
    // to zero, and a decade of zero neither produces a step nor grows when it
    // is multiplied, so the search would spin for ever on a span too small to
    // label at all.
    let exponent = if from.is_finite() && from > 0.0 {
        from.log10().floor().clamp(-300.0, 300.0)
    } else {
        -300.0
    };
    let mut decade = 10f64.powi(exponent as i32);
    let mut steps = Vec::with_capacity(CANDIDATES);
    while steps.len() < CANDIDATES && decade.is_finite() {
        for mantissa in [1.0, 2.0, 5.0] {
            let step = mantissa * decade;
            if step >= from * (1.0 - 1e-9) {
                steps.push(step);
            }
        }
        decade *= 10.0;
    }
    steps
}

/// The clock ladder, extended past a day by doubling: nothing beyond that is
/// rounder than another day, and it keeps doubling until it has passed `from`,
/// so a span of any length ends on a candidate.
fn clock_ladder(from: f64) -> Vec<f64> {
    let mut steps: Vec<f64> = CLOCK_STEPS.iter().copied().filter(|s| *s >= from).collect();
    let mut step = DAY;
    while steps.len() < CANDIDATES && step.is_finite() {
        step *= 2.0;
        if step >= from {
            steps.push(step);
        }
    }
    steps
}

/// Which clock format an axis prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Clock {
    HoursMinutesSeconds,
    MinutesSeconds,
}

/// The format follows the span the axis covers, not where on the recording it
/// starts.
///
/// Going by the largest time printed was tried first, to keep the minutes field
/// under sixty. It makes the format depend on where the window sits: panning a
/// one-minute selection across the hour mark changes every label without
/// changing the zoom. A minutes field that counts past sixty is the smaller
/// oddity, and tying the format to the zoom alone is what a reader can predict.
fn clock_of(min: f64, max: f64) -> Clock {
    if max - min >= 3600.0 {
        Clock::HoursMinutesSeconds
    } else {
        Clock::MinutesSeconds
    }
}

fn format_label(kind: AxisKind, value: f64, min: f64, max: f64, step: f64) -> String {
    match kind {
        AxisKind::UtcTime(start) => start
            .shifted_seconds(value)
            .map_or_else(|| "Out of range".into(), |time| time.format(3)),
        AxisKind::Time | AxisKind::PreciseTime => format_clock(value, clock_of(min, max)),
        AxisKind::Frequency => {
            FrequencyFormat::step(FrequencyUnit::magnitude(min, max), step).format(value)
        }
        AxisKind::Seconds => format!("{value} s"),
        AxisKind::Samples => format!("#{value:.0}"),
        AxisKind::Decibels => format!("{value:.0}"),
    }
}

/// A time-axis label: `1:02:09` once the axis reaches an hour, `3.07` below it.
///
/// Seconds are whole because the ladder never steps finer than one, so no
/// label needs a fraction and none carries one.
fn format_clock(seconds: f64, clock: Clock) -> String {
    let sign = if seconds < 0.0 { "-" } else { "" };
    let total = seconds.abs().round() as u64;
    let (hours, minutes, secs) = (total / 3600, (total % 3600) / 60, total % 60);
    match clock {
        Clock::HoursMinutesSeconds => format!("{sign}{hours}:{minutes:02}:{secs:02}"),
        Clock::MinutesSeconds => format!("{sign}{}.{secs:02}", total / 60),
    }
}

/// Format interactive clock time using the same precision as the ruler.
pub fn format_time(seconds: f64, span: f64, step: f64) -> String {
    format_precise_clock(seconds, clock_of(0., span), step)
}

fn decimal_precision(step: f64) -> usize {
    (-step.log10()).ceil().clamp(0.0, 9.0) as usize
}

/// Fractional seconds need an unambiguous separator from minutes.
fn format_precise_clock(seconds: f64, clock: Clock, step: f64) -> String {
    if step >= 1.0 {
        return format_clock(seconds, clock);
    }
    let decimals = decimal_precision(step);
    let factor = 10_f64.powi(decimals as i32);
    let rounded = (seconds.abs() * factor).round() / factor;
    let minutes = (rounded / 60.0).floor() as u64;
    let remainder = rounded - minutes as f64 * 60.0;
    let sign = if seconds < 0.0 { "-" } else { "" };
    let prefix = match clock {
        Clock::HoursMinutesSeconds => format!("{}:{:02}", minutes / 60, minutes % 60),
        Clock::MinutesSeconds => minutes.to_string(),
    };
    format!(
        "{sign}{prefix}:{remainder:0width$.decimals$}",
        width = decimals + 3
    )
}

#[cfg(test)]
mod tests {
    include!("axis_tests.rs");
}
