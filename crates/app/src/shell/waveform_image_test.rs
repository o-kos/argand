use super::*;
use crate::minimap::Snapshot;
use argand_core::WaveformEnvelope;
use gpui_kit::test::TestWindowExt;

fn sample_waveform() -> Arc<Waveform> {
    let envelope = WaveformEnvelope {
        columns: 4,
        channels: 1,
        min: vec![-0.5, -0.25, -1.0, 0.0],
        max: vec![0.5, 0.75, 0.0, 1.0],
        t0: 0.0,
        t1: 1.0,
    };
    Arc::new(Waveform::new(Arc::new(Snapshot {
        envelope,
        full_scale: 1.0,
        complete: true,
        samples: 4,
        statistics: None,
    })))
}

#[test]
fn admission_bounds_active_stale_and_pending_bytes() {
    assert!(fits(
        MAX_ACTIVE_BYTES,
        MAX_ACTIVE_BYTES,
        2 * MAX_ACTIVE_BYTES
    ));
    assert!(!fits(
        MAX_ACTIVE_BYTES,
        MAX_ACTIVE_BYTES,
        2 * MAX_ACTIVE_BYTES + 1
    ));
    assert!(!fits(MAX_ACTIVE_BYTES + 1, 0, 0));
    assert!(!fits(1, usize::MAX, 1));
}

#[gpui_kit::test]
fn waveform_cache_reuses_textures_and_retires_replaced_images_after_two_frames(
    cx: &mut gpui_kit::TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let waveform = sample_waveform();
    let ink = Ink {
        active: gpui_kit::rgb(0x112233),
        muted: gpui_kit::rgb(0x445566),
    };
    let mut cache = Cache::default();
    let cx = cx.add_empty_window();
    cx.update(|window, cx| {
        let t0 = Instant::now();
        let first_spec = Spec {
            columns: 8,
            rows: 9,
            orientation: Mode::Horizontal,
            ink,
        };
        let (first, settle) = cache
            .prepare_at(&waveform, first_spec, t0, window, cx)
            .expect("small minimap fits admission bound");
        assert_eq!(settle, Settle::None);
        assert!(first.valid.get());
        assert_eq!(cache.pending_bytes.get(), 0);

        // Identical geometry/ink reuses the exact textures (pan/zoom/Alt+mouse).
        let (reused, settle) = cache
            .prepare_at(
                &waveform,
                first_spec,
                t0 + Duration::from_millis(16),
                window,
                cx,
            )
            .unwrap();
        assert_eq!(settle, Settle::None);
        assert!(Rc::ptr_eq(&first, &reused));
        assert_eq!(cache.pending_bytes.get(), 0);

        // First resize from rest replaces the batch, invalidates the old view, and retires after two frames.
        let resized_spec = Spec {
            columns: 12,
            ..first_spec
        };
        let (resized, settle) = cache
            .prepare_at(
                &waveform,
                resized_spec,
                t0 + Duration::from_millis(32),
                window,
                cx,
            )
            .unwrap();
        assert_eq!(settle, Settle::None);
        assert!(!first.valid.get());
        assert!(resized.valid.get());
        assert_eq!(cache.pending_bytes.get(), (8 + 2) * (9 + 2) * 8);
        window.simulate_next_frame(cx);
        assert_eq!(cache.pending_bytes.get(), (8 + 2) * (9 + 2) * 8);
        window.render_frame(cx);
        window.simulate_next_frame(cx);
        assert_eq!(cache.pending_bytes.get(), 0);

        // Clearing on release invalidates and retires the active batch too.
        cache.clear(window, cx);
        assert!(!resized.valid.get());
        assert_eq!(cache.pending_bytes.get(), (12 + 2) * (9 + 2) * 8);
        window.simulate_next_frame(cx);
        window.render_frame(cx);
        window.simulate_next_frame(cx);
        assert_eq!(cache.pending_bytes.get(), 0);
    });
}

