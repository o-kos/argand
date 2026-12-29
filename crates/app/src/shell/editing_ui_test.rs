use super::*;
use crate::analysis::{FileInfo, Update};
use argand_core::SampleSpan;
use argand_core::{Domain, SampleFormat, SampleType, SignalMeta};
use gpui_kit::TestAppContext;
use std::path::PathBuf;

fn open_window(cx: &mut TestAppContext) -> (Entity<Shell>, &mut gpui_kit::VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        settings_ui::init(cx);
        crate::shell::plot::navigation_ui::init(cx);
        hints::init(cx);
        app_menu_ui::init(cx);
        window_keys(cx);
        crate::theme::install(ThemeMode::Dark, cx);
    });
    // Integration cases exercise parallel DSP without a machine-sized pool per window.
    let config = Config {
        analysis: crate::analysis::execution::Settings {
            workers: 2,
            ..Default::default()
        },
        ..Default::default()
    };
    let (shell, cx) =
        cx.add_window_view(|window, cx| Shell::new(config, None, Session::default(), window, cx));
    cx.simulate_resize(gpui_kit::size(px(800.), px(600.)));
    cx.run_until_parked();
    (shell, cx)
}

/// Apply the description used by editing UI assertions.
fn describe_document(shell: &mut Shell, path: &str, cx: &mut Context<Shell>) {
    let Some(file) = shell.file.as_mut() else {
        panic!("the capture never opened");
    };
    file.state.document.apply(Update::Opened(
        SignalMeta {
            sample_rate: 24_000.0,
            center_freq: 0.0,
            recording_start: None,
            sample_type: SampleType::new(Domain::Iq, SampleFormat::I16),
            len_samples: 48_000,
            container: "raw",
            divisor: 32_768.0,
            source: PathBuf::from(path),
        }
        .into(),
        FileInfo::default(),
    ));
    shell.start_editing(cx);
    shell.view = Some(crate::navigation::View::full(48_000));
}

/// A real reader, used by close/save fixtures that depend on file lifetime.
#[cfg(target_os = "linux")]
fn described(cx: &mut gpui_kit::VisualTestContext, shell: &Entity<Shell>, path: &str) {
    shell.update_in(cx, |shell, window, cx| {
        shell.open(Origin::new(PathBuf::from(path)), window, cx);
        describe_document(shell, path, cx);
    });
    cx.run_until_parked();
}

/// Editing state over a fake document, without a native reader or FFT pool.
fn described_test_document(
    cx: &mut gpui_kit::VisualTestContext,
    shell: &Entity<Shell>,
    path: &str,
) {
    shell.update_in(cx, |shell, window, cx| {
        shell.open_test_document(Origin::new(PathBuf::from(path)), window, cx);
        describe_document(shell, path, cx);
    });
    cx.run_until_parked();
}

fn length(cx: &mut gpui_kit::VisualTestContext, shell: &Entity<Shell>) -> Option<u64> {
    shell.read_with(cx, |shell, _| shell.sample_count())
}

fn select(cx: &mut gpui_kit::VisualTestContext, shell: &Entity<Shell>, a: u64, b: u64) {
    shell.update_in(cx, |shell, _, _| {
        shell.selection = SampleSpan::between(a, b)
    });
}

fn open_pan_window(
    cx: &mut TestAppContext,
    orientation: crate::navigation::orientation::Mode,
) -> (Entity<Shell>, &mut gpui_kit::VisualTestContext) {
    use crate::navigation::{View, frequency, time_ruler};
    let (shell, cx) = open_window(cx);
    shell.update_in(cx, |shell, window, cx| {
        shell.open_test_document(Origin::new("/captures/layout-pan.iqw".into()), window, cx);
        shell
            .file
            .as_mut()
            .unwrap()
            .state
            .document
            .apply(Update::Opened(
                SignalMeta {
                    sample_rate: 1_000_000.,
                    center_freq: 0.,
                    recording_start: None,
                    sample_type: SampleType::new(Domain::Iq, SampleFormat::I16),
                    len_samples: 1_000_000_000,
                    container: "raw",
                    divisor: 32_768.,
                    source: "/captures/layout-pan.iqw".into(),
                }
                .into(),
                FileInfo::default(),
            ));
        shell.session.orientation = orientation;
        shell.session.time_ruler = time_ruler::Mode::Seconds;
        shell.view = Some(View {
            start: 98_000_000,
            len: 1_900_000,
        });
        shell.frequency = frequency::View {
            start: 0.598,
            span: 0.0019,
        };
        shell.attach_plot(window, cx);
        cx.notify();
    });
    (shell, cx)
}

fn pan_frame(cx: &mut gpui_kit::VisualTestContext) {
    use gpui_kit::test::TestWindowExt;
    cx.run_until_parked();
    cx.update(|window, cx| window.render_frame(cx));
    cx.run_until_parked();
}

