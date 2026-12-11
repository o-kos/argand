#!/usr/bin/env bash
# Build one Debian package from a staged file tree. Runs inside the pinned
# Ubuntu image, where dpkg-shlibdeps can see the libraries the binary links.
#   deb.sh SOURCE TREE OUTPUT VERSION
set -euo pipefail
source=$1 tree=$2 output=$3 version=$4
export DEBIAN_FRONTEND=noninteractive
# Own what this container writes, even when the build fails, so the host can remove its directory.
trap 'chown -R "$HOST_UID:$HOST_GID" "$output" "$tree/DEBIAN" 2> /dev/null || true' EXIT

apt-get update -qq
# The libraries the executable links, so dpkg-shlibdeps can name their packages.
apt-get install -y -qq --no-install-recommends python3 dpkg-dev \
    libasound2t64 libfontconfig1 libvulkan1 libwayland-client0 libxcb1 libxkbcommon0 libxkbcommon-x11-0

# dpkg-shlibdeps reads the dependencies from a source package's control file.
# Its --package option is newer than the Ubuntu release this runs on.
work=$(mktemp -d)
mkdir "$work/debian"
printf 'Source: argand\n\nPackage: argand\nArchitecture: any\nDepends: ${shlibs:Depends}\nDescription: dependency lookup for the staged tree\n' \
    > "$work/debian/control"
# A library without dependency information fails here rather than at installation.
status=0
depends=$(cd "$work" && dpkg-shlibdeps -O "$tree/usr/bin/argand" 2> "$work/shlibdeps.log" \
    | sed -n 's/^shlibs:Depends=//p') || status=$?
if [ "$status" -ne 0 ] || [ -z "$depends" ]; then
    cat "$work/shlibdeps.log" >&2
    echo "dpkg-shlibdeps could not derive the dependencies of the staged executable" >&2
    exit 1
fi
# Loaded at run time rather than linked: the Vulkan loader and Wayland. The
# icons are installed into the hicolor theme.
depends="$depends, libvulkan1, libwayland-client0, libwayland-cursor0, libwayland-egl1, hicolor-icon-theme"

python3 "$source/.github/scripts/package-release.py" deb \
    --tree "$tree" --output "$output" --version "$version" --depends "$depends"
