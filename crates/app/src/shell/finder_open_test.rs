use std::path::PathBuf;

use super::first_local_file;

#[test]
fn it_uses_the_first_local_file_with_its_decoded_path() {
    let urls = [
        "https://example.test/recording.wav",
        "file://elsewhere.test/recording.wav",
        "file://localhost/tmp/RF%20%25%20%23%20%D1%82.flac",
        "file:///tmp/other.flac",
    ]
    .map(str::to_owned);

    assert_eq!(
        first_local_file(&urls),
        Some(PathBuf::from("/tmp/RF % # т.flac"))
    );
}

#[test]
fn malformed_or_nonlocal_requests_do_not_open_a_file() {
    let urls = [
        "/tmp/not-a-url.flac",
        "file:///tmp/recording.flac?query",
        "file:///tmp/recording.flac#fragment",
        "file://elsewhere.test/recording.wav",
    ]
    .map(str::to_owned);

    assert_eq!(first_local_file(&urls), None);
}
