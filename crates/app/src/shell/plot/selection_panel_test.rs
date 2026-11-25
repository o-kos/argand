use super::*;
use crate::analysis::{FileInfo, Update};
use argand_core::{Domain, SampleFormat, SampleType, SignalMeta};
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;
use std::path::PathBuf;

/// A shell under the toolkit's root, which the popover layer needs, with a described capture.
fn open(cx: &mut TestAppContext) -> (Entity<Shell>, &mut gpui_kit::VisualTestContext) {
    open_at_rate(cx, 1_000., false)
}

fn open_at_rate(
    cx: &mut TestAppContext,
    rate: f64,
    absolute: bool,
) -> (Entity<Shell>, &mut gpui_kit::VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        settings_ui::init(cx);
        crate::shell::plot::navigation_ui::init(cx);
        hints::init(cx);
        app_menu_ui::init(cx);
        window_keys(cx);
        crate::theme::install(ThemeMode::Dark, cx);
    });
    let mut shell = None;
    let handle = cx.add_window(|window, cx| {
        let view = cx.new(|cx| Shell::new(Config::default(), None, Session::default(), window, cx));
        shell = Some(view.clone());
        gpui_kit::component::Root::new(view, window, cx)
    });
    let shell = shell.unwrap();
    let cx = gpui_kit::VisualTestContext::from_window(handle.into(), cx).into_mut();
    cx.simulate_resize(gpui_kit::size(px(800.), px(600.)));
    // An inactive test window reports no focus path, so no field would ever blur.
    cx.update(|window, _| window.activate_window());
    shell.update_in(cx, |shell, window, cx| {
        let path = PathBuf::from("/captures/a.iqw");
        shell.open_test_document(Origin::new(path.clone()), window, cx);
        let Some(file) = shell.file.as_mut() else {
            panic!("the capture never opened");
        };
        file.state.document.apply(Update::Opened(
            SignalMeta {
                sample_rate: rate,
                center_freq: 0.0,
                recording_start: absolute.then(|| {
                    argand_core::RecordingTime::parse("2026-11-23T23:59:59.999Z").unwrap()
                }),
                sample_type: SampleType::new(Domain::Iq, SampleFormat::I16),
                len_samples: 10_000,
                container: "raw",
                divisor: 32_768.0,
                source: path,
            }
            .into(),
            FileInfo::default(),
        ));
        shell.start_editing(cx);
        shell.view = Some(crate::navigation::View::full(10_000));
        shell.session.time_ruler = crate::navigation::time_ruler::Mode::Samples;
    });
    cx.run_until_parked();
    (shell, cx)
}

fn selected(cx: &mut gpui_kit::VisualTestContext, shell: &Entity<Shell>) -> Selection {
    shell.read_with(cx, |shell, _| Selection {
        time: shell.selection,
        band: shell.band,
    })
}

/// Ctrl+E, as the plot binds it.
fn toggle(cx: &mut gpui_kit::VisualTestContext, shell: &Entity<Shell>) {
    shell.update_in(cx, |shell, window, cx| {
        shell.toggle_selection_panel(window, cx)
    });
    settle(cx);
}

/// Let the popover open and a frame report focus changes.
fn settle(cx: &mut gpui_kit::VisualTestContext) {
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    cx.update(|window, cx| window.render_frame(cx));
    cx.run_until_parked();
}

fn keys(cx: &mut gpui_kit::VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    settle(cx);
}

fn panel_open(cx: &mut gpui_kit::VisualTestContext, shell: &Entity<Shell>) -> bool {
    shell.read_with(cx, |shell, cx| shell.selection_hint.read(cx).is_open())
}

/// The text each field of the open panel holds.
fn texts(cx: &mut gpui_kit::VisualTestContext, shell: &Entity<Shell>) -> Vec<String> {
    shell.read_with(cx, |shell, cx| {
        let view = shell
            .selection_hint
            .read(cx)
            .view()
            .expect("the panel is open");
        let panel = view
            .downcast::<SelectionPanel>()
            .expect("a selection panel");
        panel
            .read(cx)
            .inputs
            .iter()
            .map(|input| input.read(cx).value().to_string())
            .collect()
    })
}

fn span(a: u64, b: u64) -> Option<SampleSpan> {
    SampleSpan::between(a, b)
}

#[gpui_kit::test]
fn a_typed_value_moves_the_selection_live_and_enter_keeps_it(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    assert!(panel_open(cx, &shell));
    keys(cx, "5 0 tab");
    assert_eq!(
        selected(cx, &shell).time,
        span(50, 200),
        "applied on leaving the field"
    );
    keys(cx, "secondary-a # 4 9 9 enter");
    assert_eq!(
        selected(cx, &shell).time,
        span(50, 500),
        "the end names the last sample"
    );
    assert!(!panel_open(cx, &shell), "Enter keeps it and closes");
}

