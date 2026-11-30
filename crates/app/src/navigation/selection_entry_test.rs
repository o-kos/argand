use super::*;

const RATE: f64 = 1_000.;

fn scale(mode: Mode) -> Scale {
    Scale {
        start: None,
        frequency_offset: 0.,
        mode,
        rate: RATE,
        total: 100_000,
        seconds_per_pixel: 0.,
        unit: "kHz",
        divisor: 1e3,
        decimals: 3,
        band: (-500., 500.),
    }
}

fn span(start: u64, end: u64) -> SampleSpan {
    SampleSpan::between(start, end).expect("a span")
}

fn band(low: f64, high: f64) -> FrequencyBand {
    FrequencyBand::between(low, high).expect("a band")
}

fn en() -> Numbers {
    Numbers::new("en-US")
}

#[test]
fn texts_read_back_as_the_same_samples_in_every_mode() {
    let selected = span(1_234, 56_789);
    for mode in [Mode::Clock, Mode::Seconds, Mode::Samples] {
        let scale = scale(mode);
        let texts = scale.time_texts(selected);
        for (field, text) in Field::TIME.into_iter().zip(&texts) {
            assert_eq!(
                scale.time_in(&en(), selected, field, text),
                Some(selected),
                "{mode:?} {field:?} {text}"
            );
        }
    }
}

#[test]
fn clock_takes_one_to_three_fields() {
    let scale = scale(Mode::Clock);
    let selected = span(0, 90_000);
    let start = |text| scale.time_in(&en(), selected, Field::TimeStart, text);
    assert_eq!(start("0:01:02.5"), Some(span(62_500, 90_000)));
    assert_eq!(start("1:02.5"), Some(span(62_500, 90_000)));
    assert_eq!(start("62.5"), Some(span(62_500, 90_000)));
    assert_eq!(start("1:0:01:02"), None);
    assert_eq!(start("1.5:02"), None);
    assert_eq!(start("1:-2"), None);
    assert_eq!(start(""), None);
    assert_eq!(start("abc"), None);
}

#[test]
fn seconds_take_an_optional_unit_and_samples_an_optional_sign() {
    let selected = span(0, 90_000);
    let seconds = scale(Mode::Seconds);
    assert_eq!(
        seconds.time_in(&en(), selected, Field::TimeStart, "2.5 s"),
        Some(span(2_500, 90_000))
    );
    assert_eq!(
        seconds.time_in(&en(), selected, Field::TimeEnd, "1,002.5"),
        Some(span(0, 100_000))
    );
    assert_eq!(
        seconds.time_in(&en(), selected, Field::TimeStart, "1,0.5"),
        None
    );
    let samples = scale(Mode::Samples);
    for text in ["#2,500", "2500", " # 2500 "] {
        assert_eq!(
            samples.time_in(&en(), selected, Field::TimeStart, text.trim_start()),
            Some(span(2_500, 90_000)),
            "{text}"
        );
    }
}

#[test]
fn an_index_names_the_last_sample_and_a_length_counts() {
    let selected = span(100, 200);
    for mode in [Mode::Clock, Mode::Seconds, Mode::Samples] {
        let scale = scale(mode);
        assert_eq!(
            scale.time_in(&en(), selected, Field::TimeEnd, "#299"),
            Some(span(100, 300))
        );
        assert_eq!(
            scale.time_in(&en(), selected, Field::TimeLength, "#50"),
            Some(span(100, 150))
        );
    }
}

#[test]
fn time_snaps_to_samples_and_is_held_to_the_capture() {
    let scale = scale(Mode::Seconds);
    let selected = span(1_000, 2_000);
    let typed = |field, text| scale.time_in(&en(), selected, field, text);
    assert_eq!(typed(Field::TimeStart, "0.0004"), Some(span(0, 2_000)));
    assert_eq!(typed(Field::TimeStart, "0.0006"), Some(span(1, 2_000)));
    assert_eq!(typed(Field::TimeStart, "-5"), Some(span(0, 2_000)));
    assert_eq!(typed(Field::TimeEnd, "1000"), Some(span(1_000, 100_000)));
    assert_eq!(typed(Field::TimeLength, "500"), Some(span(1_000, 100_000)));
}