#[gpui_kit::test]
fn layout_pan_survives_tick_label_growth_through_shell(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    use crate::navigation::orientation::Mode;
    use gpui_kit::MouseButton::{Left, Middle};
    for (orientation, button) in [
        (Mode::Horizontal, Middle),
        (Mode::Vertical, Middle),
        (Mode::Horizontal, Left),
        (Mode::Vertical, Left),
    ] {
        let (shell, cx) = open_pan_window(cx, orientation);
        for _ in 0..3 {
            pan_frame(cx);
        }
        let plot = shell.read_with(cx, |shell, _| shell.plot_entity().unwrap());
        let old = plot.read_with(cx, |plot, _| plot.geometry.unwrap());
        let from = if orientation.vertical() {
            old.time_ruler.center()
        } else {
            old.frequency_ruler.center()
        };
        let initial = shell.read_with(cx, |shell, _| (shell.view.unwrap(), shell.frequency));
        let none = gpui_kit::Modifiers::default();
        cx.simulate_mouse_move(from, None, none);
        if button == Left {
            cx.update(|window, cx| {
                let focus = plot.read(cx).focus.clone();
                window.focus(&focus, cx);
            });
            cx.simulate_event(gpui_kit::KeyDownEvent {
                keystroke: gpui_kit::Keystroke::parse("space").unwrap(),
                is_held: false,
                prefer_character_input: false,
            });
        }
        cx.simulate_mouse_down(from, button, none);
        let delta = gpui_kit::point(
            px(0.),
            px(if orientation.vertical() {
                -old.time_length() * 0.7
            } else {
                old.frequency_length() * 0.7
            }),
        );
        // Growing rotated labels consume along-axis space rather than widening
        // the gutter. Navigation must remain attached to the held pan.
        cx.simulate_mouse_move(from + delta, button, none);
        for _ in 0..3 {
            pan_frame(cx);
        }
        let geometry = plot.read_with(cx, |plot, _| plot.geometry.unwrap());
        assert_eq!(
            geometry.spectrum.size.width, old.spectrum.size.width,
            "{orientation:?}: rotated digit growth must not widen the gutter"
        );
        assert!(
            plot.read_with(cx, |plot, _| plot.panning()),
            "{orientation:?}: layout cancelled the held pan"
        );
        let crossed = shell.read_with(cx, |shell, _| (shell.view.unwrap(), shell.frequency));
        cx.simulate_mouse_move(
            from + delta + gpui_kit::point(px(0.), px(20.)),
            button,
            none,
        );
        pan_frame(cx);
        let continued = shell.read_with(cx, |shell, _| (shell.view.unwrap(), shell.frequency));
        assert_ne!(
            crossed, continued,
            "{orientation:?}: held pan must continue"
        );
        if orientation.vertical() {
            assert_eq!(initial.1, continued.1);
        } else {
            assert_eq!(initial.0, continued.0);
        }
        // Settings/capture rebounding still interrupts an otherwise valid pan.
        shell.update_in(cx, |shell, _, cx| shell.bound_view(cx));
        assert!(!plot.read_with(cx, |plot, _| plot.panning()));
        cx.simulate_mouse_up(from + delta, button, none);
        cx.simulate_event(gpui_kit::KeyUpEvent {
            keystroke: gpui_kit::Keystroke::parse("space").unwrap(),
        });
    }
}

#[gpui_kit::test]
fn layout_pan_rescales_both_axes_without_replaying_previous_motion(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    use crate::navigation::orientation::Mode;
    for orientation in [Mode::Horizontal, Mode::Vertical] {
        let (shell, cx) = open_pan_window(cx, orientation);
        for _ in 0..3 {
            pan_frame(cx);
        }
        let plot = shell.read_with(cx, |shell, _| shell.plot_entity().unwrap());
        let from = plot.read_with(cx, |plot, _| plot.geometry.unwrap().spectrum.center());
        let position = from + gpui_kit::point(px(20.), px(20.));
        let button = gpui_kit::MouseButton::Middle;
        let none = gpui_kit::Modifiers::default();
        cx.simulate_mouse_down(from, button, none);
        cx.simulate_mouse_move(position, button, none);
        let before = shell.read_with(cx, |shell, _| (shell.view.unwrap(), shell.frequency));
        // Layout must use the last requested views, even before the frame that
        // copies them into PlotSnapshot. Both physical scales change here.
        cx.simulate_resize(gpui_kit::size(px(950.), px(720.)));
        for _ in 0..3 {
            pan_frame(cx);
        }
        cx.simulate_mouse_move(position, button, none);
        assert_eq!(
            before,
            shell.read_with(cx, |shell, _| (shell.view.unwrap(), shell.frequency))
        );
        let geometry = plot.read_with(cx, |plot, _| plot.geometry.unwrap());
        let to = position + gpui_kit::point(px(20.), px(20.));
        cx.simulate_mouse_move(to, button, none);
        let after = shell.read_with(cx, |shell, _| (shell.view.unwrap(), shell.frequency));
        let expected_time = before
            .0
            .pan(f64::from(-20. / geometry.time_length()), 1_000_000_000);
        let expected_frequency = before
            .1
            .pan(geometry.fractions(to).1 - geometry.fractions(position).1);
        assert_eq!(after.0, expected_time);
        assert!((after.1.start - expected_frequency.start).abs() < 1e-12);
        cx.simulate_mouse_up(to, button, none);
    }
}

