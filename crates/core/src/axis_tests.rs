use super::*;
use crate::testutil::DejaVuSans;

/// The size the plot labels its axes at.
const SIZE: f32 = 13.0;

fn across(text: &DejaVuSans) -> LabelMetrics<'_> {
    LabelMetrics::new(text, SIZE, LabelRun::Across)
}

fn down(text: &DejaVuSans) -> LabelMetrics<'_> {
    LabelMetrics::new(text, SIZE, LabelRun::Down)
}

/// An axis with room to spare at both ends: most of these tests are about the
/// step that was chosen, not about the edge of the canvas.
fn axis(length: i64, min: f64, max: f64) -> Axis {
    Axis {
        length,
        min,
        max,
        lead: 200,
        trail: 200,
    }
}

fn assert_no_overlap(marks: &[Tick], labels: &LabelMetrics<'_>, what: &str) {
    assert!(!marks.is_empty(), "{what}: no ticks at all");
    for pair in marks.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let clear = (b.offset - a.offset) as f64
            - (labels.extent(&a.label) + labels.extent(&b.label)) / 2.0;
        assert!(
            clear >= labels.gap(),
            "{what}: {:?} and {:?} leave {clear:.1}px, under the {:.1}px minimum",
            a.label,
            b.label,
            labels.gap()
        );
    }
}

#[test]
fn labels_that_would_leave_the_canvas_are_dropped_with_their_grid_lines() {
    let text = DejaVuSans;
    let labels = across(&text);
    // Nothing to overhang into: a label centred on either end has half of
    // itself outside the canvas, so both ends have to go.
    let tight = Axis {
        lead: 0,
        trail: 0,
        ..axis(600, 0.0, 12_000.0)
    };
    let marks = ticks(AxisKind::Frequency, tight, &labels);
    let (first, last) = (&marks[0], &marks[marks.len() - 1]);
    assert!(
        first.offset as f64 - labels.extent(&first.label) / 2.0 >= 0.0,
        "{:?} at {} runs off the near end",
        first.label,
        first.offset
    );
    assert!(
        last.offset as f64 + labels.extent(&last.label) / 2.0 <= 599.0,
        "{:?} at {} runs off the far end",
        last.label,
        last.offset
    );

    // The same axis, given room beside it, keeps the ends it had to drop.
    let roomy = ticks(AxisKind::Frequency, axis(600, 0.0, 12_000.0), &labels);
    assert!(roomy.len() > marks.len(), "{roomy:?} vs {marks:?}");
}

#[test]
fn the_widest_label_bounds_every_label_the_axis_prints() {
    let text = DejaVuSans;
    let reserved = |kind, min, max| {
        widest_labels(kind, min, max)
            .iter()
            .map(|label| text.width(label, SIZE))
            .fold(0.0f32, f32::max)
    };
    let cases: [(AxisKind, f64, f64); 8] = [
        (AxisKind::Frequency, 12_567_000.0, 12_591_000.0),
        (AxisKind::Frequency, -12_000.0, 12_000.0),
        // Sitting on a unit threshold, where the unit chosen for the axis and
        // the one its smallest values would pick on their own differ.
        (AxisKind::Frequency, 0.0, 1_000.0),
        (AxisKind::Frequency, 900.0, 1_100.0),
        (AxisKind::Frequency, 999_000.0, 1_001_000.0),
        (AxisKind::Time, 0.0, 4_000.0),
        (AxisKind::Time, 0.0, 200.0),
        (AxisKind::Decibels, -120.0, 0.0),
    ];
    for (kind, min, max) in cases {
        let bound = reserved(kind, min, max);
        for length in [300, 900, 1600] {
            for tick in ticks(kind, axis(length, min, max), &across(&text)) {
                assert!(
                    text.width(&tick.label, SIZE) <= bound,
                    "{kind:?} {min}..{max}: {:?} is wider than the {bound:.1}px reserved",
                    tick.label
                );
            }
        }
    }
}


