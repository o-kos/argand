//! Shell-owned, window-local rotated ruler images. Plot only receives a matched
//! immutable batch; label publication never clears spectral snapshots or requests analysis.
use super::{Shell, retire_images};
use crate::axes::{
    self,
    raster::{self, Request},
};
use gpui_kit::{Global, Hsla, PlatformTextSystem, RenderImage, Window, point, px, size};
use std::{cell::Cell, rc::Rc, sync::Arc};

pub(super) struct Platform(pub Arc<dyn PlatformTextSystem>);
impl Global for Platform {}
const MAX_ENTRIES: usize = 256;
const MAX_ACTIVE_BYTES: usize = 1_048_576;
const MAX_TOTAL_BYTES: usize = 4 * MAX_ACTIVE_BYTES;

struct Entry {
    line: raster::Line,
    scale: f32,
    color: Hsla,
    dilation: u8,
    correction: raster::TextCorrection,
    image: Arc<RenderImage>,
    offset: gpui_kit::Point<gpui_kit::Pixels>,
    bytes: usize,
}

impl Entry {
    fn matches(
        &self,
        line: &raster::Line,
        scale: f32,
        color: Hsla,
        dilation: u8,
        correction: raster::TextCorrection,
    ) -> bool {
        self.scale == scale
            && self.color == color
            && self.dilation == dilation
            && self.correction == correction
            && self.line.text == line.text
            && self.line.top == line.top
            && Arc::ptr_eq(&self.line.layout, &line.layout)
    }
}

pub(in crate::shell) struct Prepared {
    request: Request,
    entries: Vec<Arc<Entry>>,
    valid: Rc<Cell<bool>>,
}
impl Prepared {
    pub fn matches(&self, request: &Request) -> bool {
        self.valid.get() && self.entries.len() == request.lines.len() && self.request.same(request)
    }
    /// Only exact current lines survive while a new complete batch is pending.
    /// The shared validity guard also invalidates previously captured partial views.
    pub fn matching(&self, request: &Request) -> Option<Rc<Self>> {
        if !self.valid.get() {
            return None;
        }
        let entries = request
            .lines
            .iter()
            .filter_map(|line| {
                let (color, dilation) = request.style(line);
                self.entries
                    .iter()
                    .find(|entry| {
                        entry.matches(line, request.scale, color, dilation, request.correction)
                    })
                    .cloned()
            })
            .collect();
        Some(Rc::new(Self {
            request: request.clone(),
            entries,
            valid: self.valid.clone(),
        }))
    }
}
impl axes::RotatedLabels for Prepared {
    fn paint(
        &self,
        text: &str,
        color: Hsla,
        center: gpui_kit::Point<gpui_kit::Pixels>,
        window: &mut Window,
    ) {
        if !self.valid.get() {
            return;
        }
        let Some(entry) = self
            .entries
            .iter()
            .find(|entry| entry.line.text == text && entry.color == color)
        else {
            return;
        };
        let scale = entry.scale;
        let origin =
            (center + entry.offset).map(|value| px((f32::from(value) * scale).round() / scale));
        let dimensions = entry.image.size(0);
        let bounds = gpui_kit::Bounds::new(
            origin,
            size(
                px(dimensions.width.0 as f32 / scale),
                px(dimensions.height.0 as f32 / scale),
            ),
        );
        if let Err(error) = window.paint_image(
            bounds,
            bounds,
            gpui_kit::Corners::default(),
            entry.image.clone(),
            0,
            false,
        ) {
            tracing::warn!(%error, "cannot paint rotated ruler text");
        }
    }
}

struct Candidate {
    line: raster::Line,
    bitmap: raster::Bitmap,
    offset: gpui_kit::Point<gpui_kit::Pixels>,
}
impl Candidate {
    fn publish(self, request: &Request, dilation: u8) -> Entry {
        let color: gpui_kit::Rgba = request.style(&self.line).0.into();
        let b = (color.b * 255.).round() as u8;
        let g = (color.g * 255.).round() as u8;
        let r = (color.r * 255.).round() as u8;
        // RenderImage consumes straight BGRA; the image shader applies alpha.
        let bytes = self
            .bitmap
            .alpha
            .iter()
            .flat_map(|alpha| [b, g, r, *alpha])
            .collect::<Vec<_>>();
        let count = bytes.len();
        let buffer =
            image::RgbaImage::from_raw(self.bitmap.width as u32, self.bitmap.height as u32, bytes)
                .expect("bounded alpha has exactly one byte per pixel");
        Entry {
            color: request.style(&self.line).0,
            line: self.line,
            scale: request.scale,
            dilation,
            correction: request.correction,
            image: Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])),
            offset: self.offset,
            bytes: count,
        }
    }
}

