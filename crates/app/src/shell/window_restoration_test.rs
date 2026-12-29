use super::*;

#[cfg(target_os = "macos")]
#[test]
fn window_options_select_the_saved_display_and_keep_its_relative_rectangle() {
    let geometry = Geometry::new(40.0, 10.0, 1000.0, 700.0);
    let saved = Session {
        geometry: Some(geometry),
        display_uuid: Some("display-b".to_owned()),
        ..Session::default()
    };
    let displays = [
        Display::new(
            DisplayId::new(11),
            Geometry::new(0.0, 0.0, 1920.0, 1080.0),
            Some("display-a".to_owned()),
        ),
        Display::new(
            DisplayId::new(22),
            Geometry::new(0.0, 0.0, 1280.0, 720.0),
            Some("display-b".to_owned()),
        ),
    ];

    let options = window_options(&saved, &displays);

    assert!(options.display_id == Some(DisplayId::new(22)));
    assert!(options.window_bounds == Some(WindowBounds::Windowed(to_bounds(geometry))));
}

#[test]
fn window_options_keep_the_platform_fallback_without_a_matching_uuid() {
    let geometry = Geometry::new(40.0, 10.0, 1000.0, 700.0);
    let saved = Session {
        geometry: Some(geometry),
        display_uuid: Some("00000000-0000-0000-0000-000000000000".to_owned()),
        ..Session::default()
    };
    let displays = [Display::new(
        DisplayId::new(11),
        Geometry::new(0.0, 0.0, 1920.0, 1080.0),
        Some("display-a".to_owned()),
    )];

    let options = window_options(&saved, &displays);

    assert!(options.display_id.is_none());
    assert!(options.window_bounds == Some(WindowBounds::Windowed(to_bounds(geometry))));
    assert!(
        options.inactive_frame_interval.is_none(),
        "interactive Wayland resize grabs must not be throttled to the inactive 30 fps cap"
    );
}
