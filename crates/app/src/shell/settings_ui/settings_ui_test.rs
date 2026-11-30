use super::*;
use crate::analysis::{FileInfo, Update};
use crate::document::Document;
use argand_core::{Domain, SampleFormat, SampleType, SignalMeta};
use std::path::PathBuf;
use std::time::Duration;

#[test]
fn range_state_applies_advice_then_restores_full_scale() {
    let advised = RangeState::from_request(Some(42.0), DynamicRange::Default)
        .next_range()
        .unwrap();
    assert_eq!(advised, DynamicRange::Fixed(42.0));

    let restored = RangeState::from_request(None, advised)
        .next_range()
        .unwrap();
    assert_eq!(restored, DynamicRange::Default);
    assert_eq!(RangeState::from_request(None, restored).next_range(), None);
}

#[test]
fn automatic_range_has_no_toggle_without_advice() {
    assert_eq!(
        RangeState::from_request(None, DynamicRange::Auto).next_range(),
        None
    );
    assert_eq!(
        RangeState::from_request(Some(38.0), DynamicRange::Auto).next_range(),
        None
    );
}

#[test]
fn pending_picture_suspends_an_otherwise_available_range_action() {
    let displayed = Settings::from_config(&Config::default());
    let requested = Settings {
        dynamic_range: DynamicRange::Fixed(42.0),
        ..displayed
    };
    let warned = Some(DisplayedRange {
        effective_db: 110.0,
        state: RangeState::Warned(42.0),
    });

    assert_eq!(
        next_range_action(Some(displayed), displayed, warned, false),
        Some(DynamicRange::Fixed(42.0))
    );
    assert_eq!(
        next_range_action(Some(displayed), requested, warned, false),
        None
    );
    assert_eq!(next_range_action(None, requested, warned, false), None);
}

#[test]
fn failed_analysis_suspends_the_retained_range_action() {
    let settings = Settings::from_config(&Config::default());
    let mut document = Document::opening(Origin::new(PathBuf::from("test.iqw")));
    document.apply(Update::Opened(
        SignalMeta {
            sample_rate: 24_000.0,
            center_freq: 0.0,
            recording_start: None,
            sample_type: SampleType::new(Domain::Iq, SampleFormat::I16),
            len_samples: 48_000,
            container: "raw",
            divisor: 32_768.0,
            source: PathBuf::from("test.iqw"),
        }
        .into(),
        FileInfo::default(),
    ));
    document.apply(Update::Ready {
        analysis: warned_analysis(),
        elapsed: Duration::ZERO,
    });
    let ready = document_range_presentation(&document, Some(settings), settings);
    assert_eq!(
        ready,
        RangePresentation {
            displayed: Some(DisplayedRange {
                effective_db: 110.0,
                state: RangeState::Warned(42.0),
            }),
            next_action: Some(DynamicRange::Fixed(42.0)),
        }
    );

    document.apply(Update::Failed(anyhow::anyhow!("replacement failed")));
    assert_eq!(
        document_range_presentation(&document, Some(settings), settings),
        RangePresentation {
            displayed: ready.displayed,
            next_action: None,
        }
    );
}

#[test]
fn corrected_range_action_restores_full_scale_only_when_current() {
    let corrected = Settings {
        dynamic_range: DynamicRange::Fixed(42.0),
        ..Settings::from_config(&Config::default())
    };
    let range = Some(DisplayedRange {
        effective_db: 42.0,
        state: RangeState::Corrected,
    });

    assert_eq!(
        next_range_action(Some(corrected), corrected, range, false),
        Some(DynamicRange::Default)
    );
    assert_eq!(next_range_action(None, corrected, range, false), None);
}

struct LevelLane(String);

impl Render for LevelLane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui_kit::test::TestSupportExt;
        div()
            .flex()
            .child(
                cursor_level(self.0.clone(), window, cx)
                    .test_support()
                    .id("level-observed"),
            )
            .child(div().id("neighbor").child("Context").test_support())
    }
}

#[gpui_kit::test]
fn dbfs_lane_keeps_its_real_bounds_when_level_text_changes(cx: &mut gpui_kit::TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    use gpui_kit::test::TestWindowExt;
    cx.update(gpui_kit::component::init);
    let (view, cx) = cx.add_window_view(|_, _| LevelLane("—".into()));
    let mut before = None;
    for value in [
        "—",
        "0.0 dBFS",
        "-9.9 dBFS",
        "-123.4 dBFS",
        "-999.9 dBFS",
        "-1234567890.0 dBFS",
    ] {
        view.update(cx, |view, cx| {
            view.0 = crate::numbers::text(value);
            cx.notify();
        });
        cx.run_until_parked();
        let bounds = cx.update(|window, cx| {
            window.render_frame(cx);
            (
                window.find("level-observed").bounds(),
                window.find("neighbor").bounds(),
            )
        });
        if let Some(before) = before {
            assert_eq!(bounds, before);
        }
        before = Some(bounds);
    }
}