#[test]
fn no_tick_lands_outside_the_range_it_was_given() {
    let text = DejaVuSans;
    let cases = [
        // A one-hertz window a terahertz up: the slack that finds a tick on the
        // boundary is far wider than the span if it is measured in hertz.
        (1_000_000_000_123.0, 1_000_000_000_124.0),
        (12_579_000.5, 12_579_001.5),
        (-0.000_000_1, 0.000_000_1),
        (0.3, 0.8),
    ];
    let strays = |kind, (min, max): (f64, f64), labels: &LabelMetrics<'_>| {
        ticks(kind, axis(600, min, max), labels)
            .into_iter()
            .filter(|tick| tick.value < min || tick.value > max)
            .collect::<Vec<_>>()
    };
    for (min, max) in cases {
        for kind in [AxisKind::Frequency, AxisKind::Decibels] {
            let outside = strays(kind, (min, max), &across(&text));
            assert!(outside.is_empty(), "{kind:?} left {min}..{max}: {outside:?}");
            let outside = strays(kind, (min, max), &down(&text));
            assert!(outside.is_empty(), "{kind:?} left {min}..{max}: {outside:?}");
        }
    }
}

#[test]
fn a_span_no_ladder_was_written_for_still_terminates() {
    let text = DejaVuSans;
    // A span smaller than the smallest normal. Reaching the end of this test
    // is most of the point: the decimal ladder used to compute a decade of
    // zero here, which neither produced a step nor grew when multiplied, so
    // the search spun for ever.
    let subnormal = f64::from_bits(1);
    for length in [2, 600] {
        let marks = ticks(
            AxisKind::Frequency,
            axis(length, 0.0, subnormal),
            &across(&text),
        );
        assert!(marks.len() <= 1, "{length}px: {marks:?}");
        for tick in &marks {
            assert_eq!(tick.value, 0.0, "{length}px: {marks:?}");
        }
    }

    // Three thousand years, which is past where the clock ladder stops naming
    // its steps. It carries on in days rather than giving up.
    let millennia = 1e12;
    let marks = ticks(AxisKind::Time, axis(1200, 0.0, millennia), &across(&text));
    assert!(!marks.is_empty(), "the clock ladder ran out");
    assert_no_overlap(&marks, &across(&text), "three thousand years");
    for pair in marks.windows(2) {
        let step = pair[1].value - pair[0].value;
        assert!(
            (step / 86_400.0).fract().abs() < 1e-6,
            "{step} is not a whole number of days"
        );
    }
}

#[test]
fn a_huge_decibel_window_still_gets_a_bound_that_holds_it() {
    let text = DejaVuSans;
    // `--dynamic-range 10000` is not refused by the CLI, so the reserve has to
    // survive it: five digits and a sign, not the f32 floor's three.
    let reserved = widest_labels(AxisKind::Decibels, -10_000.0, 0.0);
    assert!(reserved.contains(&"-10000".to_string()), "{reserved:?}");
    let bound = reserved
        .iter()
        .map(|label| text.width(label, SIZE))
        .fold(0.0f32, f32::max);
    for tick in ticks(AxisKind::Decibels, axis(900, -10_000.0, 0.0), &down(&text)) {
        assert!(
            text.width(&tick.label, SIZE) <= bound,
            "{:?} is wider than the reserved {reserved:?}",
            tick.label
        );
    }
}

#[test]
fn a_range_ending_one_ulp_short_of_a_multiple_stays_bounded() {
    let text = DejaVuSans;
    // The quotient here is large enough that one of its ulps is wider than the
    // distance from `max` up to the next whole multiple, so the slack cannot
    // tell a rounded division from a range that genuinely stops just short.
    // What it must not do is drag the tick further out than the cap allows.
    let boundary = 1e12f64;
    let wide = axis(600, boundary - 1.0, boundary.next_down());
    let marks = ticks(AxisKind::Frequency, wide, &across(&text));
    assert!(!marks.is_empty(), "nothing to check");
    let pixel = (wide.max - wide.min) / (wide.length - 1) as f64;
    for tick in &marks {
        assert!(
            (wide.min - pixel..=wide.max + pixel).contains(&tick.value),
            "{} is more than a pixel past {}",
            tick.value,
            wide.max
        );
    }

    // Spans of a few ulps, where the division's own error is far wider than the
    // slack cap, so only the check on the finished value keeps a tick from
    // landing a whole span outside. Measuring the distance rather than
    // widening the end matters here too: at these magnitudes `max + pixel`
    // rounds straight back to `max`.
    for exponent in [-10, 0, 20, 40] {
        let boundary = 2f64.powi(exponent);
        let ulp = boundary.next_up() - boundary;
        let tight = axis(600, boundary - 367.0 * ulp, boundary - ulp);
        let marks = ticks(AxisKind::Frequency, tight, &across(&text));
        assert!(
            !marks.iter().any(|t| t.value >= boundary),
            "2^{exponent}: a tick reached {boundary}, past the end of the axis: {marks:?}"
        );
        let pixel = (tight.max - tight.min) / (tight.length - 1) as f64;
        for tick in &marks {
            let outside = (tight.min - tick.value).max(tick.value - tight.max);
            assert!(outside <= pixel, "2^{exponent}: {outside} past a {pixel} pixel");
        }
    }
}

