use super::*;
use crate::shell::plot::navigation_ui::ToggleOrientation;
use crate::shell::replace_ui::tests::{open_window, wait_until, write_wave};
use gpui_kit::Focusable;
use gpui_kit::{TestAppContext, test::TestWindowExt};

fn frame(cx: &mut gpui_kit::VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.simulate_next_frame(cx);
    });
    cx.run_until_parked();
}

fn opened(
    cx: &mut TestAppContext,
) -> (
    Entity<Shell>,
    argand_io::testutil::TempDir,
    &mut gpui_kit::VisualTestContext,
) {
    let (shell, cx) = open_window(cx);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    let dir = argand_io::testutil::TempDir::new("status-reference");
    let path = dir.join("capture.wav");
    write_wave(&path, 2400);
    shell.update_in(cx, |shell, window, cx| {
        shell.open(Origin::new(path), window, cx)
    });
    wait_until(cx, &shell, "reference fixture", |shell| {
        shell.is_reference_editable()
    });
    cx.update(|window, cx| Shell::bind_choose_file(shell.downgrade(), window.window_handle(), cx));
    frame(cx);
    (shell, dir, cx)
}

fn editor(shell: &Entity<Shell>, cx: &gpui_kit::VisualTestContext) -> Entity<Editor> {
    shell.read_with(cx, |shell, cx| {
        shell
            .reference
            .hint
            .read(cx)
            .view()
            .unwrap()
            .downcast::<Editor>()
            .unwrap()
    })
}

fn wait_for_reference_input_focus(cx: &mut gpui_kit::VisualTestContext, shell: &Entity<Shell>) {
    const MAX_FRAMES: usize = 10;
    for _ in 0..MAX_FRAMES {
        frame(cx);
        let ready = cx.update(|window, cx| {
            let shell = shell.read(cx);
            let hint = shell.reference.hint.read(cx);
            let focus = hint.focus_handle();
            hint.is_open()
                && focus.contains_focused(window, cx)
                && !focus.is_focused(window)
                && shell.is_reference_input_focused(window, cx)
        });
        if ready {
            return;
        }
    }
    let state = cx.update(|window, cx| {
        let shell = shell.read(cx);
        let hint = shell.reference.hint.read(cx);
        let focus = hint.focus_handle();
        format!(
            "open={}, contains_focused={}, hint_focused={}, input_focused={}, focused={:?}",
            hint.is_open(),
            focus.contains_focused(window, cx),
            focus.is_focused(window),
            shell.is_reference_input_focused(window, cx),
            window.focused(cx),
        )
    });
    panic!("reference numeric input did not receive focus within {MAX_FRAMES} frames ({state})");
}

#[gpui_kit::test]
fn metadata_status_buttons_preserve_real_plot_focus_without_non_left_capture(
    cx: &mut TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    for disabled in [false, true, false] {
        shell.update_in(cx, |shell, window, cx| {
            shell.replacement_active = disabled;
            window.focus(&shell.focus_target(cx), cx);
            cx.notify();
        });
        frame(cx);
        shell.read_with(cx, |shell, _| {
            assert_eq!(shell.is_reference_editable(), !disabled);
        });
        let mut targets = cx.update(|window, _| {
            [
                "reference-frequency",
                "file-information",
                "analysis-settings",
            ]
            .map(|id| (id, window.find(id).bounds().center()))
            .to_vec()
        });
        targets.extend(cx.update(|window, _| {
            ["orientation-horizontal", "select-time"].map(|id| {
                let bounds = window.find(id).bounds();
                let frame = gpui_kit::point(bounds.center().x, bounds.top() - px(0.5));
                assert!(!bounds.contains(&frame));
                (id, frame)
            })
        }));
        for (id, at) in targets {
            for button in [MouseButton::Right, MouseButton::Middle] {
                cx.simulate_mouse_down(at, button, Default::default());
                frame(cx);
                cx.update(|window, cx| {
                    let shell = shell.read(cx);
                    assert!(
                        shell.focus_target(cx).is_focused(window),
                        "{id}, {button:?}, replacement {disabled} retains real plot focus"
                    );
                    assert!(
                        hints::Panel::ALL
                            .into_iter()
                            .all(|panel| { !shell.information_hint(panel).read(cx).is_open() })
                    );
                });
                cx.simulate_mouse_up(at, button, Default::default());
                frame(cx);
            }
        }
    }
    cx.update(|window, cx| window.click("reference-frequency", cx));
    wait_for_reference_input_focus(cx, &shell);
    shell.read_with(cx, |shell, cx| {
        assert!(shell.reference.hint.read(cx).is_open());
    });
    cx.simulate_keystrokes("escape");
    frame(cx);
}

