//! Package and source identity of the running binary.

pub const NAME: &str = "Argand";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
pub const HASH: &str = env!("ARGAND_GIT_HASH");
pub const DATE: &str = env!("ARGAND_GIT_DATE");
pub const TAG: &str = env!("ARGAND_GIT_TAG");

pub fn display_date(date: &str) -> &str {
    let candidate = date.split_once('T').map_or(date, |(day, _)| day);
    let bytes = candidate.as_bytes();
    let is_iso_date = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
    if is_iso_date { candidate } else { date }
}

pub fn display_tag<'a>(tag: &'a str, version: &str) -> Option<&'a str> {
    if tag.is_empty()
        || matches!(tag, "untagged" | "unavailable")
        || tag == version
        || tag.strip_prefix(['v', 'V']) == Some(version)
    {
        return None;
    }
    Some(tag)
}

#[cfg(test)]
#[path = "build_metadata_test.rs"]
mod tests;

#[cfg(test)]
#[path = "build_resources_test.rs"]
mod resources_tests;
