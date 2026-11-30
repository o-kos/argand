use super::*;

#[test]
fn shared_readout_honours_all_ruler_modes_and_frequency_units() {
    use crate::navigation::time_ruler::Mode;

    for (mode, time) in [
        (Mode::Clock, "0:12.000"),
        (Mode::Seconds, "12.000 s"),
        (Mode::Samples, "#24,001,000"),
    ] {
        for (hertz, frequency) in [
            ((-0.5, 0.5), "-0.250 Hz"),
            ((-24000., 24000.), "-12 kHz"),
            ((99e6, 101e6), "99.500 MHz"),
            ((1e9, 3e9), "1.500 GHz"),
        ] {
            let extents = Extents {
                frequency_unit: argand_core::frequency::FrequencyUnit::coordinates(
                    hertz.0,
                    hertz.1,
                    (hertz.1 - hertz.0) / 500.,
                ),
                frequency_offset: 0.,
                orientation: crate::navigation::orientation::Mode::Horizontal,
                time: crate::navigation::time_ruler::Ruler {
                    start: None,
                    mode,
                    view: crate::navigation::View {
                        start: 24_000_000,
                        len: 2000,
                    },
                    total: 48_000_000,
                },
                seconds: (12., 12.001),
                hertz,
            };
            let readout = Readout::from_fractions((0.5, 0.75), extents, (1000., 500.));
            assert_eq!(readout.time, time);
            assert_eq!(readout.frequency, frequency);
        }
    }
}

#[test]
fn physical_values_follow_requested_extents_and_inverted_frequency_axis() {
    let plot = Rect {
        x: 10.,
        y: 20.,
        width: 1000.,
        height: 500.,
    };
    let extents = Extents {
        frequency_unit: argand_core::frequency::FrequencyUnit::MHz,
        frequency_offset: 0.,
        orientation: crate::navigation::orientation::Mode::Horizontal,
        time: crate::navigation::time_ruler::Ruler::CLOCK,
        seconds: (12., 12.001),
        hertz: (99e6, 101e6),
    };
    let center = Readout::at(plot, point(px(510.), px(270.)), extents, 1.).unwrap();
    assert_eq!(center.time, "0:12.000");
    assert_eq!(center.frequency, "100 MHz");
    let top = Readout::at(plot, point(px(10.), px(20.)), extents, 1.).unwrap();
    assert_eq!(top.frequency, "101 MHz");
    assert!(Readout::at(plot, point(px(510.), px(19.)), extents, 1.).is_none());
    assert!(Readout::at(plot, point(px(1011.), px(270.)), extents, 1.).is_none());
}

#[test]
fn hidpi_time_badges_round_to_milliseconds_while_frequency_keeps_pixel_precision() {
    let plot = Rect {
        x: 0.,
        y: 0.,
        width: 500.,
        height: 500.,
    };
    let extents = Extents {
        frequency_unit: argand_core::frequency::FrequencyUnit::Hz,
        frequency_offset: 0.,
        orientation: crate::navigation::orientation::Mode::Horizontal,
        time: crate::navigation::time_ruler::Ruler::CLOCK,
        seconds: (0., 0.5),
        hertz: (0., 0.5),
    };
    let first = Readout::at(plot, point(px(0.5), px(0.5)), extents, 2.).unwrap();
    let next = Readout::at(plot, point(px(1.), px(1.)), extents, 2.).unwrap();
    assert_eq!(first.time, "0:00.001");
    assert_eq!(next.time, "0:00.001");
    assert_eq!(first.frequency, "0.4995 Hz");
    assert_eq!(next.frequency, "0.4990 Hz");
}