#[gpui_kit::test]
fn tab_goes_round_the_panel_s_own_fields(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    keys(cx, "tab tab tab tab tab tab");
    assert!(panel_open(cx, &shell));
    keys(cx, "5 0 enter");
    assert_eq!(
        selected(cx, &shell).time,
        span(50, 200),
        "back on the start, six fields on"
    );
    toggle(cx, &shell);
    keys(cx, "shift-tab 3 0 0 h z enter");
    let band = selected(cx, &shell)
        .band
        .expect("the width selects the band");
    assert_eq!(
        (band.low(), band.high()),
        (-500., -200.),
        "the width is the last field"
    );
}

#[gpui_kit::test]
fn a_field_read_late_leaves_the_next_one_being_typed_in(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    // Tab and the next value arrive before the frame that reports the first field left.
    cx.simulate_keystrokes("5 0 tab 3 0 0");
    settle(cx);
    keys(cx, "enter");
    assert_eq!(
        selected(cx, &shell).time,
        span(50, 301),
        "300 is the last sample"
    );
}

#[gpui_kit::test]
fn the_panel_s_own_keys_close_it_keeping_the_selection(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    assert!(panel_open(cx, &shell));
    keys(cx, "secondary-a 1 2 0 secondary-e");
    assert!(!panel_open(cx, &shell), "the keys that opened it close it");
    assert_eq!(
        selected(cx, &shell).time,
        span(120, 200),
        "keeping what was typed"
    );
}

#[gpui_kit::test]
fn the_panel_and_the_analysis_hint_never_stand_together(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    let analysis = |cx: &mut gpui_kit::VisualTestContext| {
        shell.read_with(cx, |shell, cx| shell.analysis_hint.read(cx).is_open())
    };
    toggle(cx, &shell);
    keys(cx, "secondary-,");
    assert!(analysis(cx), "the settings open from the panel");
    assert!(!panel_open(cx, &shell), "and close it");
    toggle(cx, &shell);
    assert!(panel_open(cx, &shell), "the panel opens from the settings");
    assert!(!analysis(cx), "and closes them");
}

#[gpui_kit::test]
fn escape_restores_the_selection_the_panel_opened_on(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    keys(cx, "5 0 tab");
    assert_eq!(selected(cx, &shell).time, span(50, 200));
    keys(cx, "7 escape");
    assert!(!panel_open(cx, &shell));
    assert_eq!(selected(cx, &shell).time, span(100, 200));
}

#[gpui_kit::test]
fn a_bad_value_keeps_the_panel_open_and_changes_nothing(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    keys(cx, "x enter");
    assert!(panel_open(cx, &shell), "Enter waits for a usable value");
    assert_eq!(selected(cx, &shell).time, span(100, 200));
    keys(cx, "backspace 1 5 0 enter");
    assert!(!panel_open(cx, &shell));
    assert_eq!(selected(cx, &shell).time, span(150, 200));
}

#[gpui_kit::test]
fn up_and_down_step_the_focused_field_by_its_last_digit(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    keys(cx, "up");
    assert_eq!(selected(cx, &shell).time, span(101, 200));
    keys(cx, "shift-down");
    assert_eq!(selected(cx, &shell).time, span(91, 200), "ten with Shift");
    keys(cx, "secondary-a 1 2 0 up");
    assert_eq!(
        selected(cx, &shell).time,
        span(121, 200),
        "a changed text is read before the step"
    );
    keys(cx, "up");
    assert_eq!(
        selected(cx, &shell).time,
        span(122, 200),
        "the stepped field shows its step, so the next one goes on from it"
    );
    keys(cx, "enter");
    assert_eq!(
        selected(cx, &shell).time,
        span(122, 200),
        "and Enter keeps it"
    );
}

#[gpui_kit::test]
fn a_bare_width_draft_steps_in_its_opened_unit_across_the_kilohertz_boundary(
    cx: &mut TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    toggle(cx, &shell);
    keys(cx, "shift-tab 0 . 5 up");
    let band = selected(cx, &shell).band.unwrap();
    assert_eq!((band.low(), band.high()), (-500., -499.4));
}

