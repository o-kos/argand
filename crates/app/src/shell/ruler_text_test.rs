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
        correction: raster::TextCorrection::Corrected,
        color: gpui_kit::rgb(0).into(),
    };
    let batch = Rc::new(Prepared {
        request: request.clone(),
        entries: vec![],
        valid: Rc::new(Cell::new(true)),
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
        style: None,
    };
    let request = Request {
        lines: vec![line.clone()],
        scale: 1.,
        color: gpui_kit::rgb(0).into(),
        dilation: 0,
        correction: raster::TextCorrection::Corrected,
    };
    let buffer = image::RgbaImage::from_pixel(512, 512, image::Rgba([0, 0, 0, 255]));
    let entry = Arc::new(Entry {
        line,
        scale: 1.,
        color: request.color,
        dilation: 0,
        correction: raster::TextCorrection::Corrected,
        image: Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])),
        offset: point(px(0.), px(0.)),
        bytes: MAX_ACTIVE_BYTES,
    });
    let batch = Rc::new(Prepared {
        request: request.clone(),
        entries: vec![entry.clone()],
        valid: Rc::new(Cell::new(true)),
    });
    let mut cache =
        Cache::new(platform).with_gamma(raster::GammaParameters::from_settings(1.8, 1.0));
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

#[test]
fn partial_current_views_preserve_static_ink_but_never_old_cursor_style_or_generation() {
    let platform = gpui_kit::NoopTextSystem::new();
    let ink = gpui_kit::rgb(0).into();
    let paper = gpui_kit::rgb(0xffffff).into();
    let line = raster::Line {
        text: "12.500".into(),
        layout: Arc::new(platform.layout_line("12.500", px(11.), &[])),
        top: -8.,
        style: None,
    };
    let request = Request {
        lines: vec![line.clone()],
        scale: 1.,
        color: ink,
        dilation: 0,
        correction: raster::TextCorrection::Corrected,
    };
    let entry = Arc::new(Entry {
        line: line.clone(),
        scale: 1.,
        color: ink,
        dilation: 0,
        correction: raster::TextCorrection::Corrected,
        image: Arc::new(RenderImage::new(vec![image::Frame::new(
            image::RgbaImage::new(2, 2),
        )])),
        offset: point(px(0.), px(0.)),
        bytes: 16,
    });
    let batch = Prepared {
        request: request.clone(),
        entries: vec![entry.clone()],
        valid: Rc::new(Cell::new(true)),
    };
    let mut changed = request.clone();
    changed.lines.push(raster::Line {
        style: Some((paper, 1)),
        ..line.clone()
    });
    let captured = batch.matching(&changed).unwrap();
    assert!(!captured.matches(&changed));
    assert_eq!(captured.entries.len(), 1);
    assert!(Arc::ptr_eq(&captured.entries[0], &entry));
    changed.lines[0].layout = Arc::new(platform.layout_line("12.500", px(11.), &[]));
    assert!(batch.matching(&changed).unwrap().entries.is_empty());
    batch.valid.set(false);
    assert!(!captured.valid.get());
    assert!(batch.matching(&request).is_none());
}

struct FixedGlyphTextSystem {
    inner: gpui_kit::NoopTextSystem,
    mask: Vec<u8>,
}