#[gpui_kit::test]
fn status_reference_edits_and_saves_without_changing_samples(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, dir, cx) = opened(cx);
    let path = dir.join("capture.wav");
    let before = std::fs::read(&path).unwrap()[44..].to_vec();
    cx.update(|window, cx| {
        assert!(window.try_find("reference-frequency-control").is_none());
        let reference = window.find("reference-frequency").bounds();
        let plot = shell
            .read(cx)
            .plot_view()
            .unwrap()
            .read(cx)
            .panel_bounds
            .unwrap();
        assert!(reference.left() >= plot.left());
        assert!(reference.right() <= plot.right());
        assert!(reference.top() < window.find("analysis-settings").bounds().top());
        window.click("reference-frequency", cx);
    });
    wait_for_reference_input_focus(cx, &shell);
    let editor = editor(&shell, cx);
    let input = editor.read_with(cx, |editor, _| editor.input.clone());
    input.update_in(cx, |input, window, cx| {
        input.set_value("10 100 00.8 Hz", window, cx)
    });
    assert_eq!(
        input.read_with(cx, |input, _| input.value().to_string()),
        "10 100 00.8 Hz"
    );
    cx.simulate_keystrokes("enter");
    frame(cx);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.editing().unwrap().reference(), 1_010_001.);
        assert!(shell.editing().unwrap().is_dirty());
    });
    shell.read_with(cx, |shell, cx| {
        assert!(!shell.reference.hint.read(cx).is_open())
    });
    assert!(editor.read_with(cx, |editor, _| !editor.refused));
    cx.simulate_keystrokes("escape");
    frame(cx);
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-s"
    } else {
        "ctrl-s"
    });
    wait_until(cx, &shell, "reference save", |shell| {
        shell.saving.is_none() && shell.editing().is_some_and(|editing| !editing.is_dirty())
    });
    let source = argand_io::open(&path, &Default::default()).unwrap();
    assert_eq!(source.meta().center_freq, 1_010_001.);
    let bytes = std::fs::read(&path).unwrap();
    let data = bytes.windows(4).position(|part| part == b"data").unwrap() + 8;
    assert_eq!(&bytes[data..], before);
}

#[gpui_kit::test]
fn reference_draft_rejects_invalid_and_stale_values_and_isolates_plot_keys(
    cx: &mut TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    cx.update(|window, cx| window.click("reference-frequency", cx));
    wait_for_reference_input_focus(cx, &shell);
    let editor = editor(&shell, cx);
    let input = editor.read_with(cx, |editor, _| editor.input.clone());
    input.update_in(cx, |input, window, cx| input.set_value("bad", window, cx));
    cx.simulate_keystrokes("enter");
    frame(cx);
    assert!(editor.read_with(cx, |editor, _| editor.refused));
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.editing().unwrap().reference()),
        0.
    );
    let grid = shell.read_with(cx, |shell, _| shell.session.show_grid);
    cx.simulate_keystrokes("ctrl-g");
    cx.simulate_keystrokes("space");
    frame(cx);
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.session.show_grid),
        grid
    );
    input.update_in(cx, |input, window, cx| input.set_value("200", window, cx));
    shell.update_in(cx, |shell, window, cx| {
        shell.set_reference(100., window, cx);
    });
    editor.update_in(cx, |editor, window, cx| {
        assert!(!editor.commit(window, cx));
    });
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.editing().unwrap().reference()),
        100.
    );
    cx.simulate_keystrokes("escape");
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(!shell.reference.hint.read(cx).is_open())
    });
}

#[gpui_kit::test]
fn closing_reference_commits_outside_draft_but_escape_discards_it(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    cx.update(|window, cx| window.click("reference-frequency", cx));
    wait_for_reference_input_focus(cx, &shell);
    let input = editor(&shell, cx).read_with(cx, |editor, _| editor.input.clone());
    input.update_in(cx, |input, window, cx| {
        input.set_value("123 Hz", window, cx)
    });
    cx.simulate_mouse_down(
        gpui_kit::point(px(40.), px(300.)),
        MouseButton::Left,
        Default::default(),
    );
    cx.simulate_mouse_up(
        gpui_kit::point(px(40.), px(300.)),
        MouseButton::Left,
        Default::default(),
    );
    frame(cx);
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.editing().unwrap().reference()),
        123.
    );
    cx.update(|window, cx| window.click("reference-frequency", cx));
    wait_for_reference_input_focus(cx, &shell);
    let input = editor(&shell, cx).read_with(cx, |editor, _| editor.input.clone());
    input.update_in(cx, |input, window, cx| input.set_value("456", window, cx));
    cx.simulate_keystrokes("escape");
    frame(cx);
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.editing().unwrap().reference()),
        123.
    );
}