#[gpui_kit::test]
fn layout_pan_is_cancelled_when_the_view_actually_rebounds(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_pan_window(cx, crate::navigation::orientation::Mode::Horizontal);
    for _ in 0..3 {
        pan_frame(cx);
    }
    let plot = shell.read_with(cx, |shell, _| shell.plot_entity().unwrap());
    let from = plot.read_with(cx, |plot, _| plot.geometry.unwrap().time_ruler.center());
    cx.simulate_mouse_down(from, gpui_kit::MouseButton::Middle, Default::default());
    assert!(plot.read_with(cx, |plot, _| plot.panning()));
    shell.update_in(cx, |shell, _, cx| {
        // A changed capture/FFT constraint can make the requested span invalid.
        shell.view.as_mut().unwrap().len = 1;
        let mut size = shell.plot.unwrap();
        size.width += 1;
        shell.resize(size, cx);
        assert!(shell.view.unwrap().len > 1);
    });
    assert!(!plot.read_with(cx, |plot, _| plot.panning()));
}

#[gpui_kit::test]
fn delete_undo_and_redo_follow_the_length_selection_and_title(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_window(cx);
    described_test_document(cx, &shell, "/captures/a.iqw");
    select(cx, &shell, 1000, 3000);
    let can = shell.read_with(cx, |shell, _| shell.edit_commands_available());
    assert!(can.cut && !can.undo && !can.paste);
    shell.update_in(cx, |shell, window, cx| shell.delete_selection(window, cx));
    assert_eq!(length(cx, &shell), Some(46_000));
    assert!(shell.read_with(cx, |shell, _| shell.selection.is_none()));
    assert!(shell.read_with(cx, |shell, _| shell.file_name().starts_with('•')));
    shell.update_in(cx, |shell, window, cx| shell.undo(window, cx));
    assert_eq!(length(cx, &shell), Some(48_000));
    assert!(!shell.read_with(cx, |shell, _| shell.file_name().starts_with('•')));
    shell.update_in(cx, |shell, window, cx| shell.redo(window, cx));
    assert_eq!(length(cx, &shell), Some(46_000));
}

#[gpui_kit::test]
fn copy_and_replace_selection_paste_and_select_the_pasted_samples(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_window(cx);
    described_test_document(cx, &shell, "/captures/a.iqw");
    select(cx, &shell, 0, 100);
    shell.update_in(cx, |shell, _, cx| shell.copy_selection(cx));
    select(cx, &shell, 1000, 3000);
    assert!(shell.read_with(cx, |shell, _| shell.edit_commands_available().replace));
    shell.update_in(cx, |shell, window, cx| {
        shell.paste(
            Placement::Replace(SampleSpan::between(1000, 3000).unwrap()),
            window,
            cx,
        );
    });
    assert_eq!(length(cx, &shell), Some(46_100));
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.selection),
        SampleSpan::between(1000, 1100)
    );
}

