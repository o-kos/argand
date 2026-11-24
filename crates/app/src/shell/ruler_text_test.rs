use super::*;
use gpui_kit::test::TestWindowExt;
#[test]
fn admission_includes_pending_retirement_and_rejects_overflow() {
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

#[test]
fn invalidated_batch_cannot_reenter_a_captured_snapshot() {
    let request = Request {
        lines: vec![],
        scale: 1.,
        dilation: 0,
        color: gpui_kit::rgb(0).into(),
    };
    let batch = Rc::new(Prepared {
        request: request.clone(),
        entries: vec![],
        valid: Cell::new(true),
    });
    let captured = batch.clone();
    assert!(captured.matches(&request));
    batch.valid.set(false);
    assert!(!captured.matches(&request));
}

#[gpui_kit::test]
fn actual_batch_backpressure_retries_and_accounts_until_originating_window_release(
    cx: &mut gpui_kit::TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let platform = Arc::new(gpui_kit::NoopTextSystem::new());
    let layout = Arc::new(platform.layout_line("1", px(11.), &[]));
    let line = raster::Line {
        text: "1".into(),
        layout,
        top: -8.,
    };
    let request = Request {
        lines: vec![line.clone()],
        scale: 1.,
        color: gpui_kit::rgb(0).into(),
        dilation: 0,
    };
    let buffer = image::RgbaImage::from_pixel(512, 512, image::Rgba([0, 0, 0, 255]));
    let entry = Arc::new(Entry {
        line,
        scale: 1.,
        color: request.color,
        dilation: 0,
        image: Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])),
        offset: point(px(0.), px(0.)),
        bytes: MAX_ACTIVE_BYTES,
    });
    let batch = Rc::new(Prepared {
        request: request.clone(),
        entries: vec![entry.clone()],
        valid: Cell::new(true),
    });
    let mut cache = Cache::new(platform);
    cache.current = Some(batch.clone());
    let cx = cx.add_empty_window();
    cx.update(|window, cx| {
        assert!(!cache.update(request.clone(), window, cx));
        assert!(Arc::ptr_eq(
            &entry,
            &cache.current.as_ref().unwrap().entries[0]
        ));
        // Model bytes already held by other outstanding two-frame callbacks.
        cache
            .pending_bytes
            .set(MAX_TOTAL_BYTES - MAX_ACTIVE_BYTES + 1);
        let empty = Request {
            lines: vec![],
            ..request
        };
        assert!(!cache.update(empty.clone(), window, cx));
        assert!(
            batch.valid.get(),
            "rejection cannot publish an incomplete batch"
        );
        assert!(Rc::ptr_eq(cache.current.as_ref().unwrap(), &batch));
        cache.pending_bytes.set(0);
        assert!(
            cache.update(empty.clone(), window, cx),
            "capacity release permits retry"
        );
        assert!(!batch.valid.get());
        assert!(cache.current.as_ref().unwrap().matches(&empty));
        assert_eq!(cache.pending_bytes.get(), MAX_ACTIVE_BYTES);
        window.simulate_next_frame(cx);
        assert_eq!(cache.pending_bytes.get(), MAX_ACTIVE_BYTES);
        window.render_frame(cx);
        window.simulate_next_frame(cx);
        assert_eq!(cache.pending_bytes.get(), 0);
    });
}