pub(super) struct Cache {
    platform: Arc<dyn PlatformTextSystem>,
    correction: raster::TextCorrection,
    gamma: raster::GammaParameters,
    current: Option<Rc<Prepared>>,
    pending_bytes: Rc<Cell<usize>>,
    rejected: Option<Request>,
}
impl Cache {
    pub fn from_app(cx: &gpui_kit::App) -> Option<Self> {
        cx.try_global::<Platform>()
            .map(|platform| Self::new(platform.0.clone()))
    }
    pub fn new(platform: Arc<dyn PlatformTextSystem>) -> Self {
        Self {
            platform,
            correction: raster::TextCorrection::Corrected,
            gamma: *raster::GammaParameters::platform_default(),
            current: None,
            pending_bytes: Rc::new(Cell::new(0)),
            rejected: None,
        }
    }
    #[cfg(test)]
    fn with_gamma(mut self, gamma: raster::GammaParameters) -> Self {
        self.gamma = gamma;
        self
    }
    pub fn correction(&self) -> raster::TextCorrection {
        self.correction
    }
    pub fn toggle_correction(&mut self) -> raster::TextCorrection {
        self.correction = self.correction.toggle();
        self.correction
    }
    pub fn prepared(&self) -> Option<Rc<Prepared>> {
        self.current.clone()
    }
    fn reject(&mut self, request: &Request, reason: &str) -> bool {
        if !self.rejected.as_ref().is_some_and(|old| old.same(request)) {
            tracing::warn!(%reason, "cannot prepare complete ruler text batch");
            self.rejected = Some(request.clone());
        }
        false
    }
    fn candidate(&self, line: &raster::Line, request: &Request) -> anyhow::Result<Candidate> {
        let bitmap = raster::raster(
            &line.layout,
            self.platform.as_ref(),
            request.scale,
            request.style(line).0,
            request.correction,
            self.gamma,
        )?;
        let offset = point(
            px(bitmap.y as f32 / request.scale + line.top),
            px(-(bitmap.x as f32 + bitmap.width as f32) / request.scale
                + f32::from(line.layout.width) / 2.),
        );
        Ok(Candidate {
            line: line.clone(),
            bitmap: raster::rotate(&bitmap),
            offset,
        })
    }
    fn update(&mut self, request: Request, window: &mut Window, cx: &mut gpui_kit::App) -> bool {
        if self
            .current
            .as_ref()
            .is_some_and(|batch| batch.matches(&request))
        {
            return false;
        }
        let old = self
            .current
            .as_ref()
            .map(|batch| batch.entries.as_slice())
            .unwrap_or_default();
        // Admission is transactional: CPU coverage is bounded independently and
        // no RenderImage exists until the complete next batch fits, including
        // current images that must survive the intervening frame.
        if request.lines.len() > MAX_ENTRIES {
            return self.reject(&request, "label count exceeds bound");
        }
        let mut reused = Vec::new();
        let mut candidates = Vec::new();
        let mut active = 0usize;
        for line in &request.lines {
            let (color, line_dilation) = request.style(line);
            let entry = old.iter().find(|entry| {
                entry.matches(
                    line,
                    request.scale,
                    color,
                    line_dilation,
                    request.correction,
                )
            });
            if let Some(entry) = entry {
                active += entry.bytes;
                reused.push(entry.clone());
            } else {
                let candidate = match self.candidate(line, &request) {
                    Ok(candidate) => candidate,
                    Err(error) => {
                        return self.reject(&request, &format!("{}: {error:#}", line.text));
                    }
                };
                active += candidate.bitmap.alpha.len() * 4;
                if active > MAX_ACTIVE_BYTES {
                    return self.reject(&request, "active image bytes exceed bound");
                }
                candidates.push(candidate);
            }
        }
        let stale = old
            .iter()
            .filter(|entry| !reused.iter().any(|next| Arc::ptr_eq(entry, next)))
            .collect::<Vec<_>>();
        let stale_bytes = stale.iter().map(|entry| entry.bytes).sum::<usize>();
        if !fits(active, stale_bytes, self.pending_bytes.get()) {
            return self.reject(&request, "images await pending retirement capacity");
        }
        self.rejected = None;
        let mut entries = reused;
        entries.extend(candidates.into_iter().map(|candidate| {
            let dilation = request.style(&candidate.line).1;
            Arc::new(candidate.publish(&request, dilation))
        }));
        let images = stale
            .iter()
            .map(|entry| entry.image.clone())
            .collect::<Vec<_>>();
        if let Some(current) = &self.current {
            current.valid.set(false);
        }
        self.current = Some(Rc::new(Prepared {
            request,
            entries,
            valid: Rc::new(Cell::new(true)),
        }));
        if !images.is_empty() {
            self.pending_bytes
                .set(self.pending_bytes.get() + stale_bytes);
            let pending = self.pending_bytes.clone();
            // None of these images can enter a new matching batch/paint. Do not
            // clear the spectral plot snapshot for label-only replacements.
            retire_images(images, window, cx, move || {
                pending.set(pending.get() - stale_bytes)
            });
        }
        true
    }
}
fn fits(active: usize, stale: usize, pending: usize) -> bool {
    active <= MAX_ACTIVE_BYTES
        && active
            .checked_add(stale)
            .and_then(|n| n.checked_add(pending))
            .is_some_and(|n| n <= MAX_TOTAL_BYTES)
}

impl Shell {
    /// Called synchronously during canvas prepaint, after Shell render released
    /// its entity borrow. The returned batch matches this frame's pointer value.
    /// No notification or analysis intent is produced by label publication.
    pub(super) fn prepare_ruler_text(
        &mut self,
        mut request: Request,
        window: &mut Window,
        cx: &mut gpui_kit::App,
    ) -> Option<Rc<Prepared>> {
        let cache = self.ruler_text.as_mut()?;
        request.correction = cache.correction();
        cache.update(request.clone(), window, cx);
        cache.prepared()?.matching(&request)
    }
}

#[cfg(test)]
#[path = "ruler_text_test.rs"]
mod tests;