#[test]
fn a_length_moves_the_end_and_edges_swap_or_refuse() {
    let scale = scale(Mode::Seconds);
    let selected = span(1_000, 2_000);
    let typed = |field, text| scale.time_in(&en(), selected, field, text);
    assert_eq!(typed(Field::TimeLength, "0.5"), Some(span(1_000, 1_500)));
    assert_eq!(typed(Field::TimeLength, "0"), None);
    assert_eq!(typed(Field::TimeLength, "-1"), None);
    // An edge past the other swaps them, as dragging it there does.
    assert_eq!(typed(Field::TimeStart, "3"), Some(span(2_000, 3_000)));
    assert_eq!(typed(Field::TimeEnd, "0.5"), Some(span(500, 1_000)));
    assert_eq!(typed(Field::TimeEnd, "1"), None);
}

#[test]
fn a_locale_with_a_comma_reads_its_own_numbers() {
    let de = Numbers::new("de-DE");
    let selected = span(0, 90_000);
    assert_eq!(
        scale(Mode::Seconds).time_in(&de, selected, Field::TimeStart, "2,5 s"),
        Some(span(2_500, 90_000))
    );
    assert_eq!(
        scale(Mode::Clock).time_in(&de, selected, Field::TimeStart, "1:02,5"),
        Some(span(62_500, 90_000))
    );
    assert_eq!(
        scale(Mode::Samples).time_in(&de, selected, Field::TimeStart, "#2.500"),
        Some(span(2_500, 90_000))
    );
    assert_eq!(
        scale(Mode::Clock).band_in(&de, band(0., 100.), Field::BandHigh, "0,25"),
        Some(band(0., 250.))
    );
}

#[test]
fn indexes_stand_in_where_seconds_cannot_tell_samples_apart() {
    let scale = Scale {
        start: None,
        rate: 1e15,
        total: 1 << 54,
        ..scale(Mode::Clock)
    };
    let selected = span(0, 1_000);
    assert!(Mode::Clock.writes_samples(scale.rate, scale.total));
    assert_eq!(
        scale.time_in(&en(), selected, Field::TimeLength, "500"),
        Some(span(0, 500))
    );
    let texts = scale.time_texts(selected);
    assert_eq!(
        scale.time_in(&en(), selected, Field::TimeEnd, &texts[1]),
        Some(selected)
    );
}

#[test]
fn band_fields_move_one_edge_and_hold_to_the_capture() {
    let scale = scale(Mode::Clock);
    let selected = band(-100., 100.);
    let typed = |field, text| scale.band_in(&en(), selected, field, text);
    assert_eq!(typed(Field::BandLow, "-0.2"), Some(band(-200., 100.)));
    assert_eq!(typed(Field::BandLow, "-9"), Some(band(-500., 100.)));
    assert_eq!(typed(Field::BandHigh, "0.3 kHz"), Some(band(-100., 300.)));
    assert_eq!(typed(Field::BandHigh, "0.3khz"), Some(band(-100., 300.)));
    assert_eq!(typed(Field::BandWidth, "0.050"), Some(band(-100., -50.)));
    assert_eq!(typed(Field::BandWidth, "9 kHz"), Some(band(-100., 500.)));
    assert_eq!(typed(Field::BandWidth, "0"), None);
    assert_eq!(typed(Field::BandHigh, "-0.1"), None);
    assert_eq!(typed(Field::BandHigh, "-0.2"), Some(band(-200., -100.)));
    assert_eq!(typed(Field::BandLow, "MHz"), None);
}

#[test]
fn band_texts_read_back_as_the_same_band() {
    let scale = scale(Mode::Clock);
    let selected = band(-123.456, 234.6);
    let texts = scale.band_texts(selected);
    assert_eq!(texts, ["-0.123", "0.235", "0.358 kHz"]);
    for (field, text) in Field::BAND.into_iter().zip(&texts) {
        let read = scale.band_in(&en(), selected, field, text).expect("a band");
        assert!(
            (read.low() - selected.low()).abs() < 1. && (read.high() - selected.high()).abs() < 1.
        );
    }
}

#[test]
fn indexes_beyond_f64_stay_exact_and_inside_the_capture() {
    let total = (1_u64 << 53) + 3;
    let scale = Scale {
        start: None,
        total,
        ..scale(Mode::Samples)
    };
    let selected = span(0, 10);
    assert_eq!(
        scale.time_in(&en(), selected, Field::TimeStart, "#9007199254740993"),
        Some(span(10, (1 << 53) + 1))
    );
    assert_eq!(
        scale.time_in(&en(), selected, Field::TimeEnd, "#9007199254740994"),
        Some(span(0, total))
    );
    assert_eq!(
        scale.time_in(&en(), selected, Field::TimeEnd, "#99999999999999999999999"),
        Some(span(0, total))
    );
    assert_eq!(
        scale.time_in(&en(), selected, Field::TimeLength, "#-3"),
        None
    );
}