#[gpui_kit::test]
fn opening_another_file_asks_about_unsaved_edits_first(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_window(cx);
    described_test_document(cx, &shell, "/captures/a.iqw");
    select(cx, &shell, 0, 100);
    shell.update_in(cx, |shell, window, cx| shell.delete_selection(window, cx));
    let opened = |cx: &mut gpui_kit::VisualTestContext| {
        shell.read_with(cx, |shell, _| {
            shell
                .file
                .as_ref()
                .map(|file| file.state.document.origin().path.clone())
        })
    };
    shell.update_in(cx, |shell, window, cx| {
        shell.open(Origin::new(PathBuf::from("/captures/b.iqw")), window, cx);
    });
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert_eq!(opened(cx), Some(PathBuf::from("/captures/a.iqw")));
    shell.update_in(cx, |shell, window, cx| {
        shell.open(Origin::new(PathBuf::from("/captures/b.iqw")), window, cx);
    });
    // A Finder event can arrive while the unsaved-edits prompt is still open.
    shell.update_in(cx, |shell, window, cx| {
        shell.open(Origin::new(PathBuf::from("/captures/c.iqw")), window, cx);
    });
    cx.simulate_prompt_answer("Discard");
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(opened(cx), Some(PathBuf::from("/captures/b.iqw")));
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[gpui_kit::test]
fn without_a_system_dialog_the_toolkit_dialog_asks(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    open_window(cx);
    let mut shell = None;
    let handle = cx.add_window(|window, cx| {
        let view = cx.new(|cx| Shell::new(Config::default(), None, Session::default(), window, cx));
        shell = Some(view.clone());
        gpui_kit::component::Root::new(view, window, cx)
    });
    let shell = shell.unwrap();
    let cx = &mut gpui_kit::VisualTestContext::from_window(handle.into(), cx);
    described_test_document(cx, &shell, "/captures/a.iqw");
    select(cx, &shell, 0, 100);
    shell.update_in(cx, |shell, window, cx| shell.delete_selection(window, cx));
    shell.update_in(cx, |shell, window, cx| {
        shell.open(Origin::new(PathBuf::from("/captures/b.iqw")), window, cx);
    });
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    let opened = shell.read_with(cx, |shell, _| {
        shell
            .file
            .as_ref()
            .map(|file| file.state.document.origin().path.clone())
    });
    assert_eq!(
        opened,
        Some(PathBuf::from("/captures/a.iqw")),
        "Escape cancels"
    );
}

#[gpui_kit::test]
fn a_band_is_clamped_to_the_capture_and_leaves_nothing_to_edit(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_window(cx);
    described_test_document(cx, &shell, "/captures/a.iqw");
    shell.update_in(cx, |shell, _, cx| {
        shell.select(
            argand_core::Selection {
                time: SampleSpan::between(0, 100),
                band: argand_core::FrequencyBand::between(-1e9, 1_000.),
            },
            cx,
        );
    });
    shell.read_with(cx, |shell, _| {
        assert_eq!(
            shell.band,
            argand_core::FrequencyBand::between(-12_000., 1_000.)
        );
        assert_eq!(
            shell.time_selection(),
            None,
            "a rectangle is not a time selection"
        );
        assert!(!shell.edit_commands_available().cut);
    });
    shell.update_in(cx, |shell, _, cx| {
        shell.select(
            argand_core::Selection {
                time: SampleSpan::between(0, 100),
                band: argand_core::FrequencyBand::between(20_000., 30_000.),
            },
            cx,
        );
    });
    shell.read_with(cx, |shell, _| {
        assert_eq!(
            (shell.selection, shell.band),
            (None, None),
            "a band beyond the capture selects nothing"
        );
    });
}

#[gpui_kit::test]
fn the_close_button_asks_about_unsaved_edits(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_window(cx);
    described_test_document(cx, &shell, "/captures/a.iqw");
    select(cx, &shell, 0, 100);
    shell.update_in(cx, |shell, window, cx| shell.delete_selection(window, cx));
    cx.update(|window, cx| window.dispatch_action(Box::new(chrome::CloseWindow), cx));
    cx.run_until_parked();
    assert!(cx.has_pending_prompt(), "the window asks before closing");
    cx.simulate_prompt_answer("Cancel");
}

#[gpui_kit::test]
fn a_save_finished_after_more_edits_keeps_the_document_and_its_unsaved_state(
    cx: &mut TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_window(cx);
    described_test_document(cx, &shell, "/captures/a.iqw");
    select(cx, &shell, 0, 100);
    shell.update_in(cx, |shell, window, cx| shell.delete_selection(window, cx));
    let (document, version) = shell.read_with(cx, |shell, _| {
        let file = shell.file.as_ref().map_or(0, |file| file.id);
        (file, shell.editing().map_or(0, Editing::version))
    });
    select(cx, &shell, 0, 100);
    shell.update_in(cx, |shell, window, cx| shell.delete_selection(window, cx));
    shell.update_in(cx, |shell, window, cx| {
        shell.saved(
            PathBuf::from("/captures/saved.iqw"),
            saving_ui::SaveOf::whole_for_test(document, version),
            window,
            cx,
        );
    });
    cx.run_until_parked();
    let (path, dirty) = shell.read_with(cx, |shell, _| {
        (
            shell
                .file
                .as_ref()
                .map(|file| file.state.document.origin().path.clone()),
            shell.editing().is_some_and(Editing::is_dirty),
        )
    });
    assert_eq!(
        path,
        Some(PathBuf::from("/captures/a.iqw")),
        "the window stays on its capture"
    );
    assert!(dirty, "the later edit is still unsaved");
}

#[gpui_kit::test]
fn undo_reaches_a_capture_edited_down_to_nothing(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_window(cx);
    described_test_document(cx, &shell, "/captures/a.iqw");
    select(cx, &shell, 0, 48_000);
    shell.update_in(cx, |shell, window, cx| {
        shell.delete_selection(window, cx);
        window.focus(&shell.focus, cx);
    });
    assert_eq!(length(cx, &shell), Some(0));
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-z"
    } else {
        "ctrl-z"
    });
    cx.run_until_parked();
    assert_eq!(length(cx, &shell), Some(48_000));
}

fn quit_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "cmd-q"
    } else {
        "ctrl-q"
    }
}

