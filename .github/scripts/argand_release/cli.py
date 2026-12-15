"""Command line of the release packaging."""

import argparse
from pathlib import Path

from . import LINUX, MACOS, ROOT, TARGETS, WINDOWS, description, run, version
from . import installer, linux, macos, portable, release_set


def head():
    return run('git', '-C', str(ROOT), 'rev-parse', 'HEAD')


def package(args):
    """Every artifact of one target, from the binaries built for it."""
    current = version()
    commit = args.commit or head()
    if args.target == MACOS:
        return [macos.build_app(args.binary_dir, args.output, current, commit)]
    archives = portable.package(args.binary_dir, args.output, args.target, current, commit)
    if args.target == WINDOWS:
        archives.append(installer.build_installer(args.binary_dir, args.output, current, commit))
    if args.target == LINUX:
        archives += linux.build_system_packages(args.binary_dir, args.output, current, commit)
    return archives


def verify_release(args):
    for path in release_set.verify(args.dist, version()):
        print(path)


def deb(args):
    print(linux.write_deb(args.tree, args.output, args.version, args.depends))


def rpm(args):
    print(linux.write_rpm(args.tree, args.output, args.version, args.licenses))


def main():
    parser = argparse.ArgumentParser(
        description=f'Package the trusted release builds of Argand, the {description()}.')
    commands = parser.add_subparsers(dest='command', required=True)

    release = commands.add_parser('package', help='every artifact of one target')
    release.add_argument('--binary-dir', type=Path, required=True)
    release.add_argument('--output', type=Path, required=True, help='new directory, never overwritten')
    release.add_argument('--target', choices=TARGETS, required=True)
    release.add_argument('--commit', help='defaults to the checkout\'s HEAD')
    release.set_defaults(run=package)

    verify = commands.add_parser('verify-release', help='require exactly the complete release')
    verify.add_argument('--dist', type=Path, required=True)
    verify.set_defaults(run=verify_release)

    system = commands.add_parser('deb', help='inside the Ubuntu image: pack a staged tree')
    system.add_argument('--tree', type=Path, required=True)
    system.add_argument('--output', type=Path, required=True)
    system.add_argument('--version', required=True)
    system.add_argument('--depends', required=True)
    system.set_defaults(run=deb)

    system = commands.add_parser('rpm', help='inside the Fedora image: pack a staged tree')
    system.add_argument('--tree', type=Path, required=True)
    system.add_argument('--output', type=Path, required=True)
    system.add_argument('--version', required=True)
    system.add_argument('--licenses', required=True)
    system.set_defaults(run=rpm)

    args = parser.parse_args()
    for path in args.run(args) or []:
        print(path)


if __name__ == '__main__':
    main()