#[gpui_kit::test]
fn edit_menu_opens_reference_and_uses_guarded_command_availability(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    // F10, Edit, then Selection panel followed by Reference frequency.
    cx.simulate_keystrokes("f10 down down right");
    frame(cx);
    let at = cx.update(|window, _| {
        window
            .find_all(gpui_kit::ElementId::Integer(9))
            .into_iter()
            .find(|row| {
                row.path()
                    .iter()
                    .filter(|id| **id == gpui_kit::ElementId::Name("submenu".into()))
                    .count()
                    == 1
            })
            .expect("Reference menu row")
            .bounds()
            .center()
    });
    cx.simulate_click(at, Default::default());
    wait_for_reference_input_focus(cx, &shell);
    cx.update(|window, _| {
        assert!(window.try_find("reference-editor").is_some());
        assert!(window.try_find("save-reference").is_none());
    });
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.information_panel, Some(hints::Panel::Reference));
        assert!(shell.command_availability().is_enabled::<EditReference>());
        assert!(shell.reference.hint.read(cx).is_open());
    });
    cx.simulate_keystrokes("escape");
    frame(cx);
    shell.update(cx, |shell, cx| {
        shell.replacement_active = true;
        cx.notify();
    });
    cx.update(|window, cx| window.dispatch_action(Box::new(EditReference), cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(!shell.command_availability().is_enabled::<EditReference>());
        assert!(!shell.reference.hint.read(cx).is_open());
    });
}

#[gpui_kit::test]
fn recording_panel_commits_start_and_modes_keep_history_and_analysis(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    shell.update_in(cx, |shell, window, cx| {
        shell.set_reference(12000., window, cx)
    });
    cx.update(|window, cx| window.click("reference-frequency", cx));
    wait_for_reference_input_focus(cx, &shell);
    let panel = editor(&shell, cx);
    let input = panel.read_with(cx, |editor, _| editor.start_input.clone());
    input.update_in(cx, |input, window, cx| {
        let value = DateTime::Single("2026-11-23T23:59:59".parse().ok());
        input.set_date_time(value, window, cx);
        cx.emit(DatePickerEvent::Change(input.date_time()));
    });
    cx.simulate_keystrokes("enter");
    frame(cx);
    let (version, generation) = shell.read_with(cx, |shell, _| {
        assert_eq!(
            shell
                .editing()
                .unwrap()
                .recording_start()
                .unwrap()
                .format(3),
            "2026-11-23T23:59:59.000Z"
        );
        (
            shell.editing().unwrap().version(),
            shell
                .file
                .as_ref()
                .unwrap()
                .state
                .analyst
                .generation_for_test(),
        )
    });
    shell.read_with(cx, |shell, cx| {
        assert!(!shell.reference.hint.read(cx).is_open())
    });
    cx.update(|window, cx| window.click("reference-frequency", cx));
    wait_for_reference_input_focus(cx, &shell);
    let input = editor(&shell, cx).read_with(cx, |editor, _| editor.start_input.clone());
    cx.update(|window, cx| window.click("time-absolute", cx));
    frame(cx);
    cx.update(|window, cx| window.click("frequency-relative", cx));
    frame(cx);
    shell.read_with(cx, |shell, _| {
        assert!(shell.absolute_start().is_some());
        assert_eq!(shell.session.frequency_mode, FrequencyMode::Baseband);
        assert_eq!(shell.editing().unwrap().version(), version);
        assert_eq!(
            shell
                .file
                .as_ref()
                .unwrap()
                .state
                .analyst
                .generation_for_test(),
            generation
        );
    });
    input.update_in(cx, |input, window, cx| {
        input.set_date_time(DateTime::Single(None), window, cx);
        cx.emit(DatePickerEvent::Change(input.date_time()));
    });
    cx.simulate_keystrokes("enter");
    frame(cx);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.editing().unwrap().recording_start(), None);
        assert_eq!(shell.session.time_origin, TimeOrigin::Absolute);
        assert!(shell.absolute_start().is_none());
    });
}