impl PlatformTextSystem for FixedGlyphTextSystem {
    fn add_fonts(&self, fonts: Vec<std::borrow::Cow<'static, [u8]>>) -> gpui_kit::Result<()> {
        self.inner.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.inner.all_font_names()
    }
    fn font_id(&self, descriptor: &gpui_kit::Font) -> gpui_kit::Result<gpui_kit::FontId> {
        self.inner.font_id(descriptor)
    }
    fn font_metrics(&self, font_id: gpui_kit::FontId) -> gpui_kit::FontMetrics {
        self.inner.font_metrics(font_id)
    }
    fn typographic_bounds(
        &self,
        font_id: gpui_kit::FontId,
        glyph_id: gpui_kit::GlyphId,
    ) -> gpui_kit::Result<gpui_kit::Bounds<f32>> {
        self.inner.typographic_bounds(font_id, glyph_id)
    }
    fn advance(
        &self,
        font_id: gpui_kit::FontId,
        glyph_id: gpui_kit::GlyphId,
    ) -> gpui_kit::Result<gpui_kit::Size<f32>> {
        self.inner.advance(font_id, glyph_id)
    }
    fn glyph_for_char(&self, font_id: gpui_kit::FontId, ch: char) -> Option<gpui_kit::GlyphId> {
        self.inner.glyph_for_char(font_id, ch)
    }
    fn glyph_raster_bounds(
        &self,
        _params: &gpui_kit::RenderGlyphParams,
    ) -> gpui_kit::Result<gpui_kit::Bounds<gpui_kit::DevicePixels>> {
        Ok(gpui_kit::Bounds::new(
            point(gpui_kit::DevicePixels(0), gpui_kit::DevicePixels(0)),
            size(gpui_kit::DevicePixels(2), gpui_kit::DevicePixels(2)),
        ))
    }
    fn rasterize_glyph(
        &self,
        _params: &gpui_kit::RenderGlyphParams,
        raster_bounds: gpui_kit::Bounds<gpui_kit::DevicePixels>,
    ) -> gpui_kit::Result<(gpui_kit::Size<gpui_kit::DevicePixels>, Vec<u8>)> {
        Ok((raster_bounds.size, self.mask.clone()))
    }
    fn layout_line(
        &self,
        text: &str,
        font_size: gpui_kit::Pixels,
        runs: &[gpui_kit::FontRun],
    ) -> gpui_kit::LineLayout {
        self.inner.layout_line(text, font_size, runs)
    }
    fn recommended_rendering_mode(
        &self,
        font_id: gpui_kit::FontId,
        font_size: gpui_kit::Pixels,
    ) -> gpui_kit::TextRenderingMode {
        self.inner.recommended_rendering_mode(font_id, font_size)
    }
}

#[gpui_kit::test]
fn correction_mode_switch_rebuilds_entries_and_retires_old_batch_after_two_frames(
    cx: &mut gpui_kit::TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    // 2x2 coverage mask: [0, 128; 255, 64] -> rotated -90 deg: [128, 64; 0, 255].
    let platform = Arc::new(FixedGlyphTextSystem {
        inner: gpui_kit::NoopTextSystem::new(),
        mask: vec![0, 128, 255, 64],
    });
    let ink: Hsla = gpui_kit::rgb(0x9ca3af).into();
    let layout = Arc::new(gpui_kit::LineLayout {
        font_size: px(11.),
        width: px(8.),
        ascent: px(9.),
        descent: px(2.),
        runs: vec![gpui_kit::ShapedRun {
            font_id: gpui_kit::FontId(0),
            glyphs: vec![gpui_kit::ShapedGlyph {
                id: gpui_kit::GlyphId(1),
                position: point(px(0.), px(0.)),
                index: 0,
                is_emoji: false,
            }],
        }],
        len: 1,
    });
    let line = raster::Line {
        text: "1".into(),
        layout,
        top: -8.,
        style: None,
    };
    let corrected_request = Request {
        lines: vec![line],
        scale: 1.,
        color: ink,
        dilation: 0,
        correction: raster::TextCorrection::Corrected,
    };
    let raw_request = Request {
        correction: raster::TextCorrection::Raw,
        ..corrected_request.clone()
    };

    let mut cache =
        Cache::new(platform).with_gamma(raster::GammaParameters::from_settings(1.8, 1.0));
    let cx = cx.add_empty_window();
    cx.update(|window, cx| {
        assert!(cache.update(corrected_request.clone(), window, cx));
        let corrected_batch = cache.prepared().unwrap();
        assert!(corrected_batch.matches(&corrected_request));
        assert!(
            corrected_batch
                .matching(&raw_request)
                .unwrap()
                .entries
                .is_empty(),
            "switched correction mode must not reuse entries from the old mode"
        );
        let corrected_bytes = corrected_batch.entries[0].image.as_bytes(0).unwrap();
        let corrected_mid_alpha = corrected_bytes[3]; // pixel (0, 0) after -90 rotation is raw 128
        assert_eq!(cache.pending_bytes.get(), 0);

        assert!(cache.update(raw_request.clone(), window, cx));
        assert!(!corrected_batch.valid.get());
        let raw_batch = cache.prepared().unwrap();
        assert!(raw_batch.matches(&raw_request));
        let raw_bytes = raw_batch.entries[0].image.as_bytes(0).unwrap();
        let raw_alphas: Vec<u8> = raw_bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|px| px[3])
            .collect();
        assert_eq!(raw_alphas, vec![128, 64, 0, 255]);
        if cfg!(target_os = "macos") {
            assert_eq!(corrected_mid_alpha, 128);
        } else {
            assert!(corrected_mid_alpha > 128 + 20);
        }

        assert_eq!(cache.pending_bytes.get(), 16);
        window.simulate_next_frame(cx);
        assert_eq!(cache.pending_bytes.get(), 16);
        window.render_frame(cx);
        window.simulate_next_frame(cx);
        assert_eq!(cache.pending_bytes.get(), 0);
    });
}

