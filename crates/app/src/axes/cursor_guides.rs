//! Transient ruler readouts; no analysis or layout changes on modifier input.

use super::*;
use std::{cell::RefCell, rc::Rc};

/// The badge's corner radius.
const BADGE_RADIUS: f32 = 3.;
/// The width of the paper-coloured ring around a badge.
const BADGE_RING: f32 = 1.;

#[derive(Clone)]
pub struct CursorGuides {
    pub extents: Extents,
    pub metrics: BadgeMetrics,
    pub ink: Hsla,
    pub paper: Hsla,
}

#[derive(Clone, Default)]
pub struct BadgeMetrics(Rc<RefCell<Option<MeasuredBadges>>>);

#[derive(Clone, PartialEq)]
struct BadgeKey {
    plot: Rect,
    extents: Extents,
    scale: f32,
    font: Font,
    schemes: [Option<axis::TickScheme>; 2],
}

struct MeasuredBadges {
    key: BadgeKey,
    widths: [f32; 2],
}

impl BadgeMetrics {
    fn get(&self, key: BadgeKey, labels: &dyn LabelMeasure) -> [f32; 2] {
        let mut cached = self.0.borrow_mut();
        if let Some(measured) = cached.as_ref().filter(|measured| measured.key == key) {
            return measured.widths;
        }
        // The numeric locale is immutable after startup; it needs no invalidation.
        let widths = measure_badges(key.plot, key.extents, key.schemes, labels);
        *cached = Some(MeasuredBadges { key, widths });
        widths
    }
}

impl CursorGuides {
    fn readout(
        &self,
        frame: &Frame,
        pointer: Point<Pixels>,
        labels: &dyn LabelMeasure,
    ) -> Option<Readout> {
        Readout::ruler(
            frame.plot,
            self.extents,
            [frame.time_scheme, frame.frequency_scheme],
            pointer,
            labels,
        )
    }

    pub(crate) fn rotated_request(
        &self,
        frame: &Frame,
        panel: Bounds<Pixels>,
        labels: &Labels,
        window: &Window,
    ) -> Option<(String, Hsla)> {
        if !window.modifiers().alt || !window.is_window_active() {
            return None;
        }
        let readout = self.readout(frame, window.mouse_position() - panel.origin, labels)?;
        Some((
            if frame.orientation.vertical() {
                readout.time
            } else {
                readout.frequency
            },
            self.paper,
        ))
    }

    pub fn paint(
        &self,
        frame: &Frame,
        panel: Bounds<Pixels>,
        labels: &Labels,
        window: &mut Window,
        rotated: Option<&dyn RotatedLabels>,
        cx: &mut App,
    ) {
        if !window.modifiers().alt || !window.is_window_active() {
            return;
        }
        let pointer = window.mouse_position() - panel.origin;
        let Some(readout) = self.readout(frame, pointer, labels) else {
            return;
        };
        let widths = self.metrics.get(
            BadgeKey {
                plot: frame.plot,
                extents: self.extents,
                scale: window.scale_factor(),
                font: labels.font.clone(),
                schemes: [frame.time_scheme, frame.frequency_scheme],
            },
            labels,
        );
        let vertical = frame.orientation.vertical();
        let ordered_widths = if vertical {
            [widths[1], widths[0]]
        } else {
            widths
        };
        let positions = badge_rects(
            frame,
            panel.size,
            pointer,
            ordered_widths,
            labels,
            window.scale_factor(),
        );
        let leaders = badge_leaders(frame.plot, pointer, positions, window.scale_factor());
        window.with_content_mask(Some(gpui_kit::ContentMask { bounds: panel }), |window| {
            // Rings first, so the guide lines run over them into the badge fill.
            for rect in positions {
                selection_badges::callout(
                    rect,
                    BADGE_RADIUS,
                    None,
                    panel.origin,
                    [self.ink, self.paper],
                    window,
                );
            }
            let colors = [self.paper, self.ink];
            paint_lines(
                panel.origin + pointer,
                panel.origin,
                (
                    positions,
                    leaders.map(|leader| leader.is_some()),
                    frame.plot,
                ),
                colors,
                window,
            );
            for (width, color) in [(3., self.paper), (1., self.ink)] {
                for rect in leaders
                    .into_iter()
                    .flatten()
                    .flat_map(|points| leader_strokes(points, width))
                {
                    window.paint_quad(fill(
                        Bounds::new(
                            panel.origin + point(px(rect.x), px(rect.y)),
                            size(px(rect.width), px(rect.height)),
                        ),
                        color,
                    ));
                }
            }
            let texts = if vertical {
                [&readout.frequency, &readout.time]
            } else {
                [&readout.time, &readout.frequency]
            };
            for (index, (text, rect)) in texts.into_iter().zip(positions).enumerate() {
                self.badge(
                    text,
                    rect,
                    panel,
                    (
                        Text {
                            labels,
                            rotated,
                            shaped: None,
                        },
                        index == 1,
                    ),
                    window,
                    cx,
                );
            }
        });
    }