#[gpui_kit::test]
fn untouched_start_draft_preserves_precise_trim_origin_on_blur_and_escape(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    shell.update_in(cx, |shell, window, cx| {
        let start = argand_core::RecordingTime::parse("2026-11-23T12:34:56.123Z");
        shell.set_recording_start(start, window, cx);
        let editing = shell.editing_mut().unwrap();
        editing.delete(argand_core::SampleSpan::between(0, 1).unwrap());
        editing.mark_saved();
        shell.selection = argand_core::SampleSpan::between(10, 20);
    });
    let snapshot = |shell: &Shell| {
        let editing = shell.editing().unwrap();
        (
            editing.recording_start(),
            editing.version(),
            editing.is_dirty(),
            shell.selection,
            shell
                .file
                .as_ref()
                .unwrap()
                .state
                .analyst
                .generation_for_test(),
        )
    };
    let before = shell.read_with(cx, |shell, _| snapshot(shell));
    assert_ne!(before.0.unwrap(), before.0.unwrap().rounded(3));
    for escape in [false, true] {
        cx.update(|window, cx| window.click("reference-frequency", cx));
        wait_for_reference_input_focus(cx, &shell);
        let input = editor(&shell, cx).read_with(cx, |editor, _| editor.start_input.clone());
        let civil_start = input.read_with(cx, |input, _| {
            input
                .date_time()
                .start()
                .map(|value| value.strftime("%Y-%m-%dT%H:%M:%S%.9fZ").to_string())
        });
        assert_eq!(
            civil_start.as_deref(),
            Some("2026-11-23T12:34:56.000000000Z")
        );
        input.update_in(cx, |input, window, cx| {
            window.focus(&input.focus_handle(cx), cx)
        });
        frame(cx);
        if escape {
            cx.simulate_keystrokes("escape");
        } else {
            cx.simulate_click(gpui_kit::point(px(40.), px(300.)), Default::default());
        }
        frame(cx);
        assert_eq!(shell.read_with(cx, |shell, _| snapshot(shell)), before);
    }
}

#[gpui_kit::test]
fn corner_button_is_centered_in_bottom_right_ruler_intersection(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    for minimap_size in [
        crate::panels::MinimapSize::default(),
        crate::panels::MinimapSize::Px(16.),
    ] {
        shell.update(cx, |shell, cx| {
            shell.config.panels.minimap_size = minimap_size;
            cx.notify();
        });
        for width in [800., 640.] {
            cx.simulate_resize(gpui_kit::size(px(width), px(600.)));
            for _ in 0..2 {
                frame(cx);
                cx.update(|window, cx| {
                    let plot = shell.read(cx).plot_view().unwrap().read(cx);
                    let geometry = plot.geometry.unwrap();
                    let corner = geometry.reference_corner();
                    let button = window.find("reference-frequency").bounds();
                    assert_eq!(corner.left(), geometry.spectrum.right());
                    assert_eq!(corner.top(), geometry.spectrum.bottom());
                    assert_eq!(button.size, size(px(24.), px(24.)));
                    let delta = button.center() - corner.center();
                    assert!(f32::from(delta.x).abs() <= 1.);
                    assert!(f32::from(delta.y).abs() <= 1.);
                    assert!(button.left() >= corner.left() && button.right() <= corner.right());
                    assert!(button.top() >= corner.top() && button.bottom() <= corner.bottom());
                    assert!(!button.intersects(&geometry.minimap));
                    if minimap_size == crate::panels::MinimapSize::Px(16.) {
                        let actual = geometry
                            .orientation
                            .axes(geometry.minimap.size.width, geometry.minimap.size.height)
                            .1;
                        assert_eq!(
                            actual,
                            px(15.),
                            "configured overview thickness remains16px including separator"
                        );
                        assert!(corner.size.width >= px(25.));
                    }
                    window.dispatch_action(Box::new(ToggleOrientation), cx);
                });
            }
        }
    }
}