#[gpui_kit::test]
fn a_segment_selects_its_kind_from_the_visible_range_and_opens_the_panel(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, window, cx| {
        shell.choose_selection_kind([false, true], window, cx)
    });
    settle(cx);
    assert!(panel_open(cx, &shell));
    let band = selected(cx, &shell).band.expect("a band");
    assert_eq!(
        (band.low(), band.high()),
        (-500., 500.),
        "the whole visible band"
    );
    assert_eq!(selected(cx, &shell).time, None);
    keys(cx, "secondary-a - 1 0 0 enter");
    let band = selected(cx, &shell).band.expect("a band");
    assert_eq!((band.low(), band.high()), (-100., 500.));
    shell.update_in(cx, |shell, window, cx| {
        shell.choose_selection_kind([false, true], window, cx)
    });
    settle(cx);
    assert!(
        panel_open(cx, &shell),
        "the kind already selected toggles the panel"
    );
}

#[gpui_kit::test]
fn the_panel_follows_a_selection_made_on_the_plot(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    shell.update_in(cx, |shell, _, cx| {
        shell.select(Selection::time(SampleSpan::between(300, 700).unwrap()), cx)
    });
    settle(cx);
    assert_eq!(&texts(cx, &shell)[..3], ["#300", "#699", "400"]);
    assert!(panel_open(cx, &shell));
}

#[gpui_kit::test]
fn from_the_menu_the_panel_keeps_the_keyboard(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, window, cx| {
        window.focus(&shell.focus_target(cx), cx)
    });
    settle(cx);
    // Edit is the second branch, and its first usable row with nothing to edit is the panel.
    keys(cx, "f10 down down right down enter");
    assert!(panel_open(cx, &shell));
    keys(cx, "escape");
    assert!(
        !panel_open(cx, &shell),
        "Escape reaches the panel, not the plot"
    );
    assert_eq!(selected(cx, &shell), Selection::default());
}

#[gpui_kit::test]
fn with_nothing_selected_the_panel_opens_on_time_and_band(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    toggle(cx, &shell);
    let opened = selected(cx, &shell);
    assert_eq!(opened.time, span(0, 10_000), "the visible time");
    let band = opened.band.expect("the visible band");
    assert_eq!((band.low(), band.high()), (-500., 500.));
    keys(cx, "escape");
    assert_eq!(
        selected(cx, &shell),
        Selection::default(),
        "Escape restores nothing selected"
    );
}

#[gpui_kit::test]
fn a_value_typed_for_an_axis_not_selected_selects_it(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, window, cx| {
        shell.choose_selection_kind([false, true], window, cx)
    });
    settle(cx);
    assert_eq!(selected(cx, &shell).time, None);
    shell.update_in(cx, |shell, window, cx| {
        let view = shell.selection_hint.read(cx).view().expect("open");
        let panel = view
            .downcast::<SelectionPanel>()
            .expect("a selection panel");
        panel.update(cx, |panel, cx| panel.focus_field(0, window, cx));
    });
    keys(cx, "secondary-a 2 0 0 enter");
    assert_eq!(
        selected(cx, &shell).time,
        span(200, 10_000),
        "the visible end kept"
    );
    assert!(selected(cx, &shell).band.is_some());
}

#[gpui_kit::test]
fn choosing_a_file_closes_the_panel_keeping_what_it_applied(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    keys(cx, "5 0 tab");
    shell.update_in(cx, |shell, window, cx| shell.choose_file(window, cx));
    settle(cx);
    assert!(!panel_open(cx, &shell));
    assert_eq!(selected(cx, &shell).time, span(50, 200));
}

#[gpui_kit::test]
fn another_document_opened_under_the_panel_closes_it(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, _, _| shell.selection = span(100, 200));
    toggle(cx, &shell);
    keys(cx, "5 0");
    shell.update_in(cx, |shell, window, cx| {
        shell.open(Origin::new(PathBuf::from("/captures/b.iqw")), window, cx);
    });
    settle(cx);
    assert!(!panel_open(cx, &shell));
    assert_eq!(
        selected(cx, &shell),
        Selection::default(),
        "nothing carried over"
    );
}

#[gpui_kit::test]
fn unchanged_millisecond_drafts_keep_high_rate_samples_on_blur_and_enter(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_at_rate(cx, 1_000_000., true);
    for absolute in [false, true] {
        shell.update_in(cx, |shell, _, _| {
            shell.selection = span(1001, 8003);
            shell.session.time_ruler = crate::navigation::time_ruler::Mode::Clock;
            shell.session.time_origin = if absolute {
                crate::navigation::time_ruler::Origin::Absolute
            } else {
                crate::navigation::time_ruler::Origin::Relative
            };
        });
        toggle(cx, &shell);
        assert!(!texts(cx, &shell)[0].starts_with('#'));
        keys(cx, "tab tab enter");
        assert_eq!(selected(cx, &shell).time, span(1001, 8003));
        assert!(!panel_open(cx, &shell));
    }
}

