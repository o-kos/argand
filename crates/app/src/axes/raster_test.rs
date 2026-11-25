use super::*;
#[test]
fn counterclockwise_rotation_preserves_pixels_and_anchor() {
    let bitmap = Bitmap {
        x: -2,
        y: 3,
        width: 3,
        height: 2,
        coverage: vec![1, 2, 3, 4, 5, 6],
    };
    let rotated = rotate(&bitmap);
    assert_eq!(
        (rotated.x, rotated.y, rotated.width, rotated.height),
        (3, -1, 2, 3)
    );
    assert_eq!(rotated.coverage, vec![3, 6, 2, 5, 1, 4]);
}
#[test]
fn overlapping_masks_keep_bearings_and_source_over_coverage() {
    let result = compose(&[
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
    ])
    .unwrap();
    assert_eq!(
        (result.x, result.y, result.width, result.height),
        (-2, 3, 2, 1)
    );
    assert_eq!(result.coverage, vec![192, 255]);
}
#[test]
fn invalid_format_and_unbounded_extent_are_rejected() {
    assert!(
        compose(&[Mask {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            bytes: vec![0; 4]
        }])
        .is_err()
    );
    assert!(
        compose(&[Mask {
            x: 0,
            y: 0,
            width: MAX_PIXELS + 1,
            height: 1,
            bytes: vec![]
        }])
        .is_err()
    );
}

fn request() -> Request {
    Request {
        scale: 1.,
        dilation: 0,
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
}
