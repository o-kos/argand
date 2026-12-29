//! Full-capture minimap geometry is cached separately from the viewport overlay.

use crate::{axes::Frame, minimap, navigation::View};
use gpui_kit::{
    Bounds, ContentMask, Corners, Pixels, Point, RenderImage, Rgba, Window, fill, point, px, size,
};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

pub struct Waveform {
    snapshot: Arc<minimap::Snapshot>,
    cache: Mutex<Option<Spans>>,
}

struct Spans {
    columns: usize,
    rows: i64,
    values: Vec<Option<(i64, i64)>>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Ink {
    pub active: Rgba,
    pub muted: Rgba,
}

/// Shell-owned minimap textures drawn in up to three clipped image calls instead
/// of one quad per device pixel column.
pub(crate) struct PreparedImage {
    pub(crate) active: Arc<RenderImage>,
    pub(crate) muted: Arc<RenderImage>,
    pub(crate) orientation: crate::navigation::orientation::Mode,
    pub(crate) valid: Rc<Cell<bool>>,
}

impl PreparedImage {
    fn paint(
        &self,
        frame: &Frame,
        origin: Point<Pixels>,
        height: f32,
        viewport: Option<(View, u64)>,
        window: &mut Window,
    ) -> bool {
        if !self.valid.get() || self.orientation != frame.orientation {
            return false;
        }
        let scale = window.scale_factor();
        let Some((columns, rows)) = device_dimensions(frame, height, scale) else {
            return true;
        };
        let snap = |value: Pixels| px((f32::from(value) * scale).round() / scale);
        let (bounds, first, end) = {
            let (left, right) = viewport.map_or((0., 1.), |(view, total)| {
                minimap::viewport(view, total, columns)
            });
            let first = (left * columns as f64).round() as usize;
            let end = (right * columns as f64).round() as usize;
            let bounds = if self.orientation.vertical() {
                Bounds::new(
                    point(snap(origin.x + px(4.)), snap(origin.y + px(frame.plot.y))),
                    size(px(rows as f32 / scale), px(columns as f32 / scale)),
                )
            } else {
                Bounds::new(
                    point(snap(origin.x + px(frame.plot.x)), snap(origin.y + px(4.))),
                    size(px(columns as f32 / scale), px(rows as f32 / scale)),
                )
            };
            (bounds, first.min(columns), end.min(columns))
        };
        let slice = |start: usize, stop: usize, image: &Arc<RenderImage>, window: &mut Window| {
            if stop <= start {
                return true;
            }
            let dimensions = image.size(0);
            let width = u32::from(dimensions.width).saturating_sub(2).max(1) as f32;
            let height = u32::from(dimensions.height).saturating_sub(2).max(1) as f32;
            let pad = point(bounds.size.width / width, bounds.size.height / height);
            let padded = Bounds {
                origin: bounds.origin - pad,
                size: size(
                    bounds.size.width + pad.x * 2.0,
                    bounds.size.height + pad.y * 2.0,
                ),
            };
            let mask = if self.orientation.vertical() {
                Bounds::new(
                    bounds.origin + point(px(0.), px(start as f32 / scale)),
                    size(bounds.size.width, px((stop - start) as f32 / scale)),
                )
            } else {
                Bounds::new(
                    bounds.origin + point(px(start as f32 / scale), px(0.)),
                    size(px((stop - start) as f32 / scale), bounds.size.height),
                )
            };
            let mut ok = true;
            window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
                if let Err(error) =
                    window.paint_image(padded, padded, Corners::default(), image.clone(), 0, false)
                {
                    tracing::warn!(%error, "cannot paint minimap waveform image");
                    ok = false;
                }
            });
            ok
        };
        slice(0, first, &self.muted, window)
            && slice(first, end, &self.active, window)
            && slice(end, columns, &self.muted, window)
    }
}

pub(crate) fn bgra_bytes(color: Rgba) -> [u8; 4] {
    [
        (color.b * 255.).round() as u8,
        (color.g * 255.).round() as u8,
        (color.r * 255.).round() as u8,
        (color.a * 255.).round() as u8,
    ]
}

