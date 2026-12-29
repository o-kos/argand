use super::*;

use argand_core::testutil::DejaVuSans;

/// A window-sized panel, in logical pixels.
fn panel(width: f32, height: f32) -> Size<Pixels> {
    size(px(width), px(height))
}

/// The two-sided span of a 24 kHz I/Q capture tuned to 12.579 MHz, half an
/// hour long -- the repository's own fixture.
const HFDL: Extents = Extents {
    frequency_unit: argand_core::frequency::FrequencyUnit::MHz,
    frequency_offset: 0.,
    orientation: crate::navigation::orientation::Mode::Horizontal,
    time: crate::navigation::time_ruler::Ruler::CLOCK,
    seconds: (0.0, 1800.0),
    hertz: (12_567_000.0, 12_591_000.0),
};

/// An unscaled display, which is what every test here but one describes.
const UNSCALED: f32 = 1.0;

fn measure(panel: Size<Pixels>, extents: Extents) -> Frame {
    Frame::measure(panel, UNSCALED, extents, &DejaVuSans, None)
        .expect("a panel this size holds a plot")
}

#[test]
fn both_axes_are_marked_and_every_mark_lands_inside_the_plot() {
    let frame = measure(panel(1200.0, 800.0), HFDL);

    assert!(!frame.time.is_empty(), "half an hour should be marked");
    assert!(!frame.frequency.is_empty(), "24 kHz should be marked");
    for tick in frame.time.iter().chain(&frame.frequency) {
        assert!(
            tick.offset >= 0,
            "{:?} is off the low end of its axis",
            tick
        );
    }
    for tick in &frame.time {
        assert!((tick.offset as f32) < frame.plot.width, "{tick:?}");
    }
    for tick in &frame.frequency {
        assert!((tick.offset as f32) < frame.plot.height, "{tick:?}");
    }
}

#[test]
fn a_real_capture_is_labelled_from_zero_up_and_a_complex_one_either_side() {
    let complex = measure(panel(1200.0, 800.0), HFDL);
    let lowest: f64 = complex
        .frequency
        .first()
        .map_or(f64::NAN, |tick| tick.value);
    assert!(
        lowest < 12_579_000.0,
        "a two-sided spectrum is marked below its centre too, not from {lowest}"
    );

    let real = measure(
        panel(1200.0, 800.0),
        Extents {
            frequency_unit: argand_core::frequency::FrequencyUnit::MHz,
            frequency_offset: 0.,
            orientation: crate::navigation::orientation::Mode::Horizontal,
            time: crate::navigation::time_ruler::Ruler::CLOCK,
            seconds: (0.0, 10.0),
            hertz: (0.0, 12_000.0),
        },
    );
    assert!(
        real.frequency.iter().all(|tick| tick.value >= 0.0),
        "a one-sided spectrum has no negative frequency to mark"
    );
}

#[test]
fn the_plot_lands_on_whole_device_pixels_so_the_picture_is_not_resampled() {
    // A fractional panel on a 1.5x display, which is what a tiled window on a
    // scaled desktop hands over.
    let scale = 1.5;
    let frame = Frame::measure(panel(1237.0, 803.5), scale, HFDL, &DejaVuSans, None)
        .expect("a panel this size holds a plot");

    for (name, edge) in [
        ("left", frame.plot.x),
        ("top", frame.plot.y),
        ("right", frame.plot.x + frame.plot.width),
        ("bottom", frame.plot.y + frame.plot.height),
    ] {
        let device = edge * scale;
        assert!(
            (device - device.round()).abs() < 1e-3,
            "the {name} edge is at device pixel {device}"
        );
    }
}

#[test]
fn time_labels_follow_ticks_without_overlapping_or_entering_the_right_gutter() {
    for width in [100.0, 180.0, 640.0, 1200.0] {
        for seconds in [(0.0, 30.456), (590.0, 650.0), (0.0, 4350.0)] {
            let frame = measure(panel(width, 400.0), Extents { seconds, ..HFDL });
            assert_time_labels_fit(&frame);
            assert!(width < 180.0 || !frame.time.is_empty());
            if width >= 180.0 && seconds.0 == 0.0 {
                assert_eq!(
                    frame.time[0].offset, 0,
                    "the first label needs no left gutter"
                );
            }
        }
    }
}

fn assert_time_labels_fit(frame: &Frame) {
    let visible: Vec<_> = frame
        .time
        .iter()
        .filter(|tick| !tick.label.is_empty())
        .collect();
    for tick in &visible {
        let start = frame.plot.x + tick.offset as f32 + 0.5
            - DejaVuSans.width(&tick.label, LABEL_SIZE) / 2.;
        let end = start + DejaVuSans.width(&tick.label, LABEL_SIZE);
        assert!(start >= frame.plot.x);
        assert!(end <= frame.plot.right(), "{tick:?}");
    }
    for pair in visible.windows(2) {
        let clear = (pair[1].offset - pair[0].offset) as f32
            - (DejaVuSans.width(&pair[0].label, LABEL_SIZE)
                + DejaVuSans.width(&pair[1].label, LABEL_SIZE))
                / 2.;
        assert!(clear >= DejaVuSans.width("00", LABEL_SIZE));
    }
}