#[test]
fn a_step_moves_one_field_by_the_last_digit_it_shows() {
    let selected = span(1_000, 2_000);
    let seconds = scale(Mode::Seconds);
    let step = |field, text, steps| seconds.time_step_in(&en(), selected, field, text, steps);
    assert_eq!(
        step(Field::TimeStart, "1.000 s", 1),
        Some(span(1_001, 2_000))
    );
    assert_eq!(step(Field::TimeStart, "1.00 s", -1), Some(span(990, 2_000)));
    assert_eq!(step(Field::TimeEnd, "2.0 s", 10), Some(span(1_000, 3_000)));
    assert_eq!(step(Field::TimeLength, "1 s", 1), Some(span(1_000, 3_000)));
    assert_eq!(
        step(Field::TimeStart, "#1,000", 1),
        Some(span(1_001, 2_000))
    );
    assert_eq!(
        step(Field::TimeStart, "1 s", 1),
        None,
        "a step onto the other edge is refused"
    );
    assert_eq!(
        step(Field::TimeEnd, "2.000 s", 100_000),
        None,
        "a step past the capture is refused"
    );
    let band_scale = scale(Mode::Clock);
    let selected = band(-100., 100.);
    let step = |field, text, steps| band_scale.band_step_in(&en(), selected, field, text, steps);
    assert_eq!(step(Field::BandLow, "-0.100", 1), Some(band(-99., 100.)));
    assert_eq!(step(Field::BandWidth, "0.200", -1), Some(band(-100., 99.)));
    assert_eq!(
        step(Field::BandWidth, "0.20 kHz", -1),
        Some(band(-100., 90.))
    );
    assert_eq!(step(Field::BandHigh, "0.1", 5), None);
}

#[test]
fn frequency_display_offset_roundtrips_edges_without_shifting_width_or_bins() {
    let selected = band(-200., 300.);
    let mut scale = scale(Mode::Seconds);
    scale.frequency_offset = 1_000_000.;
    let texts = scale.band_texts(selected);
    assert_eq!(texts, ["999.800", "1,000.300", "0.500 kHz"]);
    for (field, text) in Field::BAND.into_iter().zip(texts) {
        assert_eq!(scale.band_in(&en(), selected, field, &text), Some(selected));
    }
    scale.frequency_offset = 0.;
    assert_eq!(
        scale.band_in(&en(), selected, Field::BandLow, "-0.200"),
        Some(selected)
    );
}

#[test]
fn edges_and_width_share_the_common_unit_with_matching_input_and_steps() {
    let scale = Scale {
        start: None,
        unit: "MHz",
        divisor: 1e6,
        decimals: 5,
        band: (10e6, 11e6),
        ..scale(Mode::Seconds)
    };
    let selected = band(10_099_170., 10_100_750.);
    assert_eq!(
        scale.band_texts(selected),
        ["10.09917", "10.10075", "0.00158 MHz"]
    );
    assert_eq!(
        scale.band_in(&en(), selected, Field::BandWidth, "1.58 kHz"),
        Some(selected)
    );
    for text in ["0.002", "2000 Hz", "0.002 MHz"] {
        assert_eq!(
            scale.band_in(&en(), selected, Field::BandWidth, text),
            Some(band(10_099_170., 10_101_170.)),
            "{text}"
        );
    }
    assert_eq!(
        scale.band_step_in(&en(), selected, Field::BandWidth, "1.58 kHz", 1),
        Some(band(10_099_170., 10_100_760.))
    );
    assert_eq!(
        scale.band_in(
            &Numbers::new("ru-RU"),
            selected,
            Field::BandWidth,
            "1,58 kHz"
        ),
        Some(selected)
    );
    assert_eq!(
        scale.band_in(&en(), selected, Field::BandWidth, "1 ms"),
        None
    );
}