#[gpui_kit::test]
fn corner_button_follows_the_painted_rulers_in_the_first_resize_frame(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    shell.update(cx, |shell, cx| {
        let total = shell
            .file
            .as_ref()
            .unwrap()
            .state
            .document
            .meta()
            .unwrap()
            .len_samples;
        let (low, high) = shell.extents().unwrap().hertz;
        shell.selection = argand_core::SampleSpan::between(0, total);
        shell.band = argand_core::FrequencyBand::between(low, high);
        cx.notify();
    });
    frame(cx);
    for orientation in [
        crate::navigation::orientation::Mode::Horizontal,
        crate::navigation::orientation::Mode::Vertical,
    ] {
        cx.update(|window, cx| {
            if shell.read(cx).session.orientation != orientation {
                window.dispatch_action(Box::new(ToggleOrientation), cx);
            }
        });
        frame(cx);
        for (width, height) in [(800., 600.), (1000., 600.), (1000., 700.), (640., 400.)] {
            let (previous_panel, previous_geometry, previous_viewport) = cx.update(|window, cx| {
                let plot = shell.read(cx).plot_view().unwrap().read(cx);
                (
                    plot.panel_bounds.unwrap(),
                    plot.geometry.unwrap(),
                    window.viewport_size(),
                )
            });
            cx.simulate_resize(gpui_kit::size(px(width), px(height)));
            shell.update(cx, |shell, cx| {
                shell.plot_view().unwrap().update(cx, |plot, _| {
                    plot.panel_bounds = Some(previous_panel);
                    plot.geometry = Some(previous_geometry);
                });
            });
            cx.update(|window, cx| {
                window.render_frame(cx);
                let tint: gpui_kit::Background = cx.theme().blue_light.opacity(0.3).into();
                let painted = window
                    .painted_quads()
                    .into_iter()
                    .filter(|quad| quad.background == tint)
                    .max_by(|a, b| {
                        let a_area = a.bounds.size.width.as_f32() * a.bounds.size.height.as_f32();
                        let b_area = b.bounds.size.width.as_f32() * b.bounds.size.height.as_f32();
                        a_area.total_cmp(&b_area)
                    })
                    .expect("full selection paints the actual plot");
                let scale = window.scale_factor();
                let spectrum = Bounds::new(
                    point(
                        px(painted.bounds.origin.x.as_f32() / scale),
                        px(painted.bounds.origin.y.as_f32() / scale),
                    ),
                    size(
                        px(painted.bounds.size.width.as_f32() / scale),
                        px(painted.bounds.size.height.as_f32() / scale),
                    ),
                );
                let viewport = window.viewport_size();
                let panel = Bounds::new(
                    previous_panel.origin,
                    size(
                        previous_panel.size.width + viewport.width - previous_viewport.width,
                        previous_panel.size.height + viewport.height - previous_viewport.height,
                    ),
                );
                let button = window.find("reference-frequency").bounds();
                let expected = point(
                    (spectrum.right() + panel.right()) / 2.,
                    (spectrum.bottom() + panel.bottom()) / 2.,
                );
                let delta = button.center() - expected;
                assert!(
                    f32::from(delta.x).abs() <= 1. && f32::from(delta.y).abs() <= 1.,
                    "{orientation:?} {width}x{height}: button {:?}, expected {expected:?}, spectrum {spectrum:?}, panel {panel:?}",
                    button.center(),
                );
            });
        }
    }
}

fn scale_menu_row(
    cx: &mut gpui_kit::VisualTestContext,
    index: u64,
    depth: usize,
) -> gpui_kit::Point<Pixels> {
    cx.update(|window, _| {
        window
            .find_all(gpui_kit::ElementId::Integer(index))
            .into_iter()
            .find(|row| {
                row.path()
                    .iter()
                    .filter(|id| **id == gpui_kit::ElementId::Name("submenu".into()))
                    .count()
                    == depth
            })
            .unwrap()
            .bounds()
            .center()
    })
}

#[gpui_kit::test]
fn scale_menu_keycaps_keep_explicit_choices_idempotent(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    shell.update_in(cx, |shell, window, cx| {
        shell.set_reference(12000., window, cx);
        shell.set_recording_start(
            argand_core::RecordingTime::parse("2026-11-24T00:00:00.123Z"),
            window,
            cx,
        );
    });
    let version = shell.read_with(cx, |shell, _| shell.editing().unwrap().version());
    for (branch, choice) in [(7, 1), (7, 1), (8, 0), (8, 0)] {
        cx.simulate_keystrokes("f10 down down down right");
        frame(cx);
        let at = scale_menu_row(cx, branch, 1);
        cx.simulate_click(at, Default::default());
        frame(cx);
        cx.update(|window, _| {
            let keycaps = window
                .find_all("command-shortcut")
                .into_iter()
                .filter(|row| {
                    row.path()
                        .iter()
                        .filter(|id| **id == gpui_kit::ElementId::Name("submenu".into()))
                        .count()
                        == 2
                })
                .count();
            assert_eq!(
                keycaps, 1,
                "only the unchecked available target exposes the toggle key"
            );
        });
        let at = scale_menu_row(cx, choice, 2);
        cx.simulate_click(at, Default::default());
        frame(cx);
        shell.read_with(cx, |shell, _| {
            assert_eq!(shell.editing().unwrap().version(), version);
            if branch == 7 {
                assert_eq!(shell.session.time_origin, TimeOrigin::Absolute);
            } else {
                assert_eq!(shell.session.frequency_mode, FrequencyMode::Baseband);
            }
        });
    }
}