struct WideDigits;

impl LabelMeasure for WideDigits {
    fn width(&self, text: &str, size: f32) -> f32 {
        DejaVuSans.width(text, size) * 1.04
    }

    fn digit_height(&self, size: f32) -> f32 {
        DejaVuSans.digit_height(size)
    }
}

#[test]
fn fractional_dpi_keeps_complete_frequency_labels_inside_the_panel() {
    let extents = Extents {
        frequency_unit: argand_core::frequency::FrequencyUnit::MHz,
        frequency_offset: 0.,
        orientation: crate::navigation::orientation::Mode::Horizontal,
        time: crate::navigation::time_ruler::Ruler::CLOCK,
        seconds: (0.0, 30.0),
        hertz: (5_000_001.0, 5_000_004.0),
    };
    // Slightly wider figures leave little slack below the next whole pixel.
    for (width, scale) in [(640.0, 1.25), (640.0, 1.5), (619.4, 1.75), (300.2, 2.0)] {
        let frame = Frame::measure(panel(width, 400.0), scale, extents, &WideDigits, None)
            .expect("the panel holds a plot");
        assert!(!frame.frequency.is_empty());
        for tick in &frame.frequency {
            let end = frame.plot.right() + LABEL_PAD + LINE_HEIGHT;
            assert!(
                end <= width,
                "{} ends at {end} beyond {width}px at {scale}x",
                tick.label
            );
        }
    }
}

#[test]
fn unit_resolution_uses_canonical_seconds_hertz_and_device_pixels() {
    use crate::navigation::time_ruler::Mode;
    let mut extents = HFDL;
    extents.seconds = (10., 12.);
    extents.hertz = (-12_000., 12_000.);
    extents.frequency_unit = argand_core::frequency::FrequencyUnit::KHz;
    extents.time.view = crate::navigation::View {
        start: 10_000,
        len: 48_000,
    };
    for mode in [Mode::Clock, Mode::Seconds, Mode::Samples] {
        extents.time.mode = mode;
        let frame = Frame::measure(panel(800., 600.), 2., extents, &DejaVuSans, None).unwrap();
        let [time, frequency] = frame.unit_hints(&DejaVuSans).map(Option::unwrap);
        let span = 2.;
        assert!((time.per_pixel * f64::from((frame.plot.width * 2.).round()) - span).abs() < 1e-8);
        assert!(
            (frequency.per_pixel * f64::from((frame.plot.height * 2.).round()) - 24_000.).abs()
                < 1e-8
        );
        assert_eq!(frequency.units, "Hz");
        assert_eq!(time.units, "s");
        assert_eq!(frequency.bounds.bottom(), frame.plot.bottom() - OUTER_PAD);
        assert_eq!(
            frequency.bounds.height,
            frame.contexts()[1].width(&DejaVuSans)
        );
        assert_eq!(frame.plot.y, 0.);
        let tiny = UnitHint {
            per_pixel: 1e-12,
            ..time
        };
        assert!(tiny.resolution().contains("0.001 ns/pixel"));
    }
}

#[test]
fn vertical_rulers_fit_labels_and_report_resolution_on_the_corresponding_axis() {
    use crate::navigation::orientation::Mode;
    for mode in [
        crate::navigation::time_ruler::Mode::Clock,
        crate::navigation::time_ruler::Mode::Seconds,
        crate::navigation::time_ruler::Mode::Samples,
    ] {
        for scale in [1., 1.25, 2.] {
            let extents = Extents {
                frequency_unit: argand_core::frequency::FrequencyUnit::MHz,
                orientation: Mode::Vertical,
                time: crate::navigation::time_ruler::Ruler {
                    start: None,
                    mode,
                    view: crate::navigation::View {
                        start: 0,
                        len: 94_080,
                    },
                    total: 94_080,
                },
                ..HFDL
            };
            let frame =
                Frame::measure(panel(800., 600.), scale, extents, &DejaVuSans, None).unwrap();
            assert_eq!(frame.plot.x, 0.);
            assert_eq!(frame.plot.y, 0., "vertical spectrum meets the panel top");
            for placement in frame.text_placements(&DejaVuSans) {
                if placement.rotated {
                    assert!(placement.x - LINE_HEIGHT / 2. >= frame.plot.right());
                    assert!(placement.x + LINE_HEIGHT / 2. <= 800.);
                }
            }
            for tick in frame.frequency.iter().filter(|tick| !tick.label.is_empty()) {
                let start =
                    tick.offset as f32 + 0.5 - DejaVuSans.width(&tick.label, LABEL_SIZE) / 2.;
                assert!(start + DejaVuSans.width(&tick.label, LABEL_SIZE) <= frame.plot.width);
            }
            let hints = frame.unit_hints(&DejaVuSans);
            assert_eq!(
                hints[0].unwrap().per_pixel,
                (extents.seconds.1 - extents.seconds.0)
                    / (frame.plot.height * scale).round() as f64
            );
            assert_eq!(
                hints[1].unwrap().per_pixel,
                (extents.hertz.1 - extents.hertz.0) / (frame.plot.width * scale).round() as f64
            );
            let time_unit = hints[0].unwrap().bounds;
            let frequency_unit = hints[1].unwrap().bounds;
            assert_eq!(time_unit.bottom(), frame.plot.bottom() - OUTER_PAD);
            assert!(time_unit.x >= frame.plot.right());
            assert!(frequency_unit.x + frequency_unit.width <= frame.plot.right());
            let unit_ink = frequency_unit.y + frequency_unit.height / 2.
                - DejaVuSans.digit_height(LABEL_SIZE) / 2.;
            assert!(unit_ink > frame.plot.bottom() + TICK_LEN);
            assert!(frequency_unit.x + frequency_unit.width <= 800.);
            assert_vertical_time_clearance(&frame);
        }
    }
}

