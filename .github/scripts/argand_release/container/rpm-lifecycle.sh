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
package_dependencies() {
    rpm -q --requires argand
}
software_vulkan_installed() {
    rpm -q mesa-vulkan-drivers > /dev/null 2>&1
}
# Weak dependencies stay out. Installed by default, they would bring what the
# package merely recommends before the application is started.
strict=--setopt=install_weak_deps=False

# A base image is not assumed to hold the interpreter or the file tools the checks run.
# What a person has before any package operation is written first, so that the
# first installation is checked against it too.
write_user_files
remember_test_stack
dnf install -y -q "$strict" "$packages/argand-${older}-1.x86_64.rpm" desktop-file-utils python3 diffutils findutils
check_installed "$older"
check_user_files
remember_dependencies
check_test_stack_untouched

dnf install -y -q "$strict" "$packages/argand-${newer}-1.x86_64.rpm"
check_installed "$newer"
check_declares_the_same
check_test_stack_untouched
check_user_files

dnf install -y -q "$strict" xorg-x11-server-Xvfb xorg-x11-xauth mesa-vulkan-drivers dejavu-sans-fonts
start_under_xvfb
check_user_configuration
keep_session
dnf remove -y -q argand
check_removed
check_user_files
echo "RPM package lifecycle passed: $older to $newer"