pub(crate) fn device_dimensions(frame: &Frame, height: f32, scale: f32) -> Option<(usize, usize)> {
    let columns = (frame
        .orientation
        .axes(frame.plot.width, frame.plot.height)
        .0
        * scale)
        .round() as usize;
    let rows = ((height - 9.).max(0.) * scale).round() as usize;
    (columns > 0 && rows > 0).then_some((columns, rows))
}

impl Waveform {
    pub fn new(snapshot: Arc<minimap::Snapshot>) -> Self {
        Self {
            snapshot,
            cache: Mutex::new(None),
        }
    }

    pub(crate) fn snapshot(&self) -> &Arc<minimap::Snapshot> {
        &self.snapshot
    }

    /// Rasterize straight-BGRA active and muted waveform buffers at device scale,
    /// padded by one replicated edge pixel on every side so linear atlas filtering
    /// never samples a neighbouring atlas entry when stretched during resize.
    pub(crate) fn rasterize_buffers(
        &self,
        columns: usize,
        rows: usize,
        orientation: crate::navigation::orientation::Mode,
        ink: Ink,
    ) -> Option<(u32, u32, Vec<u8>, Vec<u8>)> {
        let rows_i64 = i64::try_from(rows).ok()?;
        let (width, height) = if orientation.vertical() {
            (rows, columns)
        } else {
            (columns, rows)
        };
        let padded_width = width.checked_add(2)?;
        let padded_height = height.checked_add(2)?;
        let width_u32 = u32::try_from(padded_width).ok()?;
        let height_u32 = u32::try_from(padded_height).ok()?;
        let stride = padded_width.checked_mul(4)?;
        let len = stride.checked_mul(padded_height)?;
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if cache
            .as_ref()
            .is_none_or(|cache| cache.columns != columns || cache.rows != rows_i64)
        {
            let envelope = minimap::rebin(&self.snapshot.envelope, columns);
            let half = ((rows_i64 - 1) / 2).max(1);
            *cache = Some(Spans {
                columns,
                rows: rows_i64,
                values: envelope
                    .pixel_spans(columns, half, self.snapshot.full_scale)
                    .collect(),
            });
        }
        let spans = cache.as_ref()?;
        let active_px = bgra_bytes(ink.active);
        let muted_px = bgra_bytes(ink.muted);
        let mut active = vec![0u8; len];
        let mut muted = vec![0u8; len];
        let middle = rows_i64 / 2;
        if orientation.vertical() {
            for (column, span) in spans.values.iter().enumerate() {
                let Some((lo, hi)) = span else { continue };
                let top = (middle - hi).max(0) as usize;
                let bottom = (middle - lo + 1).min(rows_i64) as usize;
                let left = rows - bottom;
                let right = rows - top;
                let row_start = (column + 1) * stride;
                for x in left..right {
                    let offset = row_start + (x + 1) * 4;
                    active[offset..offset + 4].copy_from_slice(&active_px);
                    muted[offset..offset + 4].copy_from_slice(&muted_px);
                }
            }
        } else {
            for (column, span) in spans.values.iter().enumerate() {
                let Some((lo, hi)) = span else { continue };
                let top = (middle - hi).max(0) as usize;
                let bottom = (middle - lo + 1).min(rows_i64) as usize;
                for y in top..bottom {
                    let offset = (y + 1) * stride + (column + 1) * 4;
                    active[offset..offset + 4].copy_from_slice(&active_px);
                    muted[offset..offset + 4].copy_from_slice(&muted_px);
                }
            }
        }
        for buf in [&mut active, &mut muted] {
            for y in 0..height {
                let start = (y + 1) * stride;
                buf.copy_within(start + 4..start + 8, start);
                buf.copy_within(
                    start + width * 4..start + (width + 1) * 4,
                    start + (width + 1) * 4,
                );
            }
            buf.copy_within(stride..2 * stride, 0);
            buf.copy_within(
                height * stride..(height + 1) * stride,
                (height + 1) * stride,
            );
        }
        Some((width_u32, height_u32, active, muted))
    }

