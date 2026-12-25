//! Shell-owned, window-local minimap waveform textures.
//!
//! Keeps pointer motion, panning and zooming at up to three clipped image calls
//! instead of one quad per device pixel column, while preserving Shell's single
//! texture-ownership and two-frame retirement contract.

use super::{Shell, retire_images};
use crate::navigation::orientation::Mode;
use crate::waveform::{self, Ink, PreparedImage, Waveform};
use gpui_kit::{Context, RenderImage, Window};
use std::{
    cell::Cell,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

const MAX_ACTIVE_BYTES: usize = 8 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 4 * MAX_ACTIVE_BYTES;
/// Continuous interactive resize reuses the last uploaded waveform texture on
/// the GPU instead of re-uploading and retiring two textures on every drag
/// step, then snaps back to exact 1:1 device pixels once resizing settles.
const RESIZE_SETTLE: Duration = Duration::from_millis(120);

#[derive(Clone, Copy)]
pub(in crate::shell) struct Spec {
    pub columns: usize,
    pub rows: usize,
    pub orientation: Mode,
    pub ink: Ink,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    snapshot_ptr: usize,
    columns: usize,
    rows: usize,
    orientation: Mode,
    active: [u8; 4],
    muted: [u8; 4],
}

impl Key {
    fn same_content(self, other: Self) -> bool {
        self.snapshot_ptr == other.snapshot_ptr
            && self.orientation == other.orientation
            && self.active == other.active
            && self.muted == other.muted
    }
}

struct Entry {
    key: Key,
    /// Keeps the snapshot alive while `key.snapshot_ptr` is valid for identity.
    _snapshot: Arc<crate::minimap::Snapshot>,
    prepared: Rc<PreparedImage>,
    bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Settle {
    None,
    Ensure,
    Reset,
}

#[derive(Default)]
pub(super) struct Cache {
    current: Option<Entry>,
    pending_bytes: Rc<Cell<usize>>,
    last_resize: Option<Instant>,
    last_requested_size: Option<(usize, usize)>,
}

impl Cache {
    fn prepare(
        &mut self,
        waveform: &Arc<Waveform>,
        spec: Spec,
        window: &mut Window,
        cx: &mut gpui_kit::App,
    ) -> Option<(Rc<PreparedImage>, Settle)> {
        self.prepare_at(waveform, spec, Instant::now(), window, cx)
    }

    fn try_reuse(&mut self, key: Key, now: Instant) -> Option<(Rc<PreparedImage>, Settle)> {
        let current = self.current.as_ref()?;
        if !current.prepared.valid.get() {
            return None;
        }
        let requested_size = (key.columns, key.rows);
        if current.key == key {
            self.last_requested_size = Some(requested_size);
            return Some((current.prepared.clone(), Settle::None));
        }
        if !current.key.same_content(key)
            || !self
                .last_resize
                .is_some_and(|at| now.saturating_duration_since(at) < RESIZE_SETTLE)
            || !within_stretch_limit(current.key.columns, key.columns)
            || !within_stretch_limit(current.key.rows, key.rows)
        {
            return None;
        }
        let size_changed = self.last_requested_size != Some(requested_size);
        let settle = if size_changed {
            self.last_resize = Some(now);
            self.last_requested_size = Some(requested_size);
            Settle::Reset
        } else {
            Settle::Ensure
        };
        Some((current.prepared.clone(), settle))
    }

    fn prepare_at(
        &mut self,
        waveform: &Arc<Waveform>,
        spec: Spec,
        now: Instant,
        window: &mut Window,
        cx: &mut gpui_kit::App,
    ) -> Option<(Rc<PreparedImage>, Settle)> {
        let key = Key {
            snapshot_ptr: Arc::as_ptr(waveform.snapshot()) as usize,
            columns: spec.columns,
            rows: spec.rows,
            orientation: spec.orientation,
            active: waveform::bgra_bytes(spec.ink.active),
            muted: waveform::bgra_bytes(spec.ink.muted),
        };
        if let Some(reused) = self.try_reuse(key, now) {
            return Some(reused);
        }
        let dimension_only_resize = self
            .current
            .as_ref()
            .is_some_and(|current| current.prepared.valid.get() && current.key.same_content(key));
        let requested_size = (key.columns, key.rows);
        let active_bytes = spec
            .columns
            .checked_add(2)
            .and_then(|width| {
                spec.rows
                    .checked_add(2)
                    .and_then(|height| width.checked_mul(height))
            })
            .and_then(|pixels| pixels.checked_mul(8))?;
        let stale_bytes = self.current.as_ref().map_or(0, |entry| entry.bytes);
        if !fits(active_bytes, stale_bytes, self.pending_bytes.get()) {
            return None;
        }
        let (width, height, active_buf, muted_buf) =
            waveform.rasterize_buffers(spec.columns, spec.rows, spec.orientation, spec.ink)?;
        let active = Arc::new(RenderImage::new(vec![image::Frame::new(
            image::RgbaImage::from_raw(width, height, active_buf)?,
        )]));
        let muted = Arc::new(RenderImage::new(vec![image::Frame::new(
            image::RgbaImage::from_raw(width, height, muted_buf)?,
        )]));
        let prepared = Rc::new(PreparedImage {
            active,
            muted,
            orientation: spec.orientation,
            valid: Rc::new(Cell::new(true)),
        });
        let stale = self.current.replace(Entry {
            key,
            _snapshot: waveform.snapshot().clone(),
            prepared: prepared.clone(),
            bytes: active_bytes,
        });
        self.last_resize = dimension_only_resize.then_some(now);
        self.last_requested_size = Some(requested_size);
        if let Some(stale) = stale {
            self.retire(stale, window, cx);
        }
        Some((prepared, Settle::None))
    }

    pub fn clear(&mut self, window: &mut Window, cx: &mut gpui_kit::App) {
        self.last_resize = None;
        self.last_requested_size = None;
        if let Some(stale) = self.current.take() {
            self.retire(stale, window, cx);
        }
    }

    fn retire(&self, stale: Entry, window: &mut Window, cx: &mut gpui_kit::App) {
        stale.prepared.valid.set(false);
        let stale_bytes = stale.bytes;
        let images = vec![stale.prepared.active.clone(), stale.prepared.muted.clone()];
        self.pending_bytes
            .set(self.pending_bytes.get() + stale_bytes);
        let pending = self.pending_bytes.clone();
        retire_images(images, window, cx, move || {
            pending.set(pending.get() - stale_bytes)
        });
    }
}

fn within_stretch_limit(old: usize, new: usize) -> bool {
    old > 0 && new > 0 && old <= new.saturating_mul(2) && new <= old.saturating_mul(2)
}

fn fits(active: usize, stale: usize, pending: usize) -> bool {
    active <= MAX_ACTIVE_BYTES
        && active
            .checked_add(stale)
            .and_then(|n| n.checked_add(pending))
            .is_some_and(|n| n <= MAX_TOTAL_BYTES)
}

impl Shell {
    /// Called synchronously during canvas prepaint, after Shell render releases
    /// its entity borrow. Never clears spectral snapshots or requests analysis.
    pub(super) fn prepare_waveform_image(
        &mut self,
        waveform: &Arc<Waveform>,
        spec: Spec,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Rc<PreparedImage>> {
        let (prepared, settle) = self.waveform_image.prepare(waveform, spec, window, cx)?;
        match settle {
            Settle::Reset => self.schedule_waveform_settle(cx),
            Settle::Ensure if self.waveform_settle_task.is_none() => {
                self.schedule_waveform_settle(cx)
            }
            Settle::Ensure => {}
            Settle::None => self.waveform_settle_task = None,
        }
        Some(prepared)
    }

    fn schedule_waveform_settle(&mut self, cx: &mut Context<Self>) {
        self.waveform_settle_task = Some(cx.spawn(async move |shell, cx| {
            cx.background_executor().timer(RESIZE_SETTLE).await;
            let _ = shell.update(cx, |shell, cx| {
                shell.waveform_settle_task = None;
                cx.notify();
            });
        }));
    }
}

#[cfg(test)]
#[path = "waveform_image_test.rs"]
mod tests;
