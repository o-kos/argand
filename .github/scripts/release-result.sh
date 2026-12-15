#!/usr/bin/env bash
# Require every packaging platform to have succeeded, and the packaging
# workflow as a whole. A platform that was skipped, cancelled or never reported
# is not a packaged release. The outputs of a reused workflow are set even when
# one of its steps fails, so its own result is required beside them.
set -euo pipefail

if [ "$#" -ne 4 ]; then
    echo 'usage: release-result.sh <linux> <windows> <macos> <workflow>' >&2
    exit 2
fi

for subject in linux windows macos workflow; do
    result=$1
    shift
    if [ "$result" != success ]; then
        echo "error: packaging $subject is ${result:-absent}, expected success" >&2
        exit 1
    fi
done

echo 'Every packaging platform and the packaging workflow succeeded.'