#[cfg(target_os = "linux")]
fn dirty_close_fixture(
    cx: &mut gpui_kit::VisualTestContext,
    shell: &Entity<Shell>,
) -> (argand_io::testutil::TempDir, PathBuf) {
    let dir = argand_io::testutil::TempDir::new("close-guard");
    let path = dir.join("capture.wav");
    argand_io::testutil::write_wav(
        &path,
        SampleType::new(Domain::Iq, SampleFormat::I16),
        24_000,
        &vec![0.0; 96_000],
        1.0,
    );
    let recent = dir.join("recent.wav");
    std::fs::copy(&path, &recent).unwrap();
    described(cx, shell, path.to_str().unwrap());
    shell.update_in(cx, |shell, _, cx| {
        shell
            .file
            .as_mut()
            .unwrap()
            .state
            .document
            .apply(Update::Opened(
                SignalMeta {
                    sample_rate: 24_000.0,
                    center_freq: 0.0,
                    recording_start: None,
                    sample_type: SampleType::new(Domain::Iq, SampleFormat::I16),
                    len_samples: 48_000,
                    container: "wav",
                    divisor: 32_768.0,
                    source: path.clone(),
                }
                .into(),
                FileInfo {
                    stamp: argand_io::write::SourceStamp::of(&path).ok(),
                    ..FileInfo::default()
                },
            ));
        shell.start_editing(cx);
    });
    select(cx, shell, 0, 100);
    shell.update_in(cx, |shell, window, cx| shell.delete_selection(window, cx));
    (dir, recent)
}

#[cfg(target_os = "linux")]
fn assert_close_overlay(
    cx: &mut gpui_kit::VisualTestContext,
    shell: &Entity<Shell>,
    overlay: &str,
) {
    use gpui_kit::Focusable;
    shell.update_in(cx, |shell, window, cx| match overlay {
        "Analysis" => assert!(shell.analysis_hint.read(cx).is_open()),
        "About" => assert!(shell.about.hint.read(cx).is_open()),
        "Recent menu" => assert!(
            shell
                .application_recent_focus
                .as_ref()
                .unwrap()
                .is_focused(window)
        ),
        "File menu" => assert!(
            shell
                .application_file_menu
                .as_ref()
                .unwrap()
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        ),
        _ => assert!(shell.application_menu.is_some()),
    });
}

/// Caption dispatch must survive both overlay focus and an outside-dismiss frame.
#[cfg(target_os = "linux")]
#[gpui_kit::test]
fn first_caption_close_and_quit_preserve_dirty_documents_under_supported_overlays(
    cx: &mut TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    use gpui_kit::test::TestWindowExt;
    let (shell, cx) = open_window(cx);
    let (_dir, recent) = dirty_close_fixture(cx, &shell);
    cx.update(|window, cx| {
        window.activate_window();
        Shell::bind_choose_file(shell.downgrade(), window.window_handle(), cx);
    });
    let identity = shell.read_with(cx, |shell, _| {
        (
            shell.file.as_ref().unwrap().id,
            shell.editing().unwrap().version(),
            shell.sample_count(),
        )
    });
    // File information's editor requires the production reader fixture; its
    // first-click Close and dirty Cancel are verified in release acceptance.
    for overlay in [
        "Analysis",
        "About",
        "application",
        "File menu",
        "Edit menu",
        "View menu",
        "Recent menu",
    ] {
        for quit_key in [false, true] {
            shell.update_in(cx, |shell, window, cx| {
                shell.close_hints(cx);
                shell.dismiss_application_menu(window, cx);
                match overlay {
                    "Analysis" => shell.edit_analysis(&EditAnalysis, window, cx),
                    "About" => shell.show_about(&about_ui::ShowAbout, window, cx),
                    _ => {
                        shell.session.recent = vec![crate::session::Recent {
                            path: recent.clone(),
                            hints: Default::default(),
                        }];
                        shell.recent_files.refresh(&shell.session.recent);
                        shell.recent_files.apply(recent.clone(), true);
                        shell.open_application_menu(window, cx);
                    }
                }
            });
            cx.run_until_parked();
            cx.update(|window, cx| window.render_frame(cx));
            let keys = match overlay {
                "File menu" => "down right",
                "Edit menu" => "down down right",
                "View menu" => "down down down right",
                "Recent menu" => "down right down right",
                _ => "",
            };
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            cx.update(|window, cx| window.render_frame(cx));
            assert_close_overlay(cx, &shell, overlay);
            if quit_key {
                cx.simulate_keystrokes(quit_shortcut());
            } else {
                let at = cx.update(|window, _| {
                    let half = gpui_kit::component::TITLE_BAR_HEIGHT / 2.;
                    gpui_kit::point(window.viewport_size().width - half, half)
                });
                cx.simulate_click(at, gpui_kit::Modifiers::default());
            }
            cx.run_until_parked();
            assert!(
                cx.has_pending_prompt(),
                "first close reaches dirty guard: {overlay}, key={quit_key}"
            );
            shell.read_with(cx, |shell, cx| {
                assert!(
                    shell.application_menu.is_none(),
                    "menu must not cover close confirmation"
                );
                for panel in hints::Panel::ALL {
                    assert!(
                        !shell.information_hint(panel).read(cx).is_open(),
                        "panel must not cover close confirmation"
                    );
                }
            });
            cx.simulate_prompt_answer("Cancel");
            cx.run_until_parked();
            assert!(
                !cx.has_pending_prompt(),
                "one close request, not duplicate delivery: {overlay}"
            );
            assert_eq!(
                identity,
                shell.read_with(cx, |shell, _| (
                    shell.file.as_ref().unwrap().id,
                    shell.editing().unwrap().version(),
                    shell.sample_count()
                )),
                "Cancel preserves document: {overlay}"
            );
            assert!(shell.read_with(cx, |shell, _| shell.editing().unwrap().is_dirty()));
        }
    }
}