    fn badge(
        &self,
        text: &str,
        rect: Rect,
        panel: Bounds<Pixels>,
        (
            Text {
                labels, rotated, ..
            },
            vertical,
        ): (Text<'_>, bool),
        window: &mut Window,
        cx: &mut App,
    ) {
        let origin = panel.origin + point(px(rect.x), px(rect.y));
        window.paint_quad(
            fill(
                Bounds::new(origin, size(px(rect.width), px(rect.height))),
                self.ink,
            )
            .corner_radii(px(BADGE_RADIUS)),
        );
        if vertical {
            if let Some(rotated) = rotated {
                rotated.paint(
                    text,
                    self.paper,
                    origin + point(px(rect.width / 2.), px(rect.height / 2.)),
                    window,
                );
            }
            return;
        }
        let shaped = labels.shape(text, self.paper);
        // Centred like the ruler labels, so an unclamped badge shares their text row.
        let top = labels.line_top(rect.height / 2., &shaped);
        let left = (px(rect.width) - shaped.width) / 2.;
        let _ = shaped.paint(
            origin + point(left, px(top)),
            px(LINE_HEIGHT),
            gpui_kit::TextAlign::Left,
            None,
            window,
            cx,
        );
    }
}

/// Endpoint strings with the chosen tick precision bound pointer text. The
/// measure normalizes digits, so pointer movement never changes badge geometry.
fn measure_badges(
    plot: Rect,
    extents: Extents,
    schemes: [Option<axis::TickScheme>; 2],
    labels: &dyn LabelMeasure,
) -> [f32; 2] {
    let mut widths = [0_f32; 2];
    for pointer in [
        point(px(plot.x), px(plot.y)),
        point(px(plot.right()), px(plot.bottom())),
    ] {
        if let Some(mut readout) = Readout::ruler(plot, extents, schemes, pointer, labels) {
            // Integer frequency endpoints omit trailing zeroes in visible ink.
            // Reserve the selected scheme's full fractional width for interior values.
            if let Some(scheme) = schemes[1] {
                let (low, high) = extents.displayed_hertz();
                let first = pointer.x == px(plot.x) && pointer.y == px(plot.y);
                let value = if first == extents.orientation.vertical() {
                    low
                } else {
                    high
                };
                readout.frequency = labels.localize(
                    &FrequencyFormat::step(extents.frequency_unit, scheme.step).padded(value),
                    AxisKind::Frequency,
                );
            }
            for (width, text) in widths.iter_mut().zip([readout.time, readout.frequency]) {
                *width = width.max(labels.width(&text, LABEL_SIZE).ceil() + 2. * BADGE_PAD);
            }
        }
    }
    widths
}

/// Draw both guide lines as a paper-coloured stroke around an ink core, matching the badges.
fn paint_lines(
    pointer: Point<Pixels>,
    origin: Point<Pixels>,
    (badges, displaced, plot): ([Rect; 2], [bool; 2], Rect),
    [paper, ink]: [Hsla; 2],
    window: &mut Window,
) {
    let scale = window.scale_factor();
    let x = px((f32::from(pointer.x) * scale).floor() / scale);
    let y = px((f32::from(pointer.y) * scale).floor() / scale);
    // Overlap the rounded backgrounds so their corners cannot expose a gap.
    let bottom = origin.y
        + px(if displaced[0] {
            plot.bottom() + 1.
        } else {
            badges[0].y + BADGE_RADIUS
        });
    let right = origin.x
        + px(if displaced[1] {
            plot.right() + 1.
        } else {
            badges[1].x + BADGE_RADIUS
        });
    for (width, color) in [(3., paper), (1., ink)] {
        let offset = px((width - 1.) / 2.);
        for bounds in [
            Bounds::new(
                point(x - offset, y),
                size(px(width), (bottom - y).max(px(0.))),
            ),
            Bounds::new(
                point(x, y - offset),
                size((right - x).max(px(0.)), px(width)),
            ),
        ] {
            window.paint_quad(fill(bounds, color));
        }
    }
}

/// The bottom and right badges, each centred where its ruler centres a label.
///
/// The bottom badge sits on the bottom ruler's text row and the right badge on
/// the guide line, as labels sit on their ticks. The right badge stands as far
/// from the panel's right edge as the bottom badge from its bottom edge.
/// Clamping moves a badge only where the panel has no room for the aligned
/// position.
fn badge_rects(
    frame: &Frame,
    panel: Size<Pixels>,
    pointer: Point<Pixels>,
    widths: [f32; 2],
    labels: &dyn LabelMeasure,
    scale: f32,
) -> [Rect; 2] {
    let height = labels.digit_height(LABEL_SIZE) + 2. * BADGE_PAD;
    let snap = |value: Pixels| (f32::from(value) * scale).floor() / scale;
    let mut bottom = badge_bounds(
        point(px(snap(pointer.x) + 0.5), px(frame.time_row - height / 2.)),
        panel,
        widths[0],
        height,
    );
    let mut right = badge_bounds(
        point(
            px(frame.plot.right() + frame.gutter / 2.),
            px(snap(pointer.y) + 0.5 - widths[1] / 2.),
        ),
        panel,
        height,
        widths[1],
    );
    let bottom_caption = frame.caption_bounds(usize::from(frame.orientation.vertical()), labels);
    let right_caption = frame.caption_bounds(usize::from(!frame.orientation.vertical()), labels);
    let bottom_end = bottom_caption.x - LABEL_PAD - BADGE_RING;
    let bottom_start = frame.plot.x + BADGE_RING;
    bottom.width = bottom.width.min((bottom_end - bottom_start).max(0.));
    bottom.x = bottom
        .x
        .clamp(bottom_start.min(bottom_end), bottom_end - bottom.width);
    let right_start = frame.plot.y + BADGE_RING;
    let right_end = right_caption.y - LABEL_PAD - BADGE_RING;
    right.height = right.height.min((right_end - right_start).max(0.));
    right.y = right
        .y
        .clamp(right_start.min(right_end), right_end - right.height);
    [bottom, right]
}

/// Connect displaced badges along the ruler baseline with bounded square strokes.
/// The first point is the true guide coordinate, never the displaced badge centre.
fn badge_leaders(
    plot: Rect,
    pointer: Point<Pixels>,
    badges: [Rect; 2],
    scale: f32,
) -> [Option<[(f32, f32); 3]>; 2] {
    let snap = |value: Pixels| (f32::from(value) * scale).floor() / scale;
    let (x, y) = (snap(pointer.x), snap(pointer.y));
    let bottom = badges[0];
    let right = badges[1];
    let horizontal = (x < bottom.x || x > bottom.right()).then(|| {
        let centre = bottom.x + bottom.width / 2.;
        [
            (x, plot.bottom() + 1.),
            (centre, plot.bottom() + 1.),
            (centre, bottom.y + BADGE_RADIUS),
        ]
    });
    let vertical = (y < right.y || y > right.bottom()).then(|| {
        let centre = right.y + right.height / 2.;
        [
            (plot.right() + 1., y),
            (plot.right() + 1., centre),
            (right.x + BADGE_RADIUS, centre),
        ]
    });
    [horizontal, vertical]
}

/// Actual painted bounds, including square end caps. No polygon miter can extend them.
fn leader_strokes(points: [(f32, f32); 3], width: f32) -> [Rect; 2] {
    [0, 1].map(|index| {
        let (a, b) = (points[index], points[index + 1]);
        Rect {
            x: a.0.min(b.0) - width / 2.,
            y: a.1.min(b.1) - width / 2.,
            width: (b.0 - a.0).abs() + width,
            height: (b.1 - a.1).abs() + width,
        }
    })
}

fn badge_bounds(anchor: Point<Pixels>, panel: Size<Pixels>, width: f32, height: f32) -> Rect {
    let width = width.min(f32::from(panel.width));
    let height = height.min(f32::from(panel.height));
    Rect {
        x: (f32::from(anchor.x) - width / 2.).clamp(0., f32::from(panel.width) - width),
        y: f32::from(anchor.y).clamp(0., f32::from(panel.height) - height),
        width,
        height,
    }
}

pub(crate) struct Readout {
    pub time: String,
    pub frequency: String,
}

impl Readout {
    fn ruler(
        plot: Rect,
        extents: Extents,
        schemes: [Option<axis::TickScheme>; 2],
        pointer: Point<Pixels>,
        labels: &dyn LabelMeasure,
    ) -> Option<Self> {
        let x = f32::from(pointer.x);
        let y = f32::from(pointer.y);
        if x < plot.x || x > plot.right() || y < plot.y || y > plot.bottom() {
            return None;
        }
        let (time_fraction, frequency_fraction) = extents.orientation.fractions(
            f64::from(x - plot.x) / f64::from(plot.width),
            f64::from(y - plot.y) / f64::from(plot.height),
        );
        let (min, max) = extents.time.bounds(extents.seconds);
        let kind = extents.time.kind();
        let time = if kind == AxisKind::Samples {
            let view = extents.time.view;
            // Add the relative offset in integer space, even beyond 2^53.
            let sample = view
                .start
                .saturating_add((time_fraction.clamp(0., 1.) * view.len as f64).floor() as u64)
                .min(extents.time.total.saturating_sub(1));
            labels.localize(&axis::TickScheme::sample_label(sample.into()), kind)
        } else {
            let raw = schemes[0]?.label(kind, min + time_fraction * (max - min), min, max);
            if extents.orientation.vertical() {
                VerticalLabels(labels).localize(&raw, kind)
            } else {
                labels.localize(&raw, kind)
            }
        };
        let (low, high) = extents.displayed_hertz();
        let frequency = labels.localize(
            &schemes[1]?.label(
                AxisKind::Frequency,
                high - frequency_fraction * (high - low),
                low,
                high,
            ),
            AxisKind::Frequency,
        );
        Some(Readout { time, frequency })
    }

