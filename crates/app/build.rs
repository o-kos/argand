#[path = "src/build_metadata.rs"]
mod build_metadata;
#[cfg(windows)]
#[path = "src/build_resources.rs"]
mod build_resources;

#[path = "../../tools/gpui-sdk/build_support.rs"]
mod sdk;

fn main() {
    sdk::configure();
    let manifest =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    let root = manifest.join("../..");
    let metadata = build_metadata::read(&root);
    for path in build_metadata::inputs(&root) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    for (name, value) in [
        ("HASH", metadata.hash),
        ("DATE", metadata.date),
        ("TAG", metadata.tag),
    ] {
        println!("cargo:rustc-env=ARGAND_GIT_{name}={value}");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Windows reads an application's icon and version from its executable,
        // and nothing else supplies them there. The compiler of the resources
        // is a dependency of a build on Windows, where it runs.
        #[cfg(not(windows))]
        panic!("the Windows resources are embedded by a build on Windows");
        #[cfg(windows)]
        embed_windows_resources(&manifest);
    }
}

/// Windows reads an application's icon and version from its executable, and
/// nothing else supplies them there.
#[cfg(windows)]
fn embed_windows_resources(manifest: &std::path::Path) {
    let script =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("argand.rc");
    let text = build_resources::resource_script(
        &manifest.join("assets").join("icons").join("argand.ico"),
        &package_version(),
        &std::env::var("CARGO_PKG_DESCRIPTION").unwrap_or_default(),
    );
    if let Err(error) = std::fs::write(&script, text) {
        panic!("cannot write {}: {error}", script.display());
    }
    let compiled = embed_resource::compile(&script, embed_resource::NONE).manifest_required();
    if let Err(failure) = compiled {
        panic!("cannot compile the Windows resources: {failure}");
    }
}

/// The three numeric parts of the package version, as Cargo reports them.
#[cfg(windows)]
fn package_version() -> build_resources::Version {
    let part = |name: &str| std::env::var(format!("CARGO_PKG_VERSION_{name}")).unwrap_or_default();
    build_resources::Version {
        major: part("MAJOR"),
        minor: part("MINOR"),
        patch: part("PATCH"),
    }
}