#[test]
fn a_quotient_too_large_to_index_is_refused_rather_than_saturated() {
    let text = DejaVuSans;
    // A window fifteen orders of magnitude narrower than where it sits, which
    // is what puts `min / step` past 2^53. There an index no longer round-trips
    // through f64, and past i64 the cast saturates into a tick at some
    // arbitrary value.
    let (min, max) = (1e300, 1e300 + 1e285);
    assert!(max > min, "the range collapsed before the test began");
    // Refusing outright is the right answer here -- no round step can label
    // this -- so what is asserted is that nothing came back at some arbitrary
    // value. Before the guard, a saturated index put a tick at `i64::MAX`
    // times the step.
    let marks = ticks(AxisKind::Frequency, axis(600, min, max), &across(&text));
    for tick in &marks {
        assert!(
            (min..=max).contains(&tick.value),
            "{} is outside {min}..{max}: {marks:?}",
            tick.value
        );
    }

    // A quotient just inside the limit, where one ulp is already most of a
    // multiple. The marks that belong here still come back, and none other.
    let base = 2f64.powi(49);
    let marks = ticks(
        AxisKind::Frequency,
        axis(900, base, base + 2.0),
        &across(&text),
    );
    assert!(!marks.is_empty(), "a workable axis came back empty");
    for tick in &marks {
        assert!((base..=base + 2.0).contains(&tick.value), "{marks:?}");
    }
}

#[test]
fn start_anchored_labels_use_their_full_width_for_edges_and_spacing() {
    let text = DejaVuSans;
    let labels = across(&text).after_tick(6.0);
    for (min, max) in [(0.0, 60.0), (590.0, 650.0), (3500.0, 7500.0)] {
        for length in [80, 200, 600, 1200] {
            let axis = Axis { lead: 0, trail: 0, ..axis(length, min, max) };
            let marks = ticks(AxisKind::Time, axis, &labels);
            assert!(!marks.is_empty());
            for tick in &marks {
                let end = tick.offset as f64 + 6.0 + labels.extent(&tick.label);
                assert!(end <= (length - 1) as f64, "{length}px: {tick:?}");
            }
            for pair in marks.windows(2) {
                let clear = (pair[1].offset - pair[0].offset) as f64 - labels.extent(&pair[0].label);
                assert!(clear >= labels.gap());
            }
            if min == 0.0 {
                assert_eq!(marks[0].offset, 0);
            }
        }
    }
}


#[test]
fn precise_time_ticks_remain_readable_between_seconds_and_at_rf_spans() {
    let text = DejaVuSans;
    for (lo, hi) in [(39.744, 40.0), (3599.9998, 3600.0002), (0.0, 0.000002)] {
        let bounds = axis(1200, lo, hi);
        let labels = across(&text);
        let marks = ticks(AxisKind::PreciseTime, bounds, &labels);
        assert!(marks.len() >= 3, "{marks:?}");
        assert!(marks.windows(2).all(|pair| pair[0].label != pair[1].label));
        assert!(marks.iter().all(|tick| tick.label.contains(':')));
        assert!(marks.iter().all(|tick| tick.value >= lo - 1e-9 && tick.value <= hi + 1e-9));
    }
    assert_eq!(format_precise_clock(59.9999, Clock::MinutesSeconds, 0.001), "1:00.000");
    assert_eq!(format_precise_clock(39.75, Clock::MinutesSeconds, 0.01), "0:39.75");
}

#[test]
fn held_time_scheme_preserves_labels_and_spacing_during_pan() {
    let metrics = across(&DejaVuSans);
    for (start, span) in [(55., 10.), (599., 30.), (3595., 10.), (0.001, 0.01)] {
        let first_axis = axis(1200, start, start + span);
        let first = tick_layout(AxisKind::PreciseTime, first_axis, &metrics, None);
        let scheme = first.scheme.unwrap();
        let next_axis = axis(1200, start + scheme.step, start + span + scheme.step);
        let next = tick_layout(AxisKind::PreciseTime, next_axis, &metrics, Some(scheme));
        assert_eq!(next.scheme, Some(scheme));
        let displacement = scheme.step / span * 1199.;
        let mut shared = 0;
        for a in &first.ticks {
            if let Some(b) = next.ticks.iter().find(|b| b.value == a.value) {
                assert_eq!(a.label, b.label);
                assert!(((a.offset - b.offset) as f64 - displacement).abs() <= 1.);
                shared += 1;
            }
        }
        assert!(shared >= 2);
    }
}