#[gpui_kit::test]
fn metadata_fields_share_underlined_rows_and_reference_steps_keep_the_existing_contract(
    cx: &mut TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    cx.update(|window, cx| window.click("reference-frequency", cx));
    wait_for_reference_input_focus(cx, &shell);
    let number = editor(&shell, cx).read_with(cx, |editor, _| editor.number.clone());
    cx.update(|window, cx| {
        let frequency = window.find(("numeric-field", number.entity_id())).bounds();
        let start = window.find("recording-start-input").bounds();
        let freq_relative = window.find("frequency-relative").bounds();
        let time_relative = window.find("time-relative").bounds();
        let freq_absolute = window.find("frequency-absolute").bounds();
        let time_absolute = window.find("time-absolute").bounds();
        assert_eq!(
            freq_relative.left(),
            time_relative.left(),
            "Relative scale radios align vertically across Frequency and Time"
        );
        assert_eq!(
            freq_absolute.left(),
            time_absolute.left(),
            "Absolute scale radios align vertically across Frequency and Time"
        );
        assert!(
            frequency.left() > start.left(),
            "controls size to their content"
        );
        assert_eq!(frequency.right(), start.right());
        assert!(
            start.size.width >= start_input_width(window, cx),
            "recording start picker fits the full YYYY-MM-DD HH:MM:SS timestamp and clear chrome"
        );
        // The shared focus underline adds one pixel to the focused number.
        assert!((frequency.size.height - start.size.height).abs() <= px(1.));
        window.click("reference-up", cx);
    });
    frame(cx);
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.editing().unwrap().reference()),
        1.
    );
    cx.simulate_keystrokes("up");
    frame(cx);
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.editing().unwrap().reference()),
        2.
    );
}

#[gpui_kit::test]
fn creation_default_is_clean_and_saved_clear_does_not_resurrect(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, dir, cx) = opened(cx);
    let path = dir.join("capture.wav");
    let expected = std::fs::metadata(&path)
        .unwrap()
        .created()
        .ok()
        .and_then(argand_core::RecordingTime::from_timestamp);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.editing().unwrap().recording_start(), expected);
        assert!(!shell.editing().unwrap().is_dirty());
        assert_eq!(shell.editing().unwrap().file().meta.recording_start, None);
    });
    shell.update_in(cx, |shell, window, cx| {
        // Also exercise clear deterministically on filesystems without birthtime.
        if shell.editing().unwrap().recording_start().is_none() {
            shell.set_recording_start(
                argand_core::RecordingTime::parse("2026-11-23T12:00:00Z"),
                window,
                cx,
            );
        }
        shell.set_recording_start(None, window, cx);
    });
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-s"
    } else {
        "ctrl-s"
    });
    wait_until(cx, &shell, "clear save", |shell| {
        shell.saving.is_none() && shell.editing().is_some_and(|editing| !editing.is_dirty())
    });
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.editing().unwrap().recording_start(), None)
    });
    assert_eq!(
        argand_io::open(&path, &argand_io::OpenHints::default())
            .unwrap()
            .meta()
            .recording_start,
        None
    );
}

#[gpui_kit::test]
fn first_frequency_geometry_replaces_the_provisional_common_unit(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, cx) = open_window(cx);
    let dir = argand_io::testutil::TempDir::new("frequency-first-layout");
    let path = dir.join("capture.wav");
    write_wave(&path, 2400);
    shell.update_in(cx, |shell, window, cx| {
        let mut origin = Origin::new(path);
        origin.hints.center_freq = Some(12_590_000.);
        shell.open(origin, window, cx);
    });
    wait_until(cx, &shell, "frequency geometry", |shell| {
        shell.plot.is_some() && shell.is_reference_editable()
    });
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        use argand_core::frequency::FrequencyUnit;
        assert_eq!(shell.frequency_unit(), FrequencyUnit::KHz);
        let snapshot = shell.plot_snapshot(cx).unwrap();
        assert_eq!(snapshot.extents.frequency_unit, shell.frequency_unit());
        assert!(
            shell
                .file
                .as_ref()
                .unwrap()
                .state
                .document
                .meta()
                .unwrap()
                .sample_rate
                == 24_000.
        );
    });
}