    #[cfg(test)]
    fn at(plot: Rect, pointer: Point<Pixels>, extents: Extents, scale: f32) -> Option<Self> {
        let x = f32::from(pointer.x);
        let y = f32::from(pointer.y);
        if plot.width <= 0.
            || plot.height <= 0.
            || x < plot.x
            || x > plot.right()
            || y < plot.y
            || y > plot.bottom()
        {
            return None;
        }
        let (time_fraction, frequency_fraction) = extents.orientation.fractions(
            (x - plot.x) as f64 / plot.width as f64,
            (y - plot.y) as f64 / plot.height as f64,
        );
        let (time_length, frequency_length) = extents.orientation.axes(plot.width, plot.height);
        Some(Self::from_fractions(
            (time_fraction, frequency_fraction),
            extents,
            (
                (time_length * scale) as f64,
                (frequency_length * scale) as f64,
            ),
        ))
    }

    pub fn from_fractions(
        (time_fraction, frequency_fraction): (f64, f64),
        extents: Extents,
        (time_pixels, frequency_pixels): (f64, f64),
    ) -> Self {
        let time_span = extents.seconds.1 - extents.seconds.0;
        let time = extents.seconds.0 + time_fraction * time_span;
        let frequency_span = extents.hertz.1 - extents.hertz.0;
        let frequency =
            extents.hertz.1 - frequency_fraction * frequency_span + extents.frequency_offset;
        let time_label = extents
            .time
            .readout(time, time_span, time_pixels, time_fraction);
        let format =
            FrequencyFormat::resolution(extents.frequency_unit, frequency_span / frequency_pixels);
        Self {
            time: time_label,
            frequency: crate::numbers::text(&format.with_unit(frequency)),
        }
    }
}

#[cfg(test)]
#[path = "cursor_guides_test.rs"]
mod tests;
