#!/usr/bin/env python3
"""Install, start, upgrade and uninstall the packaged release on this system."""
import argparse
from pathlib import Path

from argand_release import lifecycle

CHECKS = {'linux': lifecycle.linux_packages, 'windows': lifecycle.windows_installer,
          'macos': lifecycle.macos_bundle}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('platform', choices=CHECKS)
    parser.add_argument('--dist', type=Path, required=True, help='directory the release was packaged into')
    parser.add_argument('--binary-dir', type=Path, required=True, help='directory the release was built into')
    args = parser.parse_args()
    CHECKS[args.platform](args.dist, args.binary_dir)


if __name__ == '__main__':
    main()