#[gpui_kit::test]
fn frequency_edit_hold_keeps_all_units_and_releases_after_commit_revert_or_new_document(
    cx: &mut TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, dir, cx) = opened(cx);
    shell.update_in(cx, |shell, window, cx| {
        shell.set_reference(10_300., window, cx);
        let span = shell.plot.unwrap().height as f64 / 24_000.;
        shell.frequency = crate::navigation::frequency::View {
            start: (1. - span) / 2.,
            span,
        };
        shell.frequency_scheme = None;
        shell.open_reference(window, cx);
    });
    wait_for_reference_input_focus(cx, &shell);
    let panel = editor(&shell, cx);
    panel.update_in(cx, |panel, window, cx| {
        panel
            .input
            .update(cx, |input, cx| input.set_value("10.2", window, cx));
    });
    cx.simulate_resize(gpui_kit::size(px(800.), px(601.)));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.frequency_unit().symbol(), "kHz");
        assert_eq!(
            shell.plot_snapshot(cx).unwrap().extents.frequency_unit,
            shell.frequency_unit()
        );
    });
    panel.read_with(cx, |panel, cx| {
        assert_eq!(panel.number.read(cx).displayed_unit(), "kHz");
        assert_eq!(panel.number.read(cx).value_hz(cx), Some(10_200.));
    });
    shell.update_in(cx, |shell, _, cx| {
        shell
            .reference
            .hint
            .update(cx, |hint, cx| hint.close(false, cx))
    });
    frame(cx);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.editing().unwrap().reference(), 10_200.);
        assert!(shell.frequency_hold.is_none());
    });
    shell.update_in(cx, |shell, window, cx| shell.open_reference(window, cx));
    wait_for_reference_input_focus(cx, &shell);
    editor(&shell, cx).update_in(cx, |panel, window, cx| {
        panel
            .input
            .update(cx, |input, cx| input.set_value("1 MHz", window, cx))
    });
    shell.update_in(cx, |shell, _, cx| {
        shell
            .reference
            .hint
            .update(cx, |hint, cx| hint.close(true, cx))
    });
    frame(cx);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.editing().unwrap().reference(), 10_200.);
        assert!(shell.frequency_hold.is_none());
    });
    shell.update_in(cx, |shell, window, cx| {
        shell.hold_frequency_unit(FrequencyEdit::Information(hints::Panel::Reference), None);
        let old = shell.frequency_hold.unwrap();
        shell.hold_frequency_unit(FrequencyEdit::Information(hints::Panel::Reference), None);
        let current = shell.frequency_hold.unwrap();
        shell.release_frequency_unit(old, cx);
        assert_eq!(
            shell.frequency_hold,
            Some(current),
            "old same-document close cannot release a reopened surface"
        );
        shell.open_test_document(Origin::new(dir.join("other.wav")), window, cx);
        assert!(shell.frequency_hold.is_none());
    });
    frame(cx);
}

#[gpui_kit::test]
fn reference_hint_follows_committed_metadata_and_history_in_both_modes(cx: &mut TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    for mode in [FrequencyMode::Baseband, FrequencyMode::Physical] {
        shell.update_in(cx, |shell, window, cx| {
            shell.set_reference(0., window, cx);
            shell.session.frequency_mode = mode;
            shell.open_reference(window, cx);
        });
        wait_for_reference_input_focus(cx, &shell);
        let unit = shell.read_with(cx, |shell, _| shell.frequency_unit());
        let panel = editor(&shell, cx);
        panel.update_in(cx, |panel, window, cx| {
            panel
                .input
                .update(cx, |input, cx| input.set_value("12000 Hz", window, cx));
        });
        frame(cx);
        assert_eq!(shell.read_with(cx, |shell, _| shell.frequency_unit()), unit);
        cx.simulate_keystrokes("enter");
        frame(cx);
        cx.simulate_keystrokes("escape");
        frame(cx);
        for (action, expected) in [(None, 12000.), (Some(false), 0.), (Some(true), 12000.)] {
            if let Some(redo) = action {
                cx.update(|window, cx| {
                    let action: Box<dyn gpui_kit::Action> = if redo {
                        Box::new(editing_ui::Redo)
                    } else {
                        Box::new(editing_ui::Undo)
                    };
                    window.dispatch_action(action, cx);
                });
                frame(cx);
            }
            shell.read_with(cx, |shell, cx| {
                assert_eq!(
                    shell
                        .file
                        .as_ref()
                        .unwrap()
                        .state
                        .document
                        .meta()
                        .unwrap()
                        .center_freq,
                    0.
                );
                assert_eq!(
                    shell.plot_snapshot(cx).unwrap().reference_frequency,
                    expected
                );
                assert_eq!(shell.session.frequency_mode, mode);
                let plot = shell.plot_view().unwrap().read(cx);
                let hint = plot.geometry.unwrap().unit_hints[1].unwrap();
                if mode == FrequencyMode::Physical && expected != 0. {
                    assert_eq!(hint.text, "Reference frequency");
                    assert_eq!(hint.reference, Some((expected, shell.frequency_unit())));
                } else {
                    assert_eq!(hint.text, "Frequency scale");
                    assert!(hint.reference.is_none());
                }
            });
        }
    }
}