#[test]
fn resolution_adapts_physical_units_independently_and_localizes() {
    let hint = measure(panel(800., 600.), HFDL).unit_hints(&DejaVuSans)[1].unwrap();
    for (units, value, expected) in [
        ("Hz", 34.234, "34.234 Hz"),
        ("Hz", 1234., "1.234 kHz"),
        ("Hz", 2e6, "2 MHz"),
        ("Hz", 3e9, "3 GHz"),
        ("Hz", 0., "0 Hz"),
        ("s", 0.123, "123 ms"),
        ("s", 0.002646, "3 ms"),
        ("s", 0.123456, "123 ms"),
        ("s", 34.23456, "34.235 s"),
        ("s", 0.0009999, "999.9 µs"),
        ("s", 34.234, "34.234 s"),
        ("s", 0.000034234, "34.234 µs"),
        ("s", 0.000000123, "123 ns"),
    ] {
        let hint = UnitHint {
            per_pixel: value,
            units,
            ..hint
        };
        assert_eq!(
            hint.resolution_with(&crate::numbers::Numbers::new("en-US")),
            format!("Resolution: {expected}/pixel")
        );
        assert_eq!(
            hint.resolution_with(&crate::numbers::Numbers::new("ru-RU")),
            format!("Resolution: {}/pixel", expected.replace('.', ","))
        );
    }
    assert!(
        UnitHint {
            per_pixel: 1e-15,
            units: "s",
            ..hint
        }
        .resolution()
        .contains("e-")
    );
    for unit in [FrequencyUnit::Hz, FrequencyUnit::KHz, FrequencyUnit::MHz] {
        let extents = Extents {
            frequency_unit: unit,
            ..HFDL
        };
        let frame = measure(panel(800., 600.), extents);
        let hint = frame.unit_hints(&DejaVuSans)[1].unwrap();
        assert!(
            (hint.per_pixel * frame.plot.height as f64 - (HFDL.hertz.1 - HFDL.hertz.0)).abs()
                < 1e-8
        );
    }
}

#[test]
fn caption_context_keeps_recording_origin_and_actual_reference_when_view_changes() {
    use crate::navigation::orientation::Mode;
    let start = argand_core::RecordingTime::parse("2026-11-23T23:59:59.900Z").unwrap();
    let numbers = crate::numbers::Numbers::new("ru-RU");
    for orientation in [Mode::Horizontal, Mode::Vertical] {
        for seconds in [(0., 2.), (100., 100.01)] {
            let extents = Extents {
                orientation,
                seconds,
                time: crate::navigation::time_ruler::Ruler {
                    start: Some(start),
                    ..HFDL.time
                },
                ..HFDL
            };
            let frame = measure(panel(640., 400.), extents);
            let hints = frame.unit_hints(&DejaVuSans);
            let time = hints[0].unwrap();
            assert_eq!(time.text, "Recording start, UTC");
            assert_eq!(
                time.context_with(&numbers).unwrap(),
                "2026-11-23 23:59:59,900"
            );
            let frequency = hints[1].unwrap();
            assert_eq!(frequency.text, "Reference frequency");
            for reference in [0., 12_579_001.] {
                let frequency = UnitHint {
                    reference: Some((reference, FrequencyUnit::KHz)),
                    ..frequency
                };
                let expected = numbers.text(
                    &FrequencyFormat::value(FrequencyUnit::KHz, reference).with_unit(reference),
                );
                assert_eq!(frequency.context_with(&numbers).unwrap(), expected);
                assert_eq!(
                    frequency.resolution_with(&numbers),
                    hints[1].unwrap().resolution_with(&numbers)
                );
            }
        }
    }
}

fn assert_vertical_time_clearance(frame: &Frame) {
    let caption = frame.caption_bounds(0, &DejaVuSans);
    let mut previous_end = None;
    for tick in frame.time.iter().filter(|tick| !tick.label.is_empty()) {
        let half_ink = DejaVuSans.width(&tick.label, LABEL_SIZE) / 2.;
        let center = tick.offset as f32 + 0.5;
        assert!(center - half_ink >= OUTER_PAD - 0.5);
        assert!(center + half_ink <= caption.y - LABEL_PAD + 0.5);
        if let Some(previous) = previous_end {
            assert!(center - half_ink - previous >= DejaVuSans.width("00", LABEL_SIZE));
        }
        previous_end = Some(center + half_ink);
    }
}

