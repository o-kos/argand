#!/usr/bin/env bash
# Build one RPM package from a staged file tree. Runs inside the pinned Fedora
# image, where rpmbuild derives the library requirements from the executable.
#   rpm.sh SOURCE TREE OUTPUT VERSION LICENSES
set -euo pipefail
source=$1 tree=$2 output=$3 version=$4 licenses=$5
# Own what this container writes, even when the build fails, so the host can remove its directory.
trap 'chown -R "$HOST_UID:$HOST_GID" "$output"' EXIT

dnf install -y -q python3 rpm-build
python3 "$source/.github/scripts/package-release.py" rpm \
    --tree "$tree" --output "$output" --version "$version" --licenses "$licenses"