    pub fn paint(
        &self,
        frame: &Frame,
        origin: Point<Pixels>,
        height: f32,
        viewport: Option<(View, u64)>,
        ink: Ink,
        window: &mut Window,
    ) {
        let scale = window.scale_factor();
        let columns = (frame
            .orientation
            .axes(frame.plot.width, frame.plot.height)
            .0
            * scale)
            .round() as usize;
        let rows = ((height - 9.).max(0.) * scale).round() as i64;
        if rows == 0 {
            return;
        }
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if cache
            .as_ref()
            .is_none_or(|cache| cache.columns != columns || cache.rows != rows)
        {
            let envelope = minimap::rebin(&self.snapshot.envelope, columns);
            let half = ((rows - 1) / 2).max(1);
            *cache = Some(Spans {
                columns,
                rows,
                values: envelope
                    .pixel_spans(columns, half, self.snapshot.full_scale)
                    .collect(),
            });
        }
        let Some(cache) = cache.as_ref() else { return };
        let (left, right) = viewport.map_or((0., 1.), |(view, total)| {
            minimap::viewport(view, total, columns)
        });
        let first = (left * columns as f64).round() as usize;
        let end = (right * columns as f64).round() as usize;
        let middle = rows / 2;
        for (column, span) in cache.values.iter().enumerate() {
            let Some((lo, hi)) = span else { continue };
            let top = (middle - hi).max(0);
            let bottom = (middle - lo + 1).min(rows);
            let bounds = if frame.orientation.vertical() {
                Bounds::new(
                    origin
                        + point(
                            px(4. + (rows - bottom) as f32 / scale),
                            px(frame.plot.y + column as f32 / scale),
                        ),
                    size(px((bottom - top) as f32 / scale), px(1. / scale)),
                )
            } else {
                Bounds::new(
                    origin
                        + point(
                            px(frame.plot.x + column as f32 / scale),
                            px(4. + top as f32 / scale),
                        ),
                    size(px(1. / scale), px((bottom - top) as f32 / scale)),
                )
            };
            window.paint_quad(fill(
                bounds,
                if (first..end).contains(&column) {
                    ink.active
                } else {
                    ink.muted
                },
            ));
        }
    }
}

/// The stretch of `bounds` that time fractions `(from, to)` cover, across its whole other side.
///
/// It is never thinner than one device pixel, so a selection far shorter than
/// a pixel still shows where it is.
/// Where fractions `from` to `to` of `length` lie, at least one device pixel and inside it.
fn along(length: f32, (from, to): (f64, f64), scale: f32) -> (f32, f32) {
    let span = ((to - from) as f32 * length).max(1. / scale).min(length);
    let start = (from as f32 * length).min(length - span).max(0.);
    (start, span)
}

pub fn time_band(
    bounds: Bounds<Pixels>,
    orientation: crate::navigation::orientation::Mode,
    (from, to): (f64, f64),
    scale: f32,
) -> Bounds<Pixels> {
    let length = f32::from(orientation.axes(bounds.size.width, bounds.size.height).0);
    let (start, span) = along(length, (from, to), scale);
    if orientation.vertical() {
        Bounds::new(
            bounds.origin + point(px(0.), px(start)),
            size(bounds.size.width, px(span)),
        )
    } else {
        Bounds::new(
            bounds.origin + point(px(start), px(0.)),
            size(px(span), bounds.size.height),
        )
    }
}

/// A selection as fractions of the visible picture, time from its start and frequency from its top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Selected {
    pub time: (f64, f64),
    pub frequency: (f64, f64),
}

/// The part of `bounds` a selection covers, at least one device pixel along each axis.
pub fn selected_rect(
    bounds: Bounds<Pixels>,
    orientation: crate::navigation::orientation::Mode,
    selected: Selected,
    scale: f32,
) -> Bounds<Pixels> {
    let time = time_band(bounds, orientation, selected.time, scale);
    let (from, to) = selected.frequency;
    if orientation.vertical() {
        // Frequency runs to the right, so its top is the right edge.
        let (start, span) = along(f32::from(bounds.size.width), (1. - to, 1. - from), scale);
        Bounds::new(
            point(bounds.origin.x + px(start), time.origin.y),
            size(px(span), time.size.height),
        )
    } else {
        let (start, span) = along(f32::from(bounds.size.height), (from, to), scale);
        Bounds::new(
            point(time.origin.x, bounds.origin.y + px(start)),
            size(time.size.width, px(span)),
        )
    }
}