#[test]
fn badge_measurements_are_reused_until_ruler_or_font_changes() {
    struct CountingMeasure(std::cell::Cell<usize>);
    impl LabelMeasure for CountingMeasure {
        fn width(&self, text: &str, size: f32) -> f32 {
            self.0.set(self.0.get() + 1);
            argand_core::testutil::DejaVuSans.width(text, size)
        }
        fn digit_height(&self, size: f32) -> f32 {
            size
        }
    }
    let labels = CountingMeasure(std::cell::Cell::new(0));
    let metrics = BadgeMetrics::default();
    let key = BadgeKey {
        plot: Rect {
            x: 0.,
            y: 0.,
            width: 1000.,
            height: 500.,
        },
        extents: Extents {
            frequency_unit: argand_core::frequency::FrequencyUnit::MHz,
            frequency_offset: 0.,
            orientation: crate::navigation::orientation::Mode::Horizontal,
            time: crate::navigation::time_ruler::Ruler::CLOCK,
            seconds: (0., 1.),
            hertz: (-24000., 24000.),
        },
        scale: 1.,
        font: gpui_kit::font("test"),
        schemes: [
            Some(axis::TickScheme::new(0.001, 1.)),
            Some(
                axis::TickScheme::new(1., 48000.)
                    .with_frequency_unit(argand_core::frequency::FrequencyUnit::MHz),
            ),
        ],
    };
    let expected = metrics.get(key.clone(), &labels);
    for _ in 0..1000 {
        assert_eq!(metrics.clone().get(key.clone(), &labels), expected);
    }
    assert_eq!(labels.0.get(), 4);
    let mut changed = key;
    changed.extents.seconds = (0., 1000.);
    metrics.get(changed.clone(), &labels);
    assert_eq!(labels.0.get(), 8);
    changed.extents.time.mode = crate::navigation::time_ruler::Mode::Samples;
    metrics.get(changed.clone(), &labels);
    assert_eq!(labels.0.get(), 12);
    changed.plot.width = 2000.;
    metrics.get(changed.clone(), &labels);
    assert_eq!(labels.0.get(), 16);
    changed.scale = 2.;
    metrics.get(changed.clone(), &labels);
    assert_eq!(labels.0.get(), 20);
    changed.font = gpui_kit::font("other");
    metrics.get(changed, &labels);
    assert_eq!(labels.0.get(), 24);
}

#[test]
fn sample_width_keeps_exact_large_capture_indices() {
    let plot = Rect {
        x: 0.,
        y: 0.,
        width: 1000.,
        height: 500.,
    };
    let extents = Extents {
        frequency_unit: argand_core::frequency::FrequencyUnit::MHz,
        frequency_offset: 0.,
        orientation: crate::navigation::orientation::Mode::Horizontal,
        time: crate::navigation::time_ruler::Ruler {
            start: None,
            mode: crate::navigation::time_ruler::Mode::Samples,
            view: crate::navigation::View {
                start: u64::MAX - 4096,
                len: 4096,
            },
            total: u64::MAX,
        },
        seconds: (0., 1.),
        hertz: (-1., 1.),
    };
    let widths = measure_badges(
        plot,
        extents,
        [
            Some(axis::TickScheme::new(0.001, 1.)),
            Some(
                axis::TickScheme::new(1000., extents.hertz.1 - extents.hertz.0)
                    .with_frequency_unit(extents.frequency_unit),
            ),
        ],
        &argand_core::testutil::DejaVuSans,
    );
    let last = format!("#{}", u64::MAX - 1);
    assert_eq!(
        widths[0],
        argand_core::testutil::DejaVuSans
            .width(&last, LABEL_SIZE)
            .ceil()
            + 6.
    );
}

#[test]
fn vertical_readouts_follow_time_down_and_frequency_right() {
    let extents = Extents {
        frequency_unit: argand_core::frequency::FrequencyUnit::KHz,
        frequency_offset: 0.,
        orientation: crate::navigation::orientation::Mode::Vertical,
        time: crate::navigation::time_ruler::Ruler::CLOCK,
        seconds: (10., 20.),
        hertz: (-12000., 12000.),
    };
    let plot = Rect {
        x: 10.,
        y: 20.,
        width: 400.,
        height: 200.,
    };
    let center = Readout::at(plot, point(px(210.), px(120.)), extents, 1.).unwrap();
    let left = Readout::at(plot, point(px(10.), px(120.)), extents, 1.).unwrap();
    let bottom = Readout::at(plot, point(px(210.), px(220.)), extents, 1.).unwrap();
    assert_eq!(center.time, left.time);
    assert_eq!(center.frequency, "0 kHz");
    assert_eq!(left.frequency, "-12 kHz");
    assert_ne!(center.time, bottom.time);
    assert_eq!(center.frequency, bottom.frequency);
}