#[cfg(target_os = "linux")]
#[gpui_kit::test]
fn clean_caption_shortcut_and_menu_quit_remove_the_window(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    use gpui_kit::test::TestWindowExt;
    for route in ["caption", "shortcut", "menu"] {
        let (shell, cx) = open_window(cx);
        cx.update(|window, cx| {
            window.activate_window();
            Shell::bind_choose_file(shell.downgrade(), window.window_handle(), cx);
        });
        shell.update_in(cx, |shell, window, cx| {
            if route == "menu" {
                shell.open_application_menu(window, cx);
            } else {
                shell.show_about(&about_ui::ShowAbout, window, cx);
            }
        });
        cx.run_until_parked();
        cx.update(|window, cx| window.render_frame(cx));
        match route {
            "caption" => {
                let at = cx.update(|window, _| {
                    let half = gpui_kit::component::TITLE_BAR_HEIGHT / 2.;
                    gpui_kit::point(window.viewport_size().width - half, half)
                });
                cx.simulate_click(at, gpui_kit::Modifiers::default());
            }
            "shortcut" => cx.simulate_keystrokes(quit_shortcut()),
            _ => cx.simulate_keystrokes("down down down down down enter"),
        }
        cx.run_until_parked();
        assert!(
            cx.cx.windows().is_empty(),
            "clean {route} closes its window"
        );
    }
}

#[gpui_kit::test]
fn overlay_quit_fallback_only_closes_its_active_owning_window(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    use gpui_kit::test::TestWindowExt;
    let (first, first_cx) = open_window(cx);
    let owner = first_cx.update(|window, cx| {
        Shell::bind_choose_file(first.downgrade(), window.window_handle(), cx);
        window.window_handle()
    });
    let mut another_context = first_cx.cx.clone();
    let (second, cx) = open_window(&mut another_context);
    cx.update(|window, cx| {
        window.activate_window();
        Shell::bind_choose_file(second.downgrade(), window.window_handle(), cx);
    });
    second.update_in(cx, |shell, window, cx| {
        shell.show_about(&about_ui::ShowAbout, window, cx)
    });
    cx.run_until_parked();
    cx.update(|window, cx| window.render_frame(cx));
    cx.simulate_keystrokes(quit_shortcut());
    cx.run_until_parked();
    assert_eq!(
        cx.cx.windows(),
        vec![owner],
        "another window's fallback propagates without closing it"
    );
}

fn undo_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "cmd-z"
    } else {
        "ctrl-z"
    }
}

fn redo_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "cmd-shift-z"
    } else {
        "ctrl-shift-z"
    }
}

fn step_frame(cx: &mut gpui_kit::VisualTestContext) {
    use gpui_kit::test::TestWindowExt;
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.simulate_next_frame(cx);
    });
    cx.run_until_parked();
}

fn wait_for_panel_focus(
    cx: &mut gpui_kit::VisualTestContext,
    shell: &Entity<Shell>,
    hint: &Entity<hints::PinnedHint>,
    what: &str,
    target_focused: impl Fn(&Shell, &Window, &gpui_kit::App) -> bool,
) {
    const MAX_FRAMES: usize = 10;
    for _ in 0..MAX_FRAMES {
        step_frame(cx);
        let ready = cx.update(|window, cx| {
            let hint = hint.read(cx);
            let focus = hint.focus_handle();
            hint.is_open()
                && focus.contains_focused(window, cx)
                && !focus.is_focused(window)
                && target_focused(shell.read(cx), window, cx)
        });
        if ready {
            return;
        }
    }
    let state = cx.update(|window, cx| {
        let hint = hint.read(cx);
        let focus = hint.focus_handle();
        format!(
            "open={}, contains_focused={}, hint_focused={}, target_focused={}, focused={:?}",
            hint.is_open(),
            focus.contains_focused(window, cx),
            focus.is_focused(window),
            target_focused(shell.read(cx), window, cx),
            window.focused(cx),
        )
    });
    panic!("{what} did not receive focus within {MAX_FRAMES} frames ({state})");
}