#[test]
fn decimal_time_and_sample_rulers_keep_labels_readable_at_capture_offsets() {
    let text = DejaVuSans;
    for kind in [AxisKind::Seconds, AxisKind::Samples] {
        for length in [240, 800, 2000] {
            for (start, span) in [(0., 10.), (12_345., 0.1), (2e6, 1000.), (1e12, 1e6)] {
                let marks = ticks(kind, axis(length, start, start + span), &across(&text));
                assert_no_overlap(&marks, &across(&text), "time ruler");
                assert_ruler_values(kind, &marks, span);
            }
        }
    }
}

#[test]
fn sample_ticks_are_exact_integer_multiples_even_above_f64_unit_precision() {
    let text = DejaVuSans;
    for (min, max) in [(0., 1.), (1e18, 1e18 + 1e8), (u64::MAX as f64 - 1e8, u64::MAX as f64)] {
        let layout = tick_layout(AxisKind::Samples, axis(1800, min, max), &across(&text), None);
        let step = layout.scheme.unwrap().step as u128;
        assert!(step >= 1);
        assert!(!layout.ticks.is_empty());
        for mark in layout.ticks {
            let index: u128 = mark.label.trim_start_matches('#').parse().unwrap();
            assert_eq!(index % step, 0);
            assert_eq!(index as f64, mark.value);
        }
    }
    let held = TickScheme::new(0.25, 1.);
    let result = tick_layout(AxisKind::Samples, axis(800, 0., 1.), &across(&text), Some(held));
    assert!(result.scheme.unwrap().step >= 1.);
}

fn assert_ruler_values(kind: AxisKind, marks: &[Tick], span: f64) {
    for mark in marks {
        let printed: f64 = match kind {
            AxisKind::Samples => mark.label.trim_start_matches('#').parse::<u64>().unwrap() as f64,
            _ => mark.label.trim_end_matches(" s").parse().unwrap(),
        };
        assert!((printed - mark.value).abs() < span * 1e-6);
    }
}

#[test]
fn keeping_edge_marks_preserves_spacing_and_all_readable_labels_on_resize() {
    let text = DejaVuSans;
    for kind in [AxisKind::PreciseTime, AxisKind::Seconds, AxisKind::Samples] {
        for length in [360, 480, 720, 1000, 1500] {
            let extent = Axis { length, min: 0., max: 19. * 3600., lead: 0, trail: 0 };
            let plain = tick_layout(kind, extent, &across(&text).after_tick(9.), None);
            let marks = tick_layout(kind, extent, &across(&text).after_tick(9.).keep_edge_marks(), None);
            assert_eq!(marks.scheme, plain.scheme);
            let visible: Vec<_> = marks.ticks.iter().filter(|tick| !tick.label.is_empty()).cloned().collect();
            assert_eq!(visible, plain.ticks);
            let step = marks.scheme.unwrap().step;
            assert_eq!(marks.ticks.last().unwrap().value, (extent.max / step).floor() * step);
            assert!(marks.ticks.iter().all(|tick| (0..length).contains(&tick.offset)));
        }
    }
}

#[test]
fn frequency_ticks_share_step_precision_and_keep_integers_bare() {
    let text = DejaVuSans;
    for (min, max, step, expected) in [
        (12_589_000., 12_591_000., 1_000., vec!["12.589", "12.590", "12.591"]),
        (12_899_000., 12_901_000., 1_000., vec!["12.899", "12.900", "12.901"]),
        (12_999_000., 13_001_000., 1_000., vec!["12.999", "13", "13.001"]),
        (12_900_000., 13_100_000., 100_000., vec!["12.9", "13", "13.1"]),
        (-1.25, 1.25, 0.25, vec!["-1.25", "-1", "-0.75", "-0.50", "-0.25", "0", "0.25", "0.50", "0.75", "1", "1.25"]),
        (99., 101., 0.9996, vec!["99.960", "100.960"]),
        (1_249., 1_251., 1., vec!["1.249", "1.250", "1.251"]),
        (1_249_000_000., 1_251_000_000., 1_000_000., vec!["1.249", "1.250", "1.251"]),
    ] {
        let layout = tick_layout(AxisKind::Frequency, axis(2000, min, max), &across(&text), Some(TickScheme::new(step, max - min).with_frequency_unit(FrequencyUnit::magnitude(min, max))));
        let actual: Vec<_> = layout.ticks.iter().map(|tick| tick.label.as_str()).collect();
        assert_eq!(actual, expected, "{min}..{max}, step {step}");
        assert_no_overlap(&layout.ticks, &across(&text), "frequency precision");
    }
}