#[test]
fn utc_rulers_keep_concise_ticks_date_context_and_readable_gutters() {
    let start = argand_core::RecordingTime::parse("2026-11-23T23:59:59.900Z").unwrap();
    for orientation in [
        crate::navigation::orientation::Mode::Horizontal,
        crate::navigation::orientation::Mode::Vertical,
    ] {
        let extents = Extents {
            orientation,
            time: crate::navigation::time_ruler::Ruler {
                start: Some(start),
                view: crate::navigation::View {
                    start: 0,
                    len: 2000,
                },
                total: 2000,
                mode: crate::navigation::time_ruler::Mode::Samples,
            },
            seconds: (0., 2.),
            ..HFDL
        };
        let frame = measure(panel(800., 600.), extents);
        assert_eq!(
            frame.time_date.as_deref(),
            (!orientation.vertical()).then_some("2026-11-23")
        );
        assert_eq!(frame.time_caption, "UTC");
        assert!(frame.gutter < 220.);
        assert!(frame.time.iter().all(|tick| !tick.label.contains("2026-")));
        assert!(frame.time.iter().all(|tick| !tick.label.contains('Z')));
        assert_eq!(
            frame.time.iter().any(|tick| tick.label.contains("11-24")),
            !orientation.vertical()
        );
        assert_eq!(
            frame.unit_hints(&DejaVuSans)[0]
                .unwrap()
                .context()
                .as_deref(),
            Some("2026-11-23 23:59:59.900")
        );
    }
}

#[test]
fn gui_time_ticks_stop_at_milliseconds_in_both_orientations() {
    for orientation in [
        crate::navigation::orientation::Mode::Horizontal,
        crate::navigation::orientation::Mode::Vertical,
    ] {
        for mode in [
            crate::navigation::time_ruler::Mode::Clock,
            crate::navigation::time_ruler::Mode::Seconds,
        ] {
            for start in [
                None,
                argand_core::RecordingTime::parse("2026-11-23T23:59:59.999Z"),
            ] {
                let extents = Extents {
                    orientation,
                    seconds: (0., 0.002),
                    time: crate::navigation::time_ruler::Ruler {
                        mode,
                        start,
                        ..HFDL.time
                    },
                    ..HFDL
                };
                let frame = measure(panel(1200., 800.), extents);
                assert_millisecond_ticks(&frame);
            }
        }
    }
}

fn assert_millisecond_ticks(frame: &Frame) {
    let mut labels = std::collections::HashSet::new();
    for tick in &frame.time {
        assert!((tick.value * 1000. - (tick.value * 1000.).round()).abs() < 1e-8);
        if tick.label.is_empty() {
            continue;
        }
        assert!(
            labels.insert(tick.label.clone()),
            "duplicate {}",
            tick.label
        );
        let fraction = tick
            .label
            .split_once('.')
            .map_or("", |(_, tail)| tail.trim_end_matches(" s"));
        assert!(fraction.len() <= 3, "{}", tick.label);
    }
}

#[test]
fn horizontal_utc_date_reserves_label_ink_at_the_right_and_restores_left_ticks() {
    for stamp in ["2026-11-23T12:00:00.000Z", "2026-11-23T23:59:59.900Z"] {
        for width in [180., 640., 1280.] {
            let frame = measure(
                panel(width, 600.),
                Extents {
                    time: crate::navigation::time_ruler::Ruler {
                        start: Some(argand_core::RecordingTime::parse(stamp).unwrap()),
                        view: crate::navigation::View {
                            start: 0,
                            len: 2000,
                        },
                        total: 2000,
                        mode: crate::navigation::time_ruler::Mode::Clock,
                    },
                    seconds: (0., 2.),
                    ..HFDL
                },
            );
            let date = frame.time_date.as_ref().unwrap();
            let date_left = frame.plot.right() - OUTER_PAD - frame.contexts()[0].width(&DejaVuSans);
            assert_eq!(date, "2026-11-23");
            assert_eq!(frame.time.first().unwrap().offset, 0);
            for tick in frame.time.iter().filter(|tick| !tick.label.is_empty()) {
                let end = frame.plot.x
                    + tick.offset as f32
                    + 0.5
                    + DejaVuSans.width(&tick.label, LABEL_SIZE) / 2.;
                assert!(end + LABEL_PAD <= date_left, "{tick:?}");
            }
            if width >= 640. {
                assert!(
                    frame.time[0].label.is_empty(),
                    "edge mark remains without a clipped label"
                );
                assert!(frame.time.iter().any(|tick| tick.label.is_empty()));
            }
        }
    }
}