#[gpui_kit::test]
fn continuous_redraws_at_steady_dimensions_still_settle_after_resize_interval(
    cx: &mut gpui_kit::TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let waveform = sample_waveform();
    let ink = Ink {
        active: gpui_kit::rgb(0x112233),
        muted: gpui_kit::rgb(0x445566),
    };
    let mut cache = Cache::default();
    let cx = cx.add_empty_window();
    cx.update(|window, cx| {
        let t0 = Instant::now();
        let initial = Spec {
            columns: 8,
            rows: 9,
            orientation: Mode::Horizontal,
            ink,
        };
        let _ = cache
            .prepare_at(&waveform, initial, t0, window, cx)
            .unwrap();

        let resized_spec = Spec {
            columns: 12,
            ..initial
        };
        let (resized, settle) = cache
            .prepare_at(
                &waveform,
                resized_spec,
                t0 + Duration::from_millis(32),
                window,
                cx,
            )
            .unwrap();
        assert_eq!(settle, Settle::None);
        window.simulate_next_frame(cx);
        window.render_frame(cx);
        window.simulate_next_frame(cx);
        assert_eq!(cache.pending_bytes.get(), 0);

        // Continuous resize within RESIZE_SETTLE reuses the uploaded texture without churn.
        let dragging_spec = Spec {
            columns: 14,
            ..initial
        };
        let (reused_drag, settle) = cache
            .prepare_at(
                &waveform,
                dragging_spec,
                t0 + Duration::from_millis(48),
                window,
                cx,
            )
            .unwrap();
        assert_eq!(settle, Settle::Reset);
        assert!(Rc::ptr_eq(&resized, &reused_drag));
        assert_eq!(cache.pending_bytes.get(), 0);

        // Continuous redraws at steady dimensions (e.g. pointer/Alt motion) must keep the
        // pending settle deadline instead of deferring settling indefinitely.
        for step in 1..=7 {
            let (steady, settle) = cache
                .prepare_at(
                    &waveform,
                    dragging_spec,
                    t0 + Duration::from_millis(48 + step * 16),
                    window,
                    cx,
                )
                .unwrap();
            assert_eq!(settle, Settle::Ensure);
            assert!(Rc::ptr_eq(&resized, &steady));
            assert_eq!(cache.pending_bytes.get(), 0);
        }

        // Once RESIZE_SETTLE elapses after the last actual size change (at t0+48ms),
        // the next redraw snaps to exact 1:1 pixels even under continuous redraws.
        let (settled, settle) = cache
            .prepare_at(
                &waveform,
                dragging_spec,
                t0 + Duration::from_millis(48 + 128),
                window,
                cx,
            )
            .unwrap();
        assert_eq!(settle, Settle::None);
        assert!(!resized.valid.get());
        assert!(settled.valid.get());
        assert_eq!(cache.pending_bytes.get(), (12 + 2) * (9 + 2) * 8);
    });
}

#[test]
fn rasterize_buffers_matches_horizontal_and_vertical_pixel_spans() {
    // Column 0: [0.0, 1.0] (upper/right half only). Column 1: [-1.0, 0.0] (lower/left half only).
    let envelope = WaveformEnvelope {
        columns: 2,
        channels: 1,
        min: vec![0.0, -1.0],
        max: vec![1.0, 0.0],
        t0: 0.0,
        t1: 1.0,
    };
    let waveform = Waveform::new(Arc::new(Snapshot {
        envelope,
        full_scale: 1.0,
        complete: true,
        samples: 2,
        statistics: None,
    }));
    let ink = Ink {
        active: gpui_kit::rgb(0x112233),
        muted: gpui_kit::rgb(0x445566),
    };
    let active_px = [0x33, 0x22, 0x11, 0xff];
    let muted_px = [0x66, 0x55, 0x44, 0xff];
    let clear_px = [0, 0, 0, 0];

    let pixel = |buf: &[u8], width: usize, x: usize, y: usize| -> [u8; 4] {
        let i = (y * width + x) * 4;
        [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
    };

    // Horizontal: padded width = columns + 2 (4), padded height = rows + 2 (7).
    // Interior col 0 ([0, 1]) -> y in 0..=2. Interior col 1 ([-1, 0]) -> y in 2..=4.
    let (w, h, active, muted) = waveform
        .rasterize_buffers(2, 5, Mode::Horizontal, ink)
        .expect("horizontal buffer");
    assert_eq!((w, h), (4, 7));
    for y in 0..5 {
        let expected_col0 = if y <= 2 { active_px } else { clear_px };
        let expected_col1 = if y >= 2 { muted_px } else { clear_px };
        assert_eq!(pixel(&active, 4, 1, y + 1), expected_col0);
        assert_eq!(pixel(&active, 4, 0, y + 1), expected_col0);
        assert_eq!(pixel(&muted, 4, 2, y + 1), expected_col1);
        assert_eq!(pixel(&muted, 4, 3, y + 1), expected_col1);
    }
    for x in 0..4 {
        assert_eq!(pixel(&active, 4, x, 0), pixel(&active, 4, x, 1));
        assert_eq!(pixel(&active, 4, x, 6), pixel(&active, 4, x, 5));
    }

    // Vertical: padded width = rows + 2 (7), padded height = columns + 2 (4).
    // Interior col 0 -> x in 2..5 (right half). Interior col 1 -> x in 0..3 (left half).
    let (w, h, active, muted) = waveform
        .rasterize_buffers(2, 5, Mode::Vertical, ink)
        .expect("vertical buffer");
    assert_eq!((w, h), (7, 4));
    for x in 0..5 {
        let expected_row0 = if x >= 2 { active_px } else { clear_px };
        let expected_row1 = if x <= 2 { muted_px } else { clear_px };
        assert_eq!(pixel(&active, 7, x + 1, 1), expected_row0);
        assert_eq!(pixel(&active, 7, x + 1, 0), expected_row0);
        assert_eq!(pixel(&muted, 7, x + 1, 2), expected_row1);
        assert_eq!(pixel(&muted, 7, x + 1, 3), expected_row1);
    }
    for y in 0..4 {
        assert_eq!(pixel(&active, 7, 0, y), pixel(&active, 7, 1, y));
        assert_eq!(pixel(&active, 7, 6, y), pixel(&active, 7, 5, y));
    }
}
