#!/usr/bin/env bash
# Install, start, upgrade and remove the RPM package on a clean Fedora.
# Runs in a fresh copy of the pinned image, so only what the package requires
# gets installed before the application is started.
#   rpm-lifecycle.sh PACKAGES WORK OLDER NEWER
set -euo pipefail
packages=$1 work=$2 older=$3 newer=$4
WORK=$work
# Own what this container writes, even when a check fails, so the host can remove its directory.
trap 'chown -R "$HOST_UID:$HOST_GID" "$work"' EXIT
# shellcheck source=common.sh
source /src/.github/scripts/argand_release/container/common.sh

# A base image is not assumed to hold the interpreter or the file tools the checks run.
dnf install -y -q "$packages/argand-${older}-1.x86_64.rpm" desktop-file-utils python3 diffutils findutils
check_installed "$older"
write_user_files

dnf install -y -q "$packages/argand-${newer}-1.x86_64.rpm"
check_installed "$newer"
check_user_files

dnf install -y -q xorg-x11-server-Xvfb xorg-x11-xauth mesa-vulkan-drivers dejavu-sans-fonts
start_under_xvfb
check_user_configuration

dnf remove -y -q argand
check_removed
check_user_kept
echo "RPM package lifecycle passed: $older to $newer"