#[test]
fn rotated_context_and_labels_share_along_axis_space_without_widening_the_gutter() {
    let start = argand_core::RecordingTime::parse("2026-11-23T23:59:59.900Z").unwrap();
    for scale in [1., 1.25, 1.5, 2.] {
        let extents = Extents {
            orientation: crate::navigation::orientation::Mode::Vertical,
            seconds: (0., 2.),
            time: crate::navigation::time_ruler::Ruler {
                start: Some(start),
                mode: crate::navigation::time_ruler::Mode::Clock,
                view: crate::navigation::View {
                    start: 0,
                    len: 2_000_000,
                },
                total: 2_000_000,
            },
            ..HFDL
        };
        let frame = Frame::measure(panel(590., 260.), scale, extents, &DejaVuSans, None).unwrap();
        assert_vertical_time_clearance(&frame);
        assert!(
            frame.time.iter().any(|tick| !tick.label.is_empty()),
            "minimum panel still labels UTC"
        );
        let placements = frame.text_placements(&DejaVuSans);
        assert!(!placements.iter().any(|p| p.text.contains("2026-")));
        let unit = placements.iter().find(|p| p.text == "UTC").unwrap();
        assert!(unit.rotated);
        assert!(unit.x + LINE_HEIGHT / 2. <= 590.);
        let relative = Frame::measure(
            panel(590., 260.),
            scale,
            Extents {
                time: crate::navigation::time_ruler::Ruler {
                    start: None,
                    ..extents.time
                },
                ..extents
            },
            &DejaVuSans,
            None,
        )
        .unwrap();
        assert_eq!(
            frame.gutter, relative.gutter,
            "date is along-axis context, not a horizontal gutter floor"
        );
    }
}

#[test]
fn ruler_bands_ink_centers_and_caption_regions_are_orientation_symmetric() {
    let start = argand_core::RecordingTime::parse("2026-11-23T23:59:59.900Z").unwrap();
    for scale in [1., 1.25, 1.5, 2.] {
        for orientation in [
            crate::navigation::orientation::Mode::Horizontal,
            crate::navigation::orientation::Mode::Vertical,
        ] {
            let frame = Frame::measure(
                panel(640., 350.),
                scale,
                Extents {
                    orientation,
                    seconds: (0., 2.),
                    time: crate::navigation::time_ruler::Ruler {
                        start: Some(start),
                        ..HFDL.time
                    },
                    ..HFDL
                },
                &DejaVuSans,
                None,
            )
            .unwrap();
            assert!(
                ((640. - frame.plot.right()) - (350. - frame.plot.bottom())).abs() <= 1. / scale
            );
            for placed in frame.text_placements(&DejaVuSans) {
                if placed.rotated {
                    assert!((placed.x - frame.plot.right() - frame.gutter / 2.).abs() < 1e-4);
                } else {
                    assert!((placed.y - frame.time_row).abs() < 1e-4);
                }
            }
            for hint in frame.unit_hints(&DejaVuSans).into_iter().flatten() {
                assert!(
                    hint.bounds.x >= frame.plot.right() || hint.bounds.y >= frame.plot.bottom()
                );
                assert!(hint.bounds.right() <= 640. && hint.bounds.bottom() <= 350.);
            }
            if !orientation.vertical() {
                let placements = frame.text_placements(&DejaVuSans);
                let date = placements.iter().find(|p| p.text == "2026-11-23").unwrap();
                let unit = placements.iter().find(|p| p.text == "UTC").unwrap();
                assert!(
                    (unit.x - date.x - DejaVuSans.width(date.text, LABEL_SIZE) - LABEL_PAD).abs()
                        < 1e-4
                );
                assert!(unit.x + DejaVuSans.width(unit.text, LABEL_SIZE) <= frame.plot.right());
            }
        }
    }
}

#[test]
fn common_frequency_unit_stabilizes_after_first_layout_near_precision_thresholds() {
    use crate::navigation::orientation::Mode;
    use argand_core::frequency::FrequencyUnit;
    for orientation in [Mode::Horizontal, Mode::Vertical] {
        for span in [499_999., 500_000., 500_001., 599., 600., 601., 24_000.] {
            let mut extents = Extents {
                orientation,
                hertz: (-span / 2., span / 2.),
                frequency_offset: 12_590_000.,
                frequency_unit: FrequencyUnit::MHz,
                ..HFDL
            };
            let mut previous = None;
            for pass in 0..4 {
                let frame =
                    Frame::measure(panel(800., 600.), 1., extents, &DejaVuSans, None).unwrap();
                let pixels = if orientation.vertical() {
                    frame.plot.width
                } else {
                    frame.plot.height
                };
                let unit = FrequencyUnit::coordinates(
                    12_590_000. - span / 2.,
                    12_590_000. + span / 2.,
                    span / f64::from(pixels.round()),
                );
                if pass >= 2 {
                    assert_eq!(Some(unit), previous, "{orientation:?}, span {span}");
                }
                previous = Some(unit);
                extents.frequency_unit = unit;
            }
        }
    }
}