#[test]
fn integer_endpoints_bound_fractional_interior_frequency_badges() {
    let plot = Rect {
        x: 0.,
        y: 0.,
        width: 800.,
        height: 1000.,
    };
    let extents = Extents {
        frequency_unit: argand_core::frequency::FrequencyUnit::MHz,
        frequency_offset: 0.,
        orientation: crate::navigation::orientation::Mode::Horizontal,
        time: crate::navigation::time_ruler::Ruler::CLOCK,
        seconds: (0., 1.),
        hertz: (12_000_000., 13_000_000.),
    };
    let labels = argand_core::testutil::DejaVuSans;
    let widths = measure_badges(
        plot,
        extents,
        [
            Some(axis::TickScheme::new(0.001, 1.)),
            Some(
                axis::TickScheme::new(1000., extents.hertz.1 - extents.hertz.0)
                    .with_frequency_unit(extents.frequency_unit),
            ),
        ],
        &labels,
    );
    let interior = Readout::ruler(
        plot,
        extents,
        [
            Some(axis::TickScheme::new(0.001, 1.)),
            Some(axis::TickScheme::new(1000., 1e6).with_frequency_unit(extents.frequency_unit)),
        ],
        point(px(400.), px(500.)),
        &labels,
    )
    .unwrap();
    assert_eq!(interior.frequency, "12.500");
    assert!(widths[1] >= labels.width(&interior.frequency, LABEL_SIZE).ceil() + 2. * BADGE_PAD);
}

#[test]
fn cursor_and_ticks_share_selected_format_and_vertical_utc_omits_every_date() {
    struct Localized(crate::numbers::Numbers);
    impl LabelMeasure for Localized {
        fn localize(&self, text: &str, kind: AxisKind) -> String {
            self.0.axis_label(text, kind)
        }
        fn width(&self, text: &str, size: f32) -> f32 {
            argand_core::testutil::DejaVuSans.width(text, size)
        }
        fn digit_height(&self, size: f32) -> f32 {
            argand_core::testutil::DejaVuSans.digit_height(size)
        }
    }
    for locale in ["en-US", "ru-RU"] {
        let labels = Localized(crate::numbers::Numbers::new(locale));
        for orientation in [
            crate::navigation::orientation::Mode::Horizontal,
            crate::navigation::orientation::Mode::Vertical,
        ] {
            let extents = Extents {
                orientation,
                frequency_offset: 0.,
                frequency_unit: argand_core::frequency::FrequencyUnit::KHz,
                seconds: (0., 2.),
                hertz: (-24000., 24000.),
                time: crate::navigation::time_ruler::Ruler {
                    start: Some(
                        argand_core::RecordingTime::parse("2026-11-23T23:59:59.900Z").unwrap(),
                    ),
                    mode: crate::navigation::time_ruler::Mode::Clock,
                    view: crate::navigation::View {
                        start: 0,
                        len: 2_000_000,
                    },
                    total: 2_000_000,
                },
            };
            let frame = Frame::measure_view(
                size(px(640.), px(350.)),
                1.5,
                extents,
                &labels,
                Held::default(),
            )
            .unwrap();
            for tick in frame.time.iter().filter(|tick| !tick.label.is_empty()) {
                let fraction = tick.value / 2.;
                let pointer = if orientation.vertical() {
                    point(
                        px(frame.plot.x + frame.plot.width / 2.),
                        px(frame.plot.y + fraction as f32 * frame.plot.height),
                    )
                } else {
                    point(
                        px(frame.plot.x + fraction as f32 * frame.plot.width),
                        px(frame.plot.y + frame.plot.height / 2.),
                    )
                };
                let readout = Readout::ruler(
                    frame.plot,
                    extents,
                    [frame.time_scheme, frame.frequency_scheme],
                    pointer,
                    &labels,
                )
                .unwrap();
                assert_eq!(readout.time, tick.label);
                assert!(!readout.frequency.contains("kHz"));
                if orientation.vertical() {
                    assert!(!readout.time.contains(' '));
                }
            }
            let positions = badge_rects(
                &frame,
                size(px(640.), px(350.)),
                point(px(200.25), px(100.25)),
                [80., 100.],
                &labels,
                1.5,
            );
            assert_eq!(positions[1].width, positions[0].height);
            assert_eq!(positions[1].height, 100.);
            assert!(
                (positions[1].x + positions[1].width / 2. - frame.plot.right() - frame.gutter / 2.)
                    .abs()
                    < 0.001
            );
        }
    }
}