#[test]
fn width_uses_common_unit_and_preserves_resolution() {
    let scale = Scale {
        start: None,
        unit: "MHz",
        divisor: 1e6,
        decimals: 9,
        band: (-10e6, 10e6),
        frequency_offset: 100e6,
        ..scale(Mode::Seconds)
    };
    for (width, expected) in [
        (0.25, "0.000000250 MHz"),
        (999., "0.000999000 MHz"),
        (1_000., "0.001000000 MHz"),
        (1_580., "0.001580000 MHz"),
        (1_000_000., "1 MHz"),
    ] {
        let selected = band(-100., width - 100.);
        let text = scale.band_texts(selected)[2].clone();
        assert_eq!(text, expected);
        let read = scale
            .band_in(&en(), selected, Field::BandWidth, &text)
            .unwrap();
        assert!((read.low() - selected.low()).abs() < 1e-9);
        assert!((read.high() - selected.high()).abs() < 1e-9);
    }
}

#[test]
fn a_width_draft_keeps_its_unit_when_reading_it_crosses_a_unit_boundary() {
    let scale = Scale {
        start: None,
        band: (-10e6, 10e6),
        ..scale(Mode::Seconds)
    };
    for (width, draft, expected_width) in [
        (2_000., "0.5", 600.),
        (2_000_000., "0.5", 600.),
        (500., "2.000", 2_001.),
    ] {
        let selected = band(0., width);
        let step_text = scale.band_step_text(selected, Field::BandWidth, draft);
        let read = scale
            .band_in(&en(), selected, Field::BandWidth, draft)
            .unwrap();
        assert_eq!(
            scale.band_step_in(&en(), read, Field::BandWidth, &step_text, 1),
            Some(band(0., expected_width))
        );
    }
}

#[test]
fn absolute_endpoints_use_localized_milliseconds_and_inverse_entry() {
    let scale = Scale {
        start: argand_core::RecordingTime::parse("2026-11-23T23:59:59.999Z"),
        rate: 1_000_000.,
        total: 10_000_000,
        ..scale(Mode::Clock)
    };
    let selected = span(1001, 2003);
    let texts = scale.time_texts(selected);
    assert_eq!(texts[0], "2026-11-24 00:00:00.000Z");
    assert_eq!(texts[1], "2026-11-24 00:00:00.001Z");
    for (locale, fraction) in [("en-US", "."), ("ru-RU", ",")] {
        let numbers = Numbers::new(locale);
        let text = format!("2026-11-24 00:00:00{fraction}002Z");
        assert_eq!(
            scale.time_in(&numbers, selected, Field::TimeEnd, &text),
            Some(span(1001, 3000))
        );
        let text = format!("2026-11-24 00:00:00{fraction}001Z");
        assert_eq!(
            scale.time_step_in(&numbers, selected, Field::TimeEnd, &text, 1),
            Some(span(1001, 3003))
        );
    }
}

#[test]
fn absolute_steps_use_milliseconds_and_relative_duration_units() {
    for mode in [Mode::Clock, Mode::Seconds, Mode::Samples] {
        let scale = Scale {
            start: argand_core::RecordingTime::parse("2026-11-23T23:59:59.999Z"),
            rate: 1_000_000.,
            total: 10_000_000,
            ..scale(mode)
        };
        let selected = span(1001, 10003);
        for (field, text) in Field::TIME.into_iter().zip(scale.time_texts(selected)) {
            let delta = if mode == Mode::Samples && field == Field::TimeLength {
                1
            } else {
                1000
            };
            let expected = match field {
                Field::TimeStart => span(1001 + delta, 10003),
                _ => span(1001, 10003 + delta),
            };
            assert_eq!(
                scale.time_step_in(&en(), selected, field, &text, 1),
                Some(expected),
                "{mode:?} {field:?} {text}"
            );
        }
    }
}

#[test]
fn changed_canonical_utc_drafts_step_their_fraction_in_comma_locales() {
    let scale = Scale {
        start: argand_core::RecordingTime::parse("2026-11-23T23:59:59.999Z"),
        rate: 1_000_000.,
        total: 2_000_000,
        ..scale(Mode::Clock)
    };
    let selected = span(1001, 10003);
    for locale in ["ru-RU", "de-DE"] {
        let numbers = Numbers::new(locale);
        for text in ["2026-11-24 00:00:00.001Z", "2026-11-24 00:00:00,001Z"] {
            let parsed = scale
                .time_in(&numbers, selected, Field::TimeEnd, text)
                .unwrap();
            assert_eq!(parsed, span(1001, 2000));
            assert_eq!(
                scale.time_step_in(&numbers, parsed, Field::TimeEnd, text, 1),
                Some(span(1001, 3000))
            );
        }
    }
}