fn edited_capture_for_panel_undo(
    cx: &mut TestAppContext,
) -> (
    Entity<Shell>,
    argand_io::testutil::TempDir,
    &mut gpui_kit::VisualTestContext,
    u64,
    u64,
) {
    let (shell, cx) = open_window(cx);
    cx.update(|window, _| window.activate_window());
    // Settle deferred window activation before opening a stamped document so
    // `activation_changed` does not spawn an `argand-disk-check` OS thread.
    cx.run_until_parked();
    let dir = argand_io::testutil::TempDir::new("numeric-undo");
    let path = dir.join("capture.wav");
    crate::shell::replace_ui::tests::write_wave(&path, 2400);
    shell.update_in(cx, |shell, window, cx| {
        shell.open_test_document(Origin::new(path.clone()), window, cx);
        let file = shell.file.as_mut().unwrap();
        file.state.document.apply(Update::Opened(
            SignalMeta {
                sample_rate: 24_000.0,
                center_freq: 0.0,
                recording_start: None,
                sample_type: SampleType::new(Domain::Iq, SampleFormat::I16),
                len_samples: 2400,
                container: "wav",
                divisor: 32_768.0,
                source: path.clone(),
            }
            .into(),
            FileInfo {
                stamp: argand_io::write::SourceStamp::of(&path).ok(),
                ..FileInfo::default()
            },
        ));
        shell.start_editing(cx);
        shell.view = Some(crate::navigation::View::full(2400));
        shell.attach_plot(window, cx);
        cx.notify();
    });
    step_frame(cx);
    assert!(
        shell.read_with(cx, |shell, _| shell.is_reference_editable()),
        "test capture must be editable after start_editing settles"
    );
    let initial_len = length(cx, &shell).unwrap();
    select(cx, &shell, 0, 600);
    shell.update_in(cx, |shell, window, cx| {
        shell.delete_selection(window, cx);
    });
    step_frame(cx);
    let edited_len = initial_len - 600;
    assert_eq!(length(cx, &shell), Some(edited_len));
    (shell, dir, cx, initial_len, edited_len)
}

fn input_redo_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "cmd-shift-z"
    } else {
        "ctrl-y"
    }
}

#[gpui_kit::test]
fn undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx, initial_len, edited_len) = edited_capture_for_panel_undo(cx);
    let hint = shell.read_with(cx, |shell, _| shell.reference.hint.clone());

    shell.update_in(cx, |shell, window, cx| {
        shell.edit_reference(&EditReference, window, cx);
    });
    wait_for_panel_focus(
        cx,
        &shell,
        &hint,
        "reference numeric input",
        Shell::is_reference_input_focused,
    );
    let initial_text = shell.read_with(cx, |shell, cx| shell.reference_input_text(cx).unwrap());

    cx.simulate_keystrokes(undo_shortcut());
    step_frame(cx);
    assert_eq!(
        length(cx, &shell),
        Some(edited_len),
        "Ctrl/Cmd+Z in an unchanged numeric field must not undo a signal edit"
    );
    // Verify local field edit -> local undo -> extra undo -> local redo (platform Input binding)
    // all work on the field text without leaking into Shell's signal history.
    cx.simulate_keystrokes("1");
    step_frame(cx);
    assert_eq!(
        shell.read_with(cx, |shell, cx| shell.reference_input_text(cx)),
        Some("1".to_owned())
    );
    cx.simulate_keystrokes(undo_shortcut());
    step_frame(cx);
    assert_eq!(
        shell.read_with(cx, |shell, cx| shell.reference_input_text(cx)),
        Some(initial_text.clone()),
        "local Undo must restore the field's prior text"
    );
    cx.simulate_keystrokes(undo_shortcut());
    step_frame(cx);
    assert_eq!(
        shell.read_with(cx, |shell, cx| shell.reference_input_text(cx)),
        Some(initial_text.clone()),
        "extra Undo at empty field history must keep the field text"
    );
    assert_eq!(
        length(cx, &shell),
        Some(edited_len),
        "extra Ctrl/Cmd+Z after exhausting field undo history must not undo a signal edit"
    );
    cx.simulate_keystrokes(input_redo_shortcut());
    step_frame(cx);
    assert_eq!(
        shell.read_with(cx, |shell, cx| shell.reference_input_text(cx)),
        Some("1".to_owned()),
        "local Redo must restore the undone field text"
    );
    cx.simulate_keystrokes("escape");
    step_frame(cx);
    assert!(
        !shell.read_with(cx, |shell, cx| shell.reference.hint.read(cx).is_open()),
        "Escape must close the reference hint and discard the draft edit"
    );

    shell.update_in(cx, |shell, window, cx| shell.undo(window, cx));
    step_frame(cx);
    assert_eq!(length(cx, &shell), Some(initial_len));

    shell.update_in(cx, |shell, window, cx| {
        shell.edit_reference(&EditReference, window, cx);
    });
    wait_for_panel_focus(
        cx,
        &shell,
        &hint,
        "reopened reference numeric input",
        Shell::is_reference_input_focused,
    );
    cx.simulate_keystrokes(redo_shortcut());
    cx.simulate_keystrokes(input_redo_shortcut());
    step_frame(cx);
    assert_eq!(
        length(cx, &shell),
        Some(initial_len),
        "Redo in a focused numeric field must not redo a signal edit"
    );
}

