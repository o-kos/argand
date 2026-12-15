#!/usr/bin/env bash
# Install, start, upgrade and remove the Debian package on a clean Ubuntu.
# Runs in a fresh copy of the pinned image, so only what the package declares
# gets installed before the application is started.
#   deb-lifecycle.sh PACKAGES WORK OLDER NEWER
set -euo pipefail
packages=$1 work=$2 older=$3 newer=$4
export DEBIAN_FRONTEND=noninteractive
WORK=$work
# Own what this container writes, even when a check fails, so the host can remove its directory.
trap 'chown -R "$HOST_UID:$HOST_GID" "$work"' EXIT
# shellcheck source=common.sh
source /src/.github/scripts/argand_release/container/common.sh
package_dependencies() {
    dpkg-query -W -f='${Depends}' argand
}
software_vulkan_installed() {
    dpkg-query -W -f='${Status}\n' mesa-vulkan-drivers 2> /dev/null | grep -q 'install ok installed'
}

apt-get update -qq
# What a person has before any package operation. Written first, so that the
# first installation is checked against it too.
write_user_files
remember_test_stack
# Not quiet: an uninstallable dependency has to say which one it is.
apt-get install -y --no-install-recommends "$packages/argand_${older}_amd64.deb" desktop-file-utils python3
check_installed "$older"
check_user_files
remember_dependencies
check_test_stack_untouched

apt-get install -y --no-install-recommends "$packages/argand_${newer}_amd64.deb"
check_installed "$newer"
check_declares_the_same
check_test_stack_untouched
check_user_files

apt-get install -y --no-install-recommends xvfb xauth mesa-vulkan-drivers fonts-dejavu-core
start_under_xvfb
check_user_configuration
keep_session
apt-get purge -y -qq argand
check_removed
check_user_files
echo "Debian package lifecycle passed: $older to $newer"