#[gpui_kit::test]
fn complete_utc_endpoints_fit_the_minimum_panel_in_both_orientations(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_at_rate(cx, 1_000_000., true);
    shell.update_in(cx, |shell, _, _| {
        shell.session.time_ruler = crate::navigation::time_ruler::Mode::Clock;
        shell.session.time_origin = crate::navigation::time_ruler::Origin::Absolute;
    });
    cx.simulate_resize(gpui_kit::size(px(640.), px(600.)));
    toggle(cx, &shell);
    cx.update(|window, cx| {
        let view = shell.read(cx).selection_hint.read(cx).view().unwrap();
        let panel = view.downcast::<SelectionPanel>().unwrap();
        let panel = panel.read(cx);
        let endpoint = panel.endpoint_width(window, cx);
        assert!(
            endpoint > FIELD.0,
            "the test must exercise full UTC timestamps"
        );
        for vertical in [false, true] {
            let drawing = Drawing::new(vertical, endpoint);
            // Panel padding/border plus the popover's two viewport margins.
            assert!(drawing.size.0 + 26. + 16. <= 640., "{drawing:?}");
            for slot in 0..6 {
                let (x, y) = drawing.places[slot];
                let width = drawing.widths[slot];
                assert!(x >= 0. && x + width <= drawing.size.0);
                assert!(y >= FIELD.1 / 2. && y + FIELD.1 / 2. <= drawing.size.1);
                if let Some(tail) = drawing.tails[slot] {
                    let start = if tail.across { x } else { y - FIELD.1 / 2. };
                    let end = start + if tail.across { width } else { FIELD.1 };
                    let base = tail.edge + tail.towards * TAIL_BASE;
                    assert!(tail.edge >= start + RING && tail.edge <= end - RING);
                    assert!(base >= start + RING && base <= end - RING);
                }
                for other in slot + 1..6 {
                    let (ox, oy) = drawing.places[other];
                    assert!(
                        x + width <= ox
                            || ox + drawing.widths[other] <= x
                            || y + FIELD.1 <= oy
                            || oy + FIELD.1 <= y,
                        "{drawing:?}"
                    );
                }
            }
        }
    });
}

#[gpui_kit::test]
fn frequency_draft_and_all_presentations_keep_one_unit_during_resize(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open(cx);
    shell.update_in(cx, |shell, window, cx| {
        shell.set_reference(10_300., window, cx);
        shell.plot = Some(PlotSize {
            width: 800,
            height: 600,
        });
        let pixels = 600.;
        shell.frequency = crate::navigation::frequency::View {
            start: (1. - pixels / 1000.) / 2.,
            span: pixels / 1000.,
        };
        shell.frequency_scheme = None;
    });
    settle(cx);
    toggle(cx, &shell);
    let panel = shell.read_with(cx, |shell, cx| {
        shell
            .selection_hint
            .read(cx)
            .view()
            .unwrap()
            .downcast::<SelectionPanel>()
            .unwrap()
    });
    panel.update_in(cx, |panel, window, cx| {
        assert_eq!(panel.scale.unit, "kHz");
        panel.focus_field(3, window, cx);
        panel.inputs[3].update(cx, |input, cx| input.set_value("10.2", window, cx));
    });
    shell.update_in(cx, |shell, _, cx| {
        shell.resize(
            PlotSize {
                width: 800,
                height: 601,
            },
            cx,
        )
    });
    settle(cx);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.frequency_unit().symbol(), "kHz");
        assert_eq!(
            shell.extents().unwrap().frequency_unit,
            shell.frequency_unit()
        );
        assert_eq!(shell.entry_scale().unwrap().unit, "kHz");
    });
    panel.update_in(cx, |panel, window, cx| {
        assert_eq!(panel.scale.unit, "kHz");
        assert_eq!(panel.inputs[3].read(cx).value().as_ref(), "10.2");
        assert!(panel.confirm(window, cx));
    });
    shell.read_with(cx, |shell, _| {
        assert_eq!(
            shell.band.unwrap().low() + shell.frequency_offset(),
            10_200.
        )
    });
    shell.update_in(cx, |shell, _, cx| shell.close_selection_hint(cx));
    settle(cx);
    shell.read_with(cx, |shell, _| {
        assert!(shell.frequency_hold.is_none());
        assert_eq!(shell.frequency_unit().symbol(), "Hz");
    });
}