#[test]
fn automatic_frequency_precision_follows_zoom_and_survives_pan() {
    let text = DejaVuSans;
    for (min, max) in [(12_589_000., 12_591_000.), (12_000_000., 13_000_000.)] {
        let layout = tick_layout(AxisKind::Frequency, axis(1200, min, max), &across(&text), None);
        let scheme = layout.scheme.unwrap();
        let shifted = tick_layout(AxisKind::Frequency, axis(1200, min + scheme.step, max + scheme.step), &across(&text), Some(scheme));
        let decimals = FrequencyFormat::step(scheme.frequency_unit().unwrap(), scheme.step).decimals();
        for tick in layout.ticks.iter().chain(&shifted.ticks) {
            if let Some((_, fraction)) = tick.label.split_once('.') {
                assert_eq!(fraction.len(), decimals, "{tick:?}, {scheme:?}");
            }
        }
        assert_eq!(shifted.scheme, Some(scheme));
        assert_no_overlap(&layout.ticks, &across(&text), "automatic frequency precision");
    }
}

#[test]
fn large_retained_frequency_steps_preserve_the_unit_resolution() {
    let text = DejaVuSans;
    for (step, expected) in [
        ((2_f64.powi(30) + 0.000001) * 1e9, "1073741824.000000954"),
        ((2_f64.powi(49) + 0.25) * 1e9, "562949953421312.25"),
    ] {
        let layout = tick_layout(AxisKind::Frequency, axis(2000, 0.9 * step, 1.1 * step), &across(&text), Some(TickScheme::new(step, 0.2 * step)));
        assert_eq!(layout.ticks.len(), 1);
        assert_eq!(layout.ticks[0].value, step);
        assert_eq!(layout.ticks[0].label, expected);
    }
}

#[test]
fn retained_frequency_unit_survives_pan_across_magnitude_boundary() {
    let text = DejaVuSans;
    let first = tick_layout(AxisKind::Frequency, axis(1200, 998_000., 1_000_000.), &across(&text), None);
    let scheme = first.scheme.unwrap();
    let moved = tick_layout(AxisKind::Frequency, axis(1200, 1_001_000., 1_003_000.), &across(&text), Some(scheme));
    assert_eq!(moved.scheme.unwrap().frequency_unit(), scheme.frequency_unit());
    assert_eq!(scheme.frequency_unit(), Some(FrequencyUnit::KHz));
}

#[test]
fn public_frequency_caption_uses_the_accepted_fresh_and_retained_unit() {
    let text = DejaVuSans;
    let extent = axis(1200, 12_589_000., 12_591_000.);
    let fresh = tick_layout(AxisKind::Frequency, extent, &across(&text), None);
    assert_eq!(caption(AxisKind::Frequency, fresh.scheme), Some("kHz"));
    assert_eq!(ticks(AxisKind::Frequency, extent, &across(&text)), fresh.ticks);
    for tick in &fresh.ticks {
        assert!((tick.label.parse::<f64>().unwrap() * 1000. - tick.value).abs() < 1e-6);
    }
    let held = tick_layout(AxisKind::Frequency, axis(1200, 999_000., 1_001_000.), &across(&text), fresh.scheme);
    assert_eq!(caption(AxisKind::Frequency, held.scheme), Some("kHz"));
    assert_eq!(caption(AxisKind::Frequency, None), None);
}