/// The parts of `plot` outside a selected `rect`, the bands above and below it and the sides beside it.
pub fn outside(rect: Bounds<Pixels>, plot: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
    let (left, right) = (rect.left().max(plot.left()), rect.right().min(plot.right()));
    let (top, bottom) = (rect.top().max(plot.top()), rect.bottom().min(plot.bottom()));
    let parts = [
        Bounds::from_corners(plot.origin, point(plot.right(), top)),
        Bounds::from_corners(
            point(plot.left(), bottom),
            point(plot.right(), plot.bottom()),
        ),
        Bounds::from_corners(point(plot.left(), top), point(left, bottom)),
        Bounds::from_corners(point(right, top), point(plot.right(), bottom)),
    ];
    parts
        .into_iter()
        .filter(|part| part.size.width > px(0.) && part.size.height > px(0.))
        .collect()
}

#[derive(Clone)]
pub struct Panel {
    pub waveform: Option<Arc<Waveform>>,
    pub viewport: Option<(View, u64)>,
    /// The time selection as fractions of the whole capture.
    pub selection: Option<(f64, f64)>,
    pub selection_fill: gpui_kit::Hsla,
    pub separator: gpui_kit::Hsla,
    /// The ground the envelope is drawn on, dark in both themes like the spectrogram beside it.
    pub paper: gpui_kit::Hsla,
    pub ink: Ink,
}

fn paint_waveform_with_fallback<W>(
    window: &mut W,
    has_prepared: bool,
    mut paint_ground: impl FnMut(&mut W),
    paint_prepared: impl FnOnce(&mut W) -> bool,
    paint_quads: impl FnOnce(&mut W),
) {
    paint_ground(window);
    if has_prepared {
        if paint_prepared(window) {
            return;
        }
        // Restore paper and selection over any earlier slice painted before a later slice failed.
        paint_ground(window);
    }
    paint_quads(window);
}

impl Panel {
    pub(crate) fn paint_with_image(
        &self,
        frame: &Frame,
        origin: Point<Pixels>,
        height: f32,
        prepared: Option<&PreparedImage>,
        window: &mut Window,
    ) {
        let ground = if frame.orientation.vertical() {
            Bounds::new(
                origin + point(px(0.), px(frame.plot.y)),
                size(px(height - 1.), px(frame.plot.height)),
            )
        } else {
            Bounds::new(
                origin + point(px(frame.plot.x), px(0.)),
                size(px(frame.plot.width), px(height - 1.)),
            )
        };
        let paint_ground = |window: &mut Window| {
            window.paint_quad(fill(ground, self.paper));
            if let Some(fractions) = self.selection {
                let band = time_band(ground, frame.orientation, fractions, window.scale_factor());
                window.paint_quad(fill(band, self.selection_fill));
            }
        };
        if let Some(waveform) = &self.waveform {
            paint_waveform_with_fallback(
                window,
                prepared.is_some(),
                paint_ground,
                |window| {
                    prepared.is_some_and(|image| {
                        image.paint(frame, origin, height, self.viewport, window)
                    })
                },
                |window| waveform.paint(frame, origin, height, self.viewport, self.ink, window),
            );
        } else {
            paint_ground(window);
        }
        let bounds = if frame.orientation.vertical() {
            Bounds::new(
                origin + point(px(height - 1.), px(frame.plot.y)),
                size(px(1.), px(frame.plot.height)),
            )
        } else {
            Bounds::new(
                origin + point(px(frame.plot.x), px(height - 1.)),
                size(px(frame.plot.width), px(1.)),
            )
        };
        window.paint_quad(fill(bounds, self.separator));
    }
}

#[cfg(test)]
#[path = "waveform_test.rs"]
mod tests;