#[gpui_kit::test]
fn shortcut_toggles_ruler_text_correction_without_clearing_spectral_analysis(
    cx: &mut gpui_kit::TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = crate::shell::replace_ui::tests::open_window(cx);
    let shortcut = if cfg!(target_os = "macos") {
        "cmd-alt-g"
    } else {
        "ctrl-alt-g"
    };
    shell.update(cx, |shell, _| {
        shell.ruler_text = Some(Cache::new(Arc::new(gpui_kit::NoopTextSystem::new())));
    });
    // Inert before a document is open.
    cx.simulate_keystrokes(shortcut);
    cx.run_until_parked();
    shell.read_with(cx, |shell, _| {
        assert_eq!(
            shell.ruler_text.as_ref().unwrap().correction(),
            raster::TextCorrection::Corrected
        );
    });

    let dir = argand_io::testutil::TempDir::new("ruler-text-toggle");
    let path = dir.join("capture.wav");
    crate::shell::replace_ui::tests::write_wave(&path, 2400);
    shell.update_in(cx, |shell, window, cx| {
        shell.open(crate::document::Origin::new(path), window, cx)
    });
    crate::shell::replace_ui::tests::wait_until(cx, &shell, "document ready", |shell| {
        shell.view.is_some() && shell.texture.is_some()
    });
    let before_texture = shell.read_with(cx, |shell, _| shell.texture.clone().unwrap());

    cx.simulate_keystrokes(shortcut);
    cx.run_until_parked();
    shell.read_with(cx, |shell, cx| {
        assert_eq!(
            shell.ruler_text.as_ref().unwrap().correction(),
            raster::TextCorrection::Raw
        );
        assert!(!shell.upload_pending);
        assert!(Arc::ptr_eq(
            shell.texture.as_ref().unwrap(),
            &before_texture
        ));
        let plot = shell.file.as_ref().unwrap().plot.as_ref().unwrap();
        assert!(plot.view.read(cx).snapshot.is_some());
    });

    cx.simulate_keystrokes(shortcut);
    cx.run_until_parked();
    shell.read_with(cx, |shell, cx| {
        assert_eq!(
            shell.ruler_text.as_ref().unwrap().correction(),
            raster::TextCorrection::Corrected
        );
        assert!(!shell.upload_pending);
        assert!(Arc::ptr_eq(
            shell.texture.as_ref().unwrap(),
            &before_texture
        ));
        let plot = shell.file.as_ref().unwrap().plot.as_ref().unwrap();
        assert!(plot.view.read(cx).snapshot.is_some());
    });
}