#[test]
fn minor_ticks_respect_threshold_and_thin_with_major_spacing() {
    // Major step 10 over span 100 -> 10 major intervals.
    // length = 241 -> major_spacing = 24.0 (at threshold -> none).
    let scheme = TickScheme::new(10.0, 100.0);
    assert!(minor_ticks(AxisKind::Frequency, axis(241, 0.0, 100.0), scheme).is_empty());

    // length = 251 -> major_spacing = 25.0 (> 24, 25/5=5 < 10, 25/2=12.5 >= 10 -> divisor 2).
    let two = minor_ticks(AxisKind::Frequency, axis(251, 0.0, 100.0), scheme);
    assert_eq!(two.len(), 10);
    assert_eq!(two[0].value, 5.0);
    assert_eq!(two[1].value, 15.0);

    // length = 501 -> major_spacing = 50.0, exact 10.0 px minor gap must be accepted (divisor 5).
    let five = minor_ticks(AxisKind::Frequency, axis(501, 0.0, 100.0), scheme);
    assert_eq!(five.len(), 40);
    assert_eq!(five[0].value, 2.0);
    assert_eq!(five[3].value, 8.0);
    assert_eq!(five[4].value, 12.0);
}

#[test]
fn minor_ticks_use_decimal_and_clock_divisor_tables() {
    // Decimal 2x10^k -> 4 when spacing >= 40, 2 when spacing in (24, 40).
    let dec2 = TickScheme::new(20.0, 100.0);
    assert_eq!(
        minor_ticks(AxisKind::Frequency, axis(201, 0.0, 100.0), dec2)
            .into_iter()
            .take(3)
            .map(|m| m.value)
            .collect::<Vec<_>>(),
        vec![5.0, 10.0, 15.0]
    );
    assert_eq!(
        minor_ticks(AxisKind::Frequency, axis(151, 0.0, 100.0), dec2)
            .into_iter()
            .take(2)
            .map(|m| m.value)
            .collect::<Vec<_>>(),
        vec![10.0, 30.0]
    );

    // Clock 15 s -> divisor 3 only (5 s minor steps).
    let s15 = TickScheme::new(15.0, 60.0);
    let m15 = minor_ticks(AxisKind::PreciseTime, axis(401, 0.0, 60.0), s15);
    assert_eq!(
        m15.iter().take(4).map(|m| m.value).collect::<Vec<_>>(),
        vec![5.0, 10.0, 20.0, 25.0]
    );

    // Clock 30 s -> divisor 6 (5 s) when spacing >= 60, divisor 3 (10 s) when spacing in [30, 60).
    let s30 = TickScheme::new(30.0, 120.0);
    let m30_dense = minor_ticks(AxisKind::PreciseTime, axis(401, 0.0, 120.0), s30);
    assert_eq!(m30_dense[0].value, 5.0);
    let m30_mid = minor_ticks(AxisKind::PreciseTime, axis(161, 0.0, 120.0), s30);
    assert_eq!(m30_mid[0].value, 10.0);

    // Clock 1 h -> divisor 6 (10 min), 4 (15 min), 3 (20 min), 2 (30 min).
    let h1 = TickScheme::new(3600.0, 7200.0);
    assert_eq!(
        minor_ticks(AxisKind::PreciseTime, axis(121, 0.0, 7200.0), h1)[0].value,
        600.0
    );
    assert_eq!(
        minor_ticks(AxisKind::PreciseTime, axis(81, 0.0, 7200.0), h1)[0].value,
        900.0
    );

    // 2 days -> divisor 4 (12 h).
    let d2 = TickScheme::new(2.0 * DAY, 4.0 * DAY);
    assert_eq!(
        minor_ticks(AxisKind::Time, axis(201, 0.0, 4.0 * DAY), d2)[0].value,
        0.5 * DAY
    );
}

#[test]
fn minor_ticks_enforce_millisecond_time_floor_and_integer_samples() {
    // 1 ms major step -> no sub-millisecond minors.
    let ms1 = TickScheme::new(0.001, 0.005);
    assert!(minor_ticks(AxisKind::PreciseTime, axis(501, 0.0, 0.005), ms1).is_empty());
    assert!(minor_ticks(AxisKind::Seconds, axis(501, 0.0, 0.005), ms1).is_empty());

    // 2 ms major step -> divisor 4 (0.5 ms) skipped, divisor 2 (1 ms) kept.
    let ms2 = TickScheme::new(0.002, 0.010);
    let m2 = minor_ticks(AxisKind::Seconds, axis(501, 0.0, 0.010), ms2);
    assert_eq!(m2[0].value, 0.001);
    assert_eq!(m2[1].value, 0.003);

    // Samples: step 1 has no integer divisor; step 2 divides only by 2; step 5 divides only by 5.
    assert!(minor_ticks(AxisKind::Samples, axis(501, 0.0, 5.0), TickScheme::new(1.0, 5.0)).is_empty());
    let s2 = minor_ticks(AxisKind::Samples, axis(501, 0.0, 10.0), TickScheme::new(2.0, 10.0));
    assert_eq!(s2[0].value, 1.0);
    assert_eq!(s2[1].value, 3.0);
    let s5 = minor_ticks(AxisKind::Samples, axis(201, 0.0, 25.0), TickScheme::new(5.0, 25.0));
    // major_spacing = 40 -> 40/5 = 8 < 10, divisor 2 gives non-integer 2.5 -> skipped -> none.
    assert!(s5.is_empty());
}

