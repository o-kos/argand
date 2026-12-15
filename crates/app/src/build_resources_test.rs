#[path = "build_resources.rs"]
mod resources;

use std::path::Path;

use resources::{COPYRIGHT, PRODUCT_NAME, PUBLISHER, Version, resource_script};

const DESCRIPTION: &str = "Signal editor and analyzer for real and complex signals";

fn version() -> Version {
    Version {
        major: "0".into(),
        minor: "3".into(),
        patch: "4".into(),
    }
}

fn script() -> String {
    script_for(Path::new("/build/dir/crates/app/assets/icons/argand.ico"))
}

fn script_for(icon: &Path) -> String {
    resource_script(icon, &version(), DESCRIPTION)
}

#[test]
fn the_icon_is_the_resource_the_window_class_loads() {
    assert!(script().contains(r#"1 ICON "\\build\\dir\\crates\\app\\assets\\icons\\argand.ico""#));
}

#[test]
fn the_path_of_the_icon_is_read_in_the_code_page_it_is_written_in() {
    // A checkout path may hold characters outside the code page of the machine
    // that builds. Without the declaration the compiler reads the file in that
    // code page, and looks for the icon somewhere else.
    let script = script_for(Path::new("/сборка/crates/app/assets/icons/argand.ico"));
    assert!(script.contains("\n#pragma code_page(65001)\n"));
    assert!(
        script.contains(r#"1 ICON "\\сборка\\crates\\app\\assets\\icons\\argand.ico""#),
        "{script}"
    );
}

/// Compiles a script for an icon under a path that the code page of a Windows
/// runner cannot hold, with the compiler that built this test's own executable.
#[cfg(windows)]
#[test]
fn the_resource_compiler_finds_an_icon_outside_the_ansi_code_page() {
    use std::process::Command;

    let Some(compiler) = resource_compiler() else {
        eprintln!(
            "no resource compiler of the Windows SDK was found, so the script is not compiled"
        );
        return;
    };
    let scratch = std::env::temp_dir().join(format!("argand-resources-{}", std::process::id()));
    let folder = scratch.join("сборка");
    std::fs::create_dir_all(&folder).expect("a scratch directory");
    let manifest =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets it"));
    let icon = folder.join("argand.ico");
    std::fs::copy(manifest.join("assets/icons/argand.ico"), &icon).expect("the icon");
    let script = folder.join("argand.rc");
    std::fs::write(&script, script_for(&icon)).expect("the script");
    let output = folder.join("argand.res");
    let status = Command::new(compiler)
        .arg("/fo")
        .arg(&output)
        .arg(&script)
        .status()
        .expect("the resource compiler starts");
    let resource_written = output.is_file();
    let _ = std::fs::remove_dir_all(&scratch);
    assert!(
        status.success() && resource_written,
        "the resource compiler did not find the icon: {status}"
    );
}

/// The resource compiler of the newest Windows SDK installed in its usual place.
#[cfg(windows)]
fn resource_compiler() -> Option<std::path::PathBuf> {
    let binaries = std::path::PathBuf::from(std::env::var_os("ProgramFiles(x86)")?)
        .join("Windows Kits")
        .join("10")
        .join("bin");
    let mut found: Vec<std::path::PathBuf> = std::fs::read_dir(binaries)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("x64").join("rc.exe"))
        .filter(|path| path.is_file())
        .collect();
    found.sort();
    found.pop()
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
