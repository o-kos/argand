# Argand, from the project's prebuilt release. Expanded by package-release.py,
# which fills every dollar placeholder. Built only with rpmbuild in the pinned
# Fedora image.
%global _build_id_links none
%global debug_package %{nil}
# The executable is released already stripped; repacking must not alter it.
%global __os_install_post %{nil}

Name:           argand
Version:        $VERSION
Release:        1
Summary:        $SUMMARY
License:        $LICENSES
URL:            $URL
Source0:        argand-%{version}.tar.gz
ExclusiveArch:  x86_64
# Loaded at run time rather than linked, so the dependency generator cannot see them.
Requires:       vulkan-loader
Requires:       libwayland-client
Requires:       libwayland-cursor
Requires:       libwayland-egl
# The icons are installed into this theme.
Requires:       hicolor-icon-theme

%description
$DESCRIPTION

%prep
%setup -q

%build
# Nothing to compile: the archive holds the release executable.

%install
mkdir -p %{buildroot}
cp -a usr %{buildroot}/

%files
%license LICENSE
/usr/bin/argand
/usr/share/applications/io.github.o_kos.argand.desktop
/usr/share/argand/argand.toml
/usr/share/icons/hicolor/*/apps/io.github.o_kos.argand.png
/usr/share/icons/hicolor/scalable/apps/io.github.o_kos.argand.svg
/usr/share/doc/argand