#[test]
fn minor_ticks_suppress_negative_and_zero_major_multiples_and_hold_density_during_pan() {
    let text = DejaVuSans;
    let initial_axis = axis(501, -250.0, 250.0);
    let initial = tick_layout_in(AxisKind::Frequency, initial_axis, &across(&text), None, None);
    let scheme = initial.scheme.unwrap();
    let neg = minor_ticks(AxisKind::Frequency, initial_axis, scheme);
    assert!(neg.len() >= 2);
    for m in &neg {
        assert_ne!(
            (m.value / scheme.step).round() * scheme.step,
            m.value,
            "major duplicate at {}",
            m.value
        );
    }

    // Held scheme through tick_layout_in during pan keeps identical minor step.
    let panned_axis = axis(501, -213.0, 287.0);
    let held = tick_layout_in(
        AxisKind::Frequency,
        panned_axis,
        &across(&text),
        Some(scheme),
        scheme.frequency_unit(),
    );
    let held_scheme = held.scheme.unwrap();
    assert_eq!(held_scheme, scheme);
    let panned = minor_ticks(AxisKind::Frequency, panned_axis, held_scheme);
    assert!(panned.len() >= 2);
    let expected_step = neg[1].value - neg[0].value;
    assert!(expected_step > 0.0);
    for pair in panned.windows(2) {
        let gap = pair[1].value - pair[0].value;
        assert!(
            (gap - expected_step).abs() < 1e-9 || (gap - 2.0 * expected_step).abs() < 1e-9,
            "unexpected minor gap {gap} vs {expected_step}"
        );
    }
}

#[test]
fn minor_ticks_handle_utc_rollover_without_major_duplicates() {
    let start = crate::RecordingTime::parse("2026-11-30T23:00:00Z").unwrap();
    // 23:00:00Z to 01:00:00Z next day: midnight is at 3600.0 s (a major multiple).
    let scheme = TickScheme::new(3600.0, 7200.0);
    let marks = minor_ticks(AxisKind::UtcTime(start), axis(401, 0.0, 7200.0), scheme);
    assert!(!marks.is_empty());
    let values: Vec<f64> = marks.iter().map(|m| m.value).collect();
    assert!(values.contains(&3000.0), "expected 23:50:00 before midnight");
    assert!(values.contains(&4200.0), "expected 00:10:00 after midnight");
    assert!(values.contains(&6600.0), "expected 00:50:00 on following day");
    for m in &marks {
        assert_ne!(m.value % 3600.0, 0.0);
    }
}

#[test]
fn minor_ticks_skip_lossy_high_sample_indices_and_never_coincide_with_majors() {
    let min = 2_f64.powi(55);
    let max = min + 64.0;
    let scheme = TickScheme::new(10.0, 64.0);
    let marks = minor_ticks(AxisKind::Samples, axis(257, min, max), scheme);
    // Exact minor indices at 2^55 + 7, +17, +27, ... are odd and cannot be represented
    // without loss in f64 (ULP at 2^55 is 8), so they must be skipped rather than
    // rounding onto neighbouring majors.
    assert!(marks.is_empty(), "lossy sample minors must be skipped: {marks:?}");
}