#[gpui_kit::test]
fn bottom_tick_paint_origins_center_actual_shaped_lines(cx: &mut gpui_kit::TestAppContext) {
    let _cleanup = crate::test_context::cleanup(cx);
    let cx = cx.add_empty_window();
    cx.update(|window, _cx| {
        let labels = Labels::new(window);
        for orientation in [
            crate::navigation::orientation::Mode::Horizontal,
            crate::navigation::orientation::Mode::Vertical,
        ] {
            let mut frame = measure(
                panel(1280., 700.),
                Extents {
                    orientation,
                    ..HFDL
                },
            );
            let ticks = if orientation.vertical() {
                &mut frame.frequency
            } else {
                &mut frame.time
            };
            *ticks = ["0", "-125.50", "123456", "11-24 00:00:00,100"]
                .into_iter()
                .enumerate()
                .map(|(index, label)| Tick {
                    value: index as f64,
                    offset: 150 + index as i64 * 250,
                    label: label.into(),
                })
                .collect();
            for placed in frame
                .text_placements(&labels)
                .into_iter()
                .filter(|p| p.centered && !p.rotated)
            {
                let shaped = labels.shape(placed.text, gpui_kit::rgb(0).into());
                assert!(shaped.width > px(0.));
                let origin = placed.paint_origin(&labels, &shaped);
                assert_eq!(origin.x + shaped.width / 2., px(placed.x));
                assert_eq!(
                    placed.x,
                    frame.plot.x
                        + 150.
                        + ["0", "-125.50", "123456", "11-24 00:00:00,100"]
                            .iter()
                            .position(|label| *label == placed.text)
                            .unwrap() as f32
                            * 250.
                        + 0.5
                );
            }
            for placed in frame
                .text_placements(&labels)
                .into_iter()
                .filter(|p| !p.centered && !p.rotated)
            {
                let shaped = labels.shape(placed.text, gpui_kit::rgb(0).into());
                assert_eq!(placed.paint_origin(&labels, &shaped).x, px(placed.x));
            }
        }
    });
}

#[test]
fn right_unit_paint_hint_and_tick_clearance_share_the_bottom_interval() {
    use crate::navigation::orientation::Mode;
    use argand_core::frequency::FrequencyUnit;
    for orientation in [Mode::Horizontal, Mode::Vertical] {
        for scale in [1., 1.25, 1.5, 2.] {
            for unit in [
                FrequencyUnit::Hz,
                FrequencyUnit::KHz,
                FrequencyUnit::MHz,
                FrequencyUnit::GHz,
            ] {
                let frame = Frame::measure(
                    panel(640., 350.),
                    scale,
                    Extents {
                        orientation,
                        frequency_unit: unit,
                        time: crate::navigation::time_ruler::Ruler {
                            start: Some(
                                argand_core::RecordingTime::parse("2026-11-23T23:59:59.900Z")
                                    .unwrap(),
                            ),
                            ..HFDL.time
                        },
                        ..HFDL
                    },
                    &DejaVuSans,
                    None,
                )
                .unwrap();
                let index = usize::from(!orientation.vertical());
                let hint = frame.unit_hints(&DejaVuSans)[index].unwrap().bounds;
                assert_eq!(hint.bottom() + OUTER_PAD, frame.plot.bottom());
                assert!(hint.x >= frame.plot.right());
                assert!(frame.contexts()[index].date.is_none());
                let placed = frame.text_placements(&DejaVuSans);
                let unit = placed.iter().find(|p| p.rotated && !p.centered).unwrap();
                assert_eq!(unit.y, hint.y + hint.height / 2.);
                assert_eq!(unit.x, hint.x + hint.width / 2.);
                for tick in placed.iter().filter(|p| p.rotated && p.centered) {
                    let half = DejaVuSans.width(tick.text, LABEL_SIZE) / 2.;
                    assert!(tick.y - half >= OUTER_PAD - 0.5);
                    assert!(tick.y + half + LABEL_PAD <= hint.y + 0.5);
                }
            }
        }
    }
}

#[test]
fn minor_ticks_run_full_ruler_without_intersecting_captions_or_corner_control() {
    use crate::navigation::orientation::Mode;
    use std::collections::HashSet;

    let utc = argand_core::RecordingTime::parse("2026-11-30T23:59:50Z").unwrap();
    let panel_size = panel(1280., 800.);
    for orientation in [Mode::Horizontal, Mode::Vertical] {
        for scale in [1., 1.25, 1.5, 2.] {
            let frame = Frame::measure(
                panel_size,
                scale,
                Extents {
                    orientation,
                    time: crate::navigation::time_ruler::Ruler {
                        start: Some(utc),
                        ..HFDL.time
                    },
                    ..HFDL
                },
                &DejaVuSans,
                None,
            )
            .unwrap();
            assert!(
                !frame.time_minor.is_empty(),
                "{orientation:?} scale {scale}"
            );
            assert!(
                !frame.frequency_minor.is_empty(),
                "{orientation:?} scale {scale}"
            );

            // No minor mark duplicates a major offset.
            let time_majors: HashSet<i64> = frame.time.iter().map(|t| t.offset).collect();
            for minor in &frame.time_minor {
                assert!(!time_majors.contains(&minor.offset));
            }
            let freq_majors: HashSet<i64> = frame.frequency.iter().map(|t| t.offset).collect();
            for minor in &frame.frequency_minor {
                assert!(!freq_majors.contains(&minor.offset));
            }

            // Continuity: every interior major interval carries the same number of minors.
            for (majors, minors) in [
                (&frame.time, &frame.time_minor),
                (&frame.frequency, &frame.frequency_minor),
            ] {
                let counts: Vec<usize> = majors
                    .windows(2)
                    .map(|pair| {
                        minors
                            .iter()
                            .filter(|m| m.offset > pair[0].offset && m.offset < pair[1].offset)
                            .count()
                    })
                    .collect();
                assert!(
                    counts
                        .first()
                        .is_some_and(|&c| c > 0 && counts.iter().all(|&n| n == c)),
                    "non-uniform minor counts across major intervals: {counts:?}"
                );
            }

            assert_ticks_avoid_caption_and_corner(&frame, panel_size, scale);
        }
    }
}

