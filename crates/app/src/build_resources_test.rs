#[path = "build_resources.rs"]
mod resources;

use std::path::Path;

use resources::{COPYRIGHT, PRODUCT_NAME, PUBLISHER, Version, resource_script};

const DESCRIPTION: &str = "Signal editor and analyzer for real and complex signals";

fn script() -> String {
    resource_script(
        Path::new("/build/dir/crates/app/assets/icons/argand.ico"),
        &Version {
            major: "0".into(),
            minor: "3".into(),
            patch: "4".into(),
        },
        DESCRIPTION,
    )
}

#[test]
fn the_icon_is_the_resource_the_window_class_loads() {
    assert!(script().contains(r#"1 ICON "\\build\\dir\\crates\\app\\assets\\icons\\argand.ico""#));
}

#[test]
fn both_version_fields_carry_the_package_version() {
    let script = script();
    assert!(script.contains("\nFILEVERSION 0, 3, 4, 0\nPRODUCTVERSION 0, 3, 4, 0\n"));
    assert!(script.contains("VALUE \"FileVersion\", \"0.3.4\\0\""));
    assert!(script.contains("VALUE \"ProductVersion\", \"0.3.4\\0\""));
}

#[test]
fn the_strings_name_the_product_as_the_running_application_does() {
    let script = script();
    assert_eq!(PRODUCT_NAME, crate::about::NAME);
    assert!(script.contains(&format!("VALUE \"ProductName\", \"{PRODUCT_NAME}\\0\"")));
    assert!(script.contains(&format!("VALUE \"FileDescription\", \"{DESCRIPTION}\\0\"")));
    assert!(script.contains("VALUE \"OriginalFilename\", \"argand.exe\\0\""));
}

#[test]
fn the_company_and_copyright_are_those_of_the_licence() {
    let script = script();
    assert!(include_str!("../../../LICENSE").contains(COPYRIGHT));
    assert!(
        COPYRIGHT
            .strip_suffix(PUBLISHER)
            .is_some_and(|rest| rest.ends_with(' '))
    );
    assert!(script.contains(&format!("VALUE \"CompanyName\", \"{PUBLISHER}\\0\"")));
    assert!(script.contains(&format!("VALUE \"LegalCopyright\", \"{COPYRIGHT}\\0\"")));
}