#[test]
fn minor_ticks_preserve_exact_boundary_order_and_major_scale_rounding() {
    // Exact 24.0 px major spacing -> no minor marks (both rational representations).
    let at_24 = TickScheme::new(1.0, 11.375);
    assert!(minor_ticks(AxisKind::Frequency, axis(274, 0.0, 11.375), at_24).is_empty());
    let at_24_eighth = TickScheme::new(0.1, 0.8);
    assert!(minor_ticks(AxisKind::Frequency, axis(193, 0.0, 0.8), at_24_eighth).is_empty());

    // Just above 24.0 px (24.375 px) -> divisor 2 yields 8 marks.
    let above_24 = minor_ticks(AxisKind::Frequency, axis(196, 0.0, 0.8), at_24_eighth);
    assert_eq!(above_24.len(), 8);
    assert!((above_24[0].value - 0.05).abs() < 1e-12);

    // Exact 60.0 px major spacing on 30 s clock step -> divisor 6 (5 s minor step).
    let at_60 = TickScheme::new(30.0, 100.5);
    let marks_60 = minor_ticks(AxisKind::PreciseTime, axis(202, 0.0, 100.5), at_60);
    assert!(marks_60.len() >= 2);
    assert_eq!(marks_60[0].value, 5.0);

    // Ordinary scale matches major `place` rounding (0.005 lands at offset 13, not 12).
    let ordinary = TickScheme::new(0.01, 0.1);
    let marks_ord = minor_ticks(AxisKind::Frequency, axis(251, 0.0, 0.1), ordinary);
    assert_eq!(marks_ord[0].value, 0.005);
    assert_eq!(marks_ord[0].offset, 13);

    // Lower-bound slack guard: nominal minor gap for divisor 5 is 10.0 px while
    // f64 computes 9.999999999999998; divisor 5 (0.002 step) must be chosen over divisor 2 (0.005).
    let at_10_slack = TickScheme::new(0.01, 0.0122);
    let marks_10 = minor_ticks(AxisKind::Frequency, axis(62, 0.0, 0.0122), at_10_slack);
    assert_eq!(marks_10.len(), 5, "{marks_10:?}");
    assert!((marks_10[0].value - 0.002).abs() < 1e-12, "got {}", marks_10[0].value);
}

#[test]
fn minor_ticks_stay_finite_and_unclumped_at_extreme_scales() {
    for scale in [1e-307_f64, 1e307_f64] {
        let scheme = TickScheme::new(scale, scale);
        let marks = minor_ticks(AxisKind::Frequency, axis(101, 0.0, scale), scheme);
        assert_eq!(marks.len(), 4, "scale {scale:e}: {marks:?}");
        let offsets: Vec<i64> = marks.iter().map(|m| m.offset).collect();
        assert_eq!(offsets, vec![20, 40, 60, 80], "scale {scale:e}");
    }
}

#[test]
fn minor_ticks_nominal_gap_allows_one_pixel_rounding_difference() {
    // Reviewer's example: nominal minor spacing is 10.0 px (divisor 5),
    // while rounded positions 159.5 -> 160 and 169.49999999999997 -> 169 are 9 px apart.
    let scheme = TickScheme::new(0.1, 0.5);
    let marks = minor_ticks(AxisKind::Frequency, axis(251, -0.099, 0.401), scheme);
    let offsets: Vec<i64> = marks.iter().map(|m| m.offset).collect();
    assert!(offsets.contains(&160), "{offsets:?}");
    assert!(offsets.contains(&169), "{offsets:?}");
}

#[test]
fn minor_ticks_reject_invalid_inputs_and_document_held_step_rounding() {
    let valid = TickScheme::new(10.0, 100.0);
    assert!(minor_ticks(AxisKind::Frequency, axis(1, 0.0, 100.0), valid).is_empty());
    assert!(minor_ticks(AxisKind::Frequency, axis(501, f64::NAN, 100.0), valid).is_empty());
    assert!(minor_ticks(AxisKind::Frequency, axis(501, 100.0, 100.0), valid).is_empty());
    assert!(minor_ticks(AxisKind::Frequency, axis(501, 100.0, 0.0), valid).is_empty());
    assert!(minor_ticks(AxisKind::Samples, axis(501, -1.0, 100.0), valid).is_empty());
    assert!(minor_ticks(AxisKind::Samples, axis(501, 0.0, 100.0), TickScheme::new(2.5, 100.0)).is_empty());

    // Arbitrary held step near 1.0 rounds to mantissa 1 -> divisor 5 (0.208 minor step).
    let held = minor_ticks(AxisKind::Frequency, axis(501, 0.0, 5.2), TickScheme::new(1.04, 5.2));
    assert!(!held.is_empty());
    assert!((held[0].value - 0.208).abs() < 1e-12, "got {}", held[0].value);
    // Time step just within 1e-9 of 1 ms passes the floor tolerance.
    let near_ms = minor_ticks(
        AxisKind::Seconds,
        axis(501, 0.0, 0.01),
        TickScheme::new(0.002 * (1.0 - 5e-10), 0.01),
    );
    assert!(!near_ms.is_empty());
}