#[test]
fn corner_modes_follow_screen_axes_in_every_state() {
    for frequency in [false, true] {
        for time in [false, true] {
            let horizontal = CornerModes::new(frequency, time, false);
            assert_eq!(horizontal.vertical, frequency);
            assert_eq!(horizontal.horizontal, time);
            let vertical = CornerModes::new(frequency, time, true);
            assert_eq!(vertical.vertical, time);
            assert_eq!(vertical.horizontal, frequency);
        }
    }
    assert_eq!(
        CornerModes::new(true, false, false).description(),
        "Vertical: Absolute. Horizontal: Relative"
    );
}

#[gpui_kit::test]
fn zero_reference_disables_absolute_dispatch_and_restores_saved_frequency_preference(
    cx: &mut TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    for reference in [12000., 0., 24000.] {
        shell.update_in(cx, |shell, window, cx| {
            shell.set_reference(reference, window, cx)
        });
        frame(cx);
        shell.read_with(cx, |shell, _| {
            let available = shell.command_availability();
            assert_eq!(
                available.is_enabled::<plot::navigation_ui::PhysicalFrequency>(),
                reference != 0.
            );
            assert_eq!(
                available.is_enabled::<plot::navigation_ui::ToggleFrequencyMode>(),
                reference != 0.
            );
            assert_eq!(
                shell.effective_frequency_mode(),
                if reference == 0. {
                    FrequencyMode::Baseband
                } else {
                    FrequencyMode::Physical
                }
            );
            assert_eq!(shell.session.frequency_mode, FrequencyMode::Physical);
        });
        if reference == 0. {
            cx.update(|window, cx| {
                window.dispatch_action(Box::new(plot::navigation_ui::ToggleFrequencyMode), cx)
            });
            cx.update(|window, cx| {
                window.dispatch_action(Box::new(plot::navigation_ui::PhysicalFrequency), cx)
            });
            frame(cx);
            shell.read_with(cx, |shell, _| {
                assert_eq!(shell.effective_frequency_mode(), FrequencyMode::Baseband);
                assert_eq!(shell.session.frequency_mode, FrequencyMode::Physical);
            });
        }
    }
}

#[gpui_kit::test]
fn format_commands_follow_effective_absolute_time_without_changing_hidden_preference(
    cx: &mut TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let (shell, _dir, cx) = opened(cx);
    shell.update_in(cx, |shell, window, cx| {
        shell.set_recording_start(
            argand_core::RecordingTime::parse("2026-11-23T00:00:00Z"),
            window,
            cx,
        );
        shell.set_time_ruler(Mode::Seconds, cx);
        shell.set_time_origin(TimeOrigin::Absolute, cx);
    });
    frame(cx);
    shell.read_with(cx, |shell, _| {
        let commands = shell.command_availability();
        assert!(!commands.is_enabled::<plot::navigation_ui::ClockRuler>());
        assert!(!commands.is_enabled::<plot::navigation_ui::SecondsRuler>());
        assert!(!commands.is_enabled::<plot::navigation_ui::SamplesRuler>());
    });
    cx.update(|window, cx| window.dispatch_action(Box::new(plot::navigation_ui::SamplesRuler), cx));
    frame(cx);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.session.time_ruler, Mode::Seconds)
    });
    shell.update_in(cx, |shell, window, cx| {
        shell.set_recording_start(None, window, cx)
    });
    frame(cx);
    shell.read_with(cx, |shell, _| {
        let commands = shell.command_availability();
        assert!(commands.is_enabled::<plot::navigation_ui::ClockRuler>());
        assert!(commands.is_enabled::<plot::navigation_ui::SecondsRuler>());
        assert!(commands.is_enabled::<plot::navigation_ui::SamplesRuler>());
        assert_eq!(shell.session.time_origin, TimeOrigin::Absolute);
    });
    cx.update(|window, cx| window.dispatch_action(Box::new(plot::navigation_ui::SamplesRuler), cx));
    frame(cx);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.session.time_ruler, Mode::Samples)
    });
}