fn assert_ticks_avoid_caption_and_corner(frame: &Frame, panel_size: Size<Pixels>, scale: f32) {
    // Mirror GPUI's half-toward-zero device-pixel edge snapping (window origin is not modelled).
    let round_half_toward_zero = |v: f32| -> i64 {
        if v.fract().abs() == 0.5 {
            v.trunc() as i64
        } else {
            v.round() as i64
        }
    };
    let snap = |r: Rect| -> (i64, i64, i64, i64) {
        (
            round_half_toward_zero(r.x * scale),
            round_half_toward_zero(r.y * scale),
            round_half_toward_zero((r.x + r.width) * scale),
            round_half_toward_zero((r.y + r.height) * scale),
        )
    };
    // Treat touching edges as an intersection so ticks must keep strict clearance.
    let intersects = |a: (i64, i64, i64, i64), b: (i64, i64, i64, i64)| -> bool {
        a.0 <= b.2 && a.2 >= b.0 && a.1 <= b.3 && a.3 >= b.1
    };

    let bottom_index = usize::from(frame.orientation.vertical());
    let right_index = 1 - bottom_index;
    let bottom_caption = snap(frame.caption_bounds(bottom_index, &DejaVuSans));
    let right_caption = snap(frame.caption_bounds(right_index, &DejaVuSans));
    let corner_w = f32::from(panel_size.width) - frame.plot.right();
    let corner_h = f32::from(panel_size.height) - frame.plot.bottom();
    let corner_control = snap(Rect {
        x: frame.plot.right() + (corner_w - 24.0) / 2.0,
        y: frame.plot.bottom() + (corner_h - 24.0) / 2.0,
        width: 24.0,
        height: 24.0,
    });

    let (bottom_majors, bottom_minors, right_majors, right_minors, increasing_down) =
        if frame.orientation.vertical() {
            (
                &frame.frequency,
                &frame.frequency_minor,
                &frame.time,
                &frame.time_minor,
                true,
            )
        } else {
            (
                &frame.time,
                &frame.time_minor,
                &frame.frequency,
                &frame.frequency_minor,
                false,
            )
        };

    for minor in bottom_minors {
        let tick = snap(Rect {
            x: frame.plot.x + minor.offset as f32,
            y: frame.plot.bottom(),
            width: 1.0,
            height: MINOR_TICK_LEN,
        });
        assert!(!intersects(tick, bottom_caption));
        assert!(!intersects(tick, corner_control));
    }
    for major in bottom_majors {
        let tick = snap(Rect {
            x: frame.plot.x + major.offset as f32,
            y: frame.plot.bottom(),
            width: 1.0,
            height: TICK_LEN,
        });
        assert!(!intersects(tick, bottom_caption));
    }
    for minor in right_minors {
        let y = if increasing_down {
            frame.plot.y + minor.offset as f32
        } else {
            frame.plot.bottom() - minor.offset as f32
        };
        let tick = snap(Rect {
            x: frame.plot.right(),
            y,
            width: MINOR_TICK_LEN,
            height: 1.0,
        });
        assert!(!intersects(tick, right_caption));
        assert!(!intersects(tick, corner_control));
    }
    for major in right_majors {
        let y = if increasing_down {
            frame.plot.y + major.offset as f32
        } else {
            frame.plot.bottom() - major.offset as f32
        };
        let tick = snap(Rect {
            x: frame.plot.right(),
            y,
            width: TICK_LEN,
            height: 1.0,
        });
        assert!(!intersects(tick, right_caption));
    }
}

