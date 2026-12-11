#!/usr/bin/env bash
# Require every packaging platform to have succeeded. A platform that was
# skipped, cancelled or never reported is not a packaged release.
set -euo pipefail

if [ "$#" -ne 3 ]; then
    echo 'usage: release-result.sh <linux> <windows> <macos>' >&2
    exit 2
fi

for platform in linux windows macos; do
    result=$1
    shift
    if [ "$result" != success ]; then
        echo "error: packaging $platform is ${result:-absent}, expected success" >&2
        exit 1
    fi
done

echo 'Every packaging platform succeeded.'
