use super::*;
#[test]
fn counterclockwise_rotation_preserves_pixels_and_anchor() {
    let bitmap = Bitmap {
        x: -2,
        y: 3,
        width: 3,
        height: 2,
        alpha: vec![1, 2, 3, 4, 5, 6],
    };
    let rotated = rotate(&bitmap);
    assert_eq!(
        (rotated.x, rotated.y, rotated.width, rotated.height),
        (3, -1, 2, 3)
    );
    assert_eq!(rotated.alpha, vec![3, 6, 2, 5, 1, 4]);
}
#[test]
fn overlapping_masks_keep_bearings_and_source_over_coverage() {
    let identity: [u8; 256] = std::array::from_fn(|i| i as u8);
    let result = compose(
        &[
            Mask {
                x: -2,
                y: 3,
                width: 2,
                height: 1,
                bytes: vec![128, 255],
            },
            Mask {
                x: -2,
                y: 3,
                width: 1,
                height: 1,
                bytes: vec![128],
            },
        ],
        &identity,
    )
    .unwrap();
    assert_eq!(
        (result.x, result.y, result.width, result.height),
        (-2, 3, 2, 1)
    );
    assert_eq!(result.alpha, vec![192, 255]);
}
#[test]
fn per_glyph_correction_applies_before_source_over_on_overlapping_masks() {
    let params = GammaParameters::from_settings(1.8, 1.0);
    let lut = alpha_lut_with_gamma(gpui_kit::rgb(0x9ca3af), true, params);
    let single = u16::from(lut[128]);
    let expected = (single + (single * (255 - single) + 127) / 255) as u8;
    assert_eq!(expected, 220);
    let result = compose(
        &[
            Mask {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
                bytes: vec![128],
            },
            Mask {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
                bytes: vec![128],
            },
        ],
        &lut,
    )
    .unwrap();
    assert_eq!(result.alpha, vec![expected]);
}
#[test]
fn invalid_format_and_unbounded_extent_are_rejected() {
    let identity: [u8; 256] = std::array::from_fn(|i| i as u8);
    assert!(
        compose(
            &[Mask {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
                bytes: vec![0; 4]
            }],
            &identity,
        )
        .is_err()
    );
    assert!(
        compose(
            &[Mask {
                x: 0,
                y: 0,
                width: MAX_PIXELS + 1,
                height: 1,
                bytes: vec![]
            }],
            &identity,
        )
        .is_err()
    );
}

fn request() -> Request {
    Request {
        scale: 1.,
        dilation: 0,
        correction: TextCorrection::Corrected,
        color: gpui_kit::rgb(0xabcdef).into(),
        lines: vec![Line {
            text: "−12,5".into(),
            top: -8.,
            style: None,
            layout: Arc::new(LineLayout {
                font_size: px(11.),
                width: px(40.),
                ascent: px(10.),
                descent: px(3.),
                runs: vec![],
                len: 7,
            }),
        }],
    }
}

#[test]
fn request_identity_tracks_shaping_generation_style_and_device_scale() {
    let original = request();
    assert!(original.same(&original.clone()));
    let mut changed = original.clone();
    changed.lines[0].layout = request().lines[0].layout.clone();
    assert!(
        !original.same(&changed),
        "equal metrics from a new font generation are not reusable"
    );
    changed = original.clone();
    changed.dilation = 1;
    assert!(!original.same(&changed));
    changed = original.clone();
    changed.scale = 1.25;
    assert!(!original.same(&changed));
    changed = original.clone();
    changed.color = gpui_kit::rgb(0x102030).into();
    assert!(!original.same(&changed));
    changed = original.clone();
    changed.lines[0].top += 1.;
    assert!(!original.same(&changed));
    changed = original.clone();
    changed.lines[0].text.push('0');
    assert!(!original.same(&changed));
    changed = original.clone();
    changed.correction = TextCorrection::Raw;
    assert!(!original.same(&changed));
}

#[test]
fn contrast_and_gamma_transfer_matches_endpoints_and_boosts_edges() {
    let params = GammaParameters::from_settings(1.8, 1.0);
    let light_ink = gpui_kit::rgb(0x9ca3af);
    let dark_ink = gpui_kit::rgb(0x374151);

    let light_lut = alpha_lut_with_gamma(light_ink, true, params);
    let raw_lut = alpha_lut_with_gamma(light_ink, false, params);
    assert_eq!(light_lut[0], 0);
    assert_eq!(light_lut[255], 255);
    assert_eq!(raw_lut[0], 0);
    assert_eq!(raw_lut[255], 255);
    assert_eq!(raw_lut[128], 128);
    assert!(
        light_lut[128] > raw_lut[128] + 20,
        "light-on-dark mid-coverage should be perceptually lifted: {} vs {}",
        light_lut[128],
        raw_lut[128]
    );

    let dark_lut = alpha_lut_with_gamma(dark_ink, true, params);
    assert_eq!(dark_lut[0], 0);
    assert_eq!(dark_lut[255], 255);
    assert!(
        dark_lut[128] > 128,
        "dark-on-light mid-coverage should receive grayscale contrast: {}",
        dark_lut[128]
    );

    // Non-finite and out-of-range settings clamp safely.
    let clamped_low = GammaParameters::from_settings(0.1, -5.0);
    let unit = GammaParameters::from_settings(1.0, 0.0);
    assert_eq!(clamped_low, unit);
    assert_eq!(
        alpha_lut_with_gamma(light_ink, true, unit),
        alpha_lut_with_gamma(light_ink, false, unit),
        "gamma 1.0 with zero contrast must be identity"
    );
    let fallback = GammaParameters::from_settings(f32::NAN, f32::INFINITY);
    assert_eq!(fallback, params);
    let extreme = GammaParameters::from_settings(2.2, f32::MAX);
    let extreme_lut = alpha_lut_with_gamma(dark_ink, true, extreme);
    assert_eq!(extreme_lut[0], 0);
    assert_eq!(extreme_lut[1], 255);
    assert_eq!(extreme_lut[255], 255);
}

#[test]
fn alpha_lut_respects_color_opacity_and_toggle() {
    let params = GammaParameters::from_settings(1.8, 1.0);
    let semi = Rgba {
        r: 0.7,
        g: 0.7,
        b: 0.7,
        a: 0.5,
    };
    let lut = alpha_lut_with_gamma(semi, true, params);
    assert_eq!(lut[0], 0);
    assert_eq!(lut[255], 128);
    assert_eq!(TextCorrection::Corrected.toggle(), TextCorrection::Raw);
    assert_eq!(TextCorrection::Raw.toggle(), TextCorrection::Corrected);
}