#[test]
fn production_cursor_samples_keep_integer_offsets_beyond_f64_precision() {
    let extents = Extents {
        orientation: crate::navigation::orientation::Mode::Vertical,
        frequency_offset: 0.,
        frequency_unit: argand_core::frequency::FrequencyUnit::Hz,
        seconds: (0., 1.),
        hertz: (-1., 1.),
        time: crate::navigation::time_ruler::Ruler {
            start: None,
            mode: crate::navigation::time_ruler::Mode::Samples,
            view: crate::navigation::View {
                start: (1 << 53) + 1,
                len: 1000,
            },
            total: (1 << 53) + 1001,
        },
    };
    let plot = Rect {
        x: 0.,
        y: 0.,
        width: 500.,
        height: 1000.,
    };
    let readout = Readout::ruler(
        plot,
        extents,
        [
            None,
            Some(axis::TickScheme::new(0.1, 2.).with_frequency_unit(extents.frequency_unit)),
        ],
        point(px(250.), px(1.)),
        &argand_core::testutil::DejaVuSans,
    )
    .unwrap();
    assert_eq!(readout.time, "#9007199254740994");
}

#[test]
fn caption_clamps_keep_badge_rings_clear_and_leaders_bounded() {
    let labels = argand_core::testutil::DejaVuSans;
    for orientation in [
        crate::navigation::orientation::Mode::Horizontal,
        crate::navigation::orientation::Mode::Vertical,
    ] {
        for scale in [1., 1.25, 1.5] {
            let extents = Extents {
                orientation,
                frequency_unit: argand_core::frequency::FrequencyUnit::KHz,
                frequency_offset: 0.,
                hertz: (-24000., 24000.),
                seconds: (0., 2.),
                time: crate::navigation::time_ruler::Ruler {
                    start: Some(
                        argand_core::RecordingTime::parse("2026-11-23T23:59:59.900Z").unwrap(),
                    ),
                    mode: crate::navigation::time_ruler::Mode::Clock,
                    view: crate::navigation::View {
                        start: 0,
                        len: 2_000_000,
                    },
                    total: 2_000_000,
                },
            };
            let panel = size(px(590.), px(260.));
            let frame =
                Frame::measure_view(panel, scale, extents, &labels, Held::default()).unwrap();
            for pointer in [
                point(px(frame.plot.x + 1.), px(1.)),
                point(px(frame.plot.right() - 1.), px(1.)),
                point(px(frame.plot.right() - 1.), px(frame.plot.bottom() - 1.)),
            ] {
                let badges = badge_rects(&frame, panel, pointer, [120., 120.], &labels, scale);
                let hints = frame.unit_hints(&labels);
                let bottom_hint = hints[usize::from(orientation.vertical())].unwrap().bounds;
                let right_hint = hints[usize::from(!orientation.vertical())].unwrap().bounds;
                assert!(badges[0].right() + BADGE_RING + LABEL_PAD <= bottom_hint.x + 0.001);
                assert!(badges[1].y - BADGE_RING >= frame.plot.y - 0.001);
                assert!(badges[1].bottom() + BADGE_RING + LABEL_PAD <= right_hint.y + 0.001);
                let tails = badge_leaders(frame.plot, pointer, badges, scale);
                let x = (f32::from(pointer.x) * scale).floor() / scale;
                let y = (f32::from(pointer.y) * scale).floor() / scale;
                if let Some(tail) = tails[0] {
                    assert_eq!(tail[0], (x, frame.plot.bottom() + 1.));
                }
                if let Some(tail) = tails[1] {
                    assert_eq!(tail[0], (frame.plot.right() + 1., y));
                }
                for (index, points) in tails
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, p)| p.map(|p| (i, p)))
                {
                    assert_bounded_leader(points, [bottom_hint, right_hint][index]);
                }
                if y > badges[1].bottom() {
                    assert!(tails[1].is_some());
                }
                if x > badges[0].right() {
                    assert!(tails[0].is_some());
                }
            }
        }
    }
}

fn assert_bounded_leader(points: [(f32, f32); 3], hint: Rect) {
    for stroke in leader_strokes(points, 3.) {
        // The full painted ring remains within its endpoints plus 1.5px.
        let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
        let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        assert!(stroke.x >= min_x - 1.501 && stroke.right() <= max_x + 1.501);
        assert!(stroke.y >= min_y - 1.501 && stroke.bottom() <= max_y + 1.501);
        assert!(
            stroke.right() <= hint.x
                || stroke.x >= hint.right()
                || stroke.bottom() <= hint.y
                || stroke.y >= hint.bottom()
        );
    }
}