#[test]
fn minor_ticks_continue_past_last_labelled_major_beside_caption() {
    use crate::navigation::orientation::Mode;
    use argand_core::frequency::FrequencyUnit;

    // Owner's view: frequency 0.6..1.0 kHz with majors at 0.6, 0.7, 0.8, 0.9 and kHz caption after 0.9.
    for orientation in [Mode::Horizontal, Mode::Vertical] {
        let frame = Frame::measure_view(
            panel(360., 320.),
            1.0,
            Extents {
                orientation,
                frequency_unit: FrequencyUnit::KHz,
                hertz: (600.0, 1000.0),
                ..HFDL
            },
            &DejaVuSans,
            Held {
                frequency: Some(axis::TickScheme::new(100.0, 400.0)),
                ..Default::default()
            },
        )
        .unwrap();
        let after_900: Vec<f64> = frame
            .frequency_minor
            .iter()
            .map(|m| m.value)
            .filter(|&v| v > 900.0 && v < 1000.0)
            .collect();
        assert_eq!(
            after_900,
            vec![920.0, 940.0, 960.0, 980.0],
            "{orientation:?}: expected full minor set past 0.9 kHz beside kHz caption"
        );
        // In horizontal orientation the right frequency ruler increases upwards, so the
        // bottom-right kHz caption sits beside the 0.6..0.7 kHz tail.
        if !orientation.vertical() {
            let below_700: Vec<f64> = frame
                .frequency_minor
                .iter()
                .map(|m| m.value)
                .filter(|&v| v > 600.0 && v < 700.0)
                .collect();
            assert_eq!(
                below_700,
                vec![620.0, 640.0, 660.0, 680.0],
                "Horizontal: expected full frequency tail beside right kHz caption"
            );
        }
    }

    // Vertical right time ruler: tail past the last labelled major beside the bottom-right UTC caption.
    let utc = argand_core::RecordingTime::parse("2026-12-01T12:15:00Z").unwrap();
    let vertical_utc = Frame::measure_view(
        panel(360., 320.),
        1.0,
        Extents {
            orientation: Mode::Vertical,
            seconds: (0.0, 4.0),
            time: crate::navigation::time_ruler::Ruler {
                start: Some(utc),
                ..HFDL.time
            },
            ..HFDL
        },
        &DejaVuSans,
        Held {
            time: Some(axis::TickScheme::new(1.0, 4.0)),
            ..Default::default()
        },
    )
    .unwrap();
    let after_3s: Vec<f64> = vertical_utc
        .time_minor
        .iter()
        .map(|m| m.value)
        .filter(|&v| v > 3.0 && v < 4.0)
        .collect();
    let expected_after_3s = [3.2, 3.4, 3.6, 3.8];
    assert_eq!(
        after_3s.len(),
        expected_after_3s.len(),
        "Vertical: expected full time tail beside right UTC caption, got {after_3s:?}"
    );
    for (got, expected) in after_3s.iter().zip(expected_after_3s) {
        assert!(
            (got - expected).abs() < 1e-12,
            "Vertical: expected {expected}, got {got}"
        );
    }
}

#[test]
fn drop_major_collisions_removes_coinciding_minor_offsets_at_high_magnitude() {
    let min = 2_f64.powi(47);
    let max = min + 0.5;
    let axis = Axis {
        length: 501,
        min,
        max,
        lead: 0,
        trail: 0,
    };
    let scheme = axis::TickScheme::new(0.1, 0.5);
    let labels = LabelMetrics::new(&DejaVuSans, LABEL_SIZE, LabelRun::Across).keep_edge_marks();
    let majors = axis::tick_layout_in(AxisKind::Frequency, axis, &labels, Some(scheme), None).ticks;
    let minors = axis::minor_ticks(AxisKind::Frequency, axis, scheme);
    // Reviewer's case: both a major and a minor round to offset 94 at 2^47.
    assert!(majors.iter().any(|t| t.offset == 94));
    assert!(minors.iter().any(|m| m.offset == 94));

    let deduplicated = drop_major_collisions(minors, &majors);
    assert!(deduplicated.iter().all(|m| m.offset != 94));
    for minor in &deduplicated {
        assert!(majors.iter().all(|t| t.offset != minor.offset));
    }
}

#[gpui_kit::test]
fn frame_cache_reuses_measured_frames_and_shaped_labels_until_inputs_change(
    cx: &mut gpui_kit::TestAppContext,
) {
    let _cleanup = crate::test_context::cleanup(cx);
    let cache = FrameCache::default();
    let cx = cx.add_empty_window();
    cx.update(|window, _| {
        let labels = Labels::cached(window, &cache);
        let color = gpui_kit::rgb(0xcccccc).into();
        let first = cache
            .measure_view(panel(800., 500.), 1.0, HFDL, &labels, Held::default())
            .expect("panel holds plot");
        let first_shaped = cache.shaped_labels(&first, &labels, color);

        // Identical frame inputs (e.g. pointer/Alt motion) reuse Rc<Frame> and Rc<ShapedAxisLabels>.
        let labels_again = Labels::cached(window, &cache);
        let second = cache
            .measure_view(panel(800., 500.), 1.0, HFDL, &labels_again, Held::default())
            .expect("panel holds plot");
        let second_shaped = cache.shaped_labels(&second, &labels_again, color);
        assert!(std::rc::Rc::ptr_eq(&first, &second));
        assert!(std::rc::Rc::ptr_eq(&first_shaped, &second_shaped));

        // Changing label color keeps the measured frame but reshapes labels.
        let other_color = gpui_kit::rgb(0x222222).into();
        let recolored = cache.shaped_labels(&second, &labels_again, other_color);
        assert!(!std::rc::Rc::ptr_eq(&second_shaped, &recolored));

        // Changing panel size invalidates both the measured frame and shaped labels.
        let resized = cache
            .measure_view(panel(840., 500.), 1.0, HFDL, &labels_again, Held::default())
            .expect("panel holds plot");
        let resized_shaped = cache.shaped_labels(&resized, &labels_again, other_color);
        assert!(!std::rc::Rc::ptr_eq(&first, &resized));
        assert!(!std::rc::Rc::ptr_eq(&recolored, &resized_shaped));
    });
}