#[gpui_kit::test]
fn undo_in_selection_and_analysis_panels_does_not_change_signal_edits(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx, _initial_len, edited_len) = edited_capture_for_panel_undo(cx);
    let selection_hint = shell.read_with(cx, |shell, _| shell.selection_hint.clone());
    let analysis_hint = shell.read_with(cx, |shell, _| shell.analysis_hint.clone());

    select(cx, &shell, 0, 200);
    shell.update_in(cx, |shell, window, cx| {
        shell.toggle_selection_panel(window, cx);
    });
    wait_for_panel_focus(
        cx,
        &shell,
        &selection_hint,
        "selection panel input",
        Shell::is_selection_panel_input_focused,
    );
    cx.simulate_keystrokes(undo_shortcut());
    step_frame(cx);
    assert_eq!(
        length(cx, &shell),
        Some(edited_len),
        "Undo in the selection panel input must not undo a signal edit"
    );
    shell.update_in(cx, |shell, _, cx| shell.close_hints(cx));
    step_frame(cx);

    shell.update_in(cx, |shell, window, cx| {
        shell.edit_analysis(&EditAnalysis, window, cx);
    });
    wait_for_panel_focus(
        cx,
        &shell,
        &analysis_hint,
        "analysis settings control",
        Shell::is_analysis_initial_control_focused,
    );
    for _ in 0..8 {
        cx.simulate_keystrokes("tab");
        step_frame(cx);
        cx.simulate_keystrokes(undo_shortcut());
        step_frame(cx);
        assert_eq!(
            length(cx, &shell),
            Some(edited_len),
            "Undo while traversing Analysis settings controls must not undo a signal edit"
        );
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn open_dialog_window(cx: &mut TestAppContext) -> (Entity<Shell>, gpui_kit::VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::theme::install(ThemeMode::Dark, cx);
    });
    let mut shell = None;
    let handle = cx.add_window(|window, cx| {
        let view = cx.new(|cx| Shell::new(Config::default(), None, Session::default(), window, cx));
        shell = Some(view.clone());
        gpui_kit::component::Root::new(view, window, cx)
    });
    let mut vcx = gpui_kit::VisualTestContext::from_window(handle.into(), cx);
    vcx.update(|window, _| window.activate_window());
    step_frame(&mut vcx);
    (shell.unwrap(), vcx)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn press_dialog_key(cx: &mut gpui_kit::VisualTestContext, key: &str) {
    let keystroke =
        cx.update(|_, cx| gpui_kit::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    cx.simulate_event(gpui_kit::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui_kit::KeyUpEvent { keystroke });
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn run_unsaved_dialog_keys(
    shell: &Entity<Shell>,
    cx: &mut gpui_kit::VisualTestContext,
    savable: bool,
    keys: &[&str],
) -> usize {
    let answer = shell.update_in(cx, |_, window, cx| {
        Shell::ask_unsaved("capture.wav", savable, window, cx)
    });
    for _ in 0..2 {
        step_frame(cx);
    }
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    for key in keys {
        press_dialog_key(cx, key);
        step_frame(cx);
    }
    answer
        .try_recv()
        .expect("dialog key sequence must produce an answer")
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[gpui_kit::test]
fn unsaved_dialog_focuses_save_and_routes_enter_to_focused_button(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, mut cx) = open_dialog_window(cx);

    assert_eq!(
        run_unsaved_dialog_keys(&shell, &mut cx, true, &["enter"]),
        0,
        "initial Enter in Save the edits? must activate Save, not Discard"
    );
    assert_eq!(
        run_unsaved_dialog_keys(&shell, &mut cx, true, &["shift-tab", "enter"]),
        2,
        "Enter on focused Cancel must cancel instead of triggering on_ok"
    );
    assert_eq!(
        run_unsaved_dialog_keys(&shell, &mut cx, true, &["shift-tab", "shift-tab", "enter"]),
        1,
        "Enter on focused Discard must discard edits"
    );
    assert_eq!(
        run_unsaved_dialog_keys(&shell, &mut cx, true, &["escape"]),
        2,
        "Escape in Save the edits? must cancel"
    );
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[gpui_kit::test]
fn changed_unsaved_dialog_focuses_cancel_and_requires_explicit_discard(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, mut cx) = open_dialog_window(cx);

    assert_eq!(
        run_unsaved_dialog_keys(&shell, &mut cx, false, &["enter"]),
        2,
        "initial Enter in Discard the edits? must activate Cancel"
    );
    assert_eq!(
        run_unsaved_dialog_keys(&shell, &mut cx, false, &["shift-tab", "enter"]),
        1,
        "Enter after moving focus to Discard must discard edits"
    );
    assert_eq!(
        run_unsaved_dialog_keys(&shell, &mut cx, false, &["escape"]),
        2,
        "Escape in Discard the edits? must cancel"
    );
}
