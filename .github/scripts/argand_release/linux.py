"""Debian and RPM packages from one installed file tree, built in clean containers."""

import os
from pathlib import Path
import shutil
import string
import subprocess
import tarfile
import tempfile

from . import (APP, COPYRIGHT, DESKTOP_ENTRY, ICONS, ICON_SIZES, IDENTIFIER, LINUX, MAINTAINER,
               REPOSITORY, ROOT, SCRIPTS, TEMPLATES, TEMPLATE_PLACE, check_version, description)
from .contents import documents, copy_template, write_build_info
from .third_party import licenses, rust_notices

# Pinned by digest, so a rebuilt image cannot change what a release is built and tested on.
UBUNTU = 'ubuntu:24.04@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391'
FEDORA = 'fedora:44@sha256:15da97ed9aa94dd3d92c3925eb89520f6c80e07ea7ee24cba848d1f8b6912b3e'
CONTAINER = SCRIPTS / 'argand_release' / 'container'
# Where the container scripts expect the repository and the mounted directories.
SOURCE, TREE, PACKAGES, OUT, WORK = '/src', '/tree', '/packages', '/out', '/work'


def deb_name(version):
    return f'{APP}_{version}_amd64.deb'


def rpm_name(version):
    return f'{APP}-{version}-1.x86_64.rpm'


def _icon(hicolor, folder, extension):
    directory = hicolor / folder / 'apps'
    directory.mkdir(parents=True)
    return directory / f'{IDENTIFIER}.{extension}'


def system_tree(binary_dir, tree, version, commit, notice_files, notice_inventory):
    """The installed tree under `/usr`: executable, desktop entry, icons, template, notices."""
    binary = binary_dir / APP
    if not binary.is_file():
        raise ValueError(f'missing executable {binary}')
    tree = Path(tree)
    (tree / 'usr/bin').mkdir(parents=True)
    shutil.copy2(binary, tree / 'usr/bin' / APP)
    applications = tree / 'usr/share/applications'
    applications.mkdir(parents=True)
    shutil.copyfile(DESKTOP_ENTRY, applications / DESKTOP_ENTRY.name)
    hicolor = tree / 'usr/share/icons/hicolor'
    for size in ICON_SIZES:
        shutil.copyfile(ICONS / f'argand-{size}.png', _icon(hicolor, f'{size}x{size}', 'png'))
    shutil.copyfile(ICONS / 'argand.svg', _icon(hicolor, 'scalable', 'svg'))
    copy_template(tree / 'usr')
    docs = tree / 'usr/share/doc' / APP
    docs.mkdir(parents=True)
    documents(docs, APP, notice_files, notice_inventory)
    # Beside the template, not among the documents: images and minimal systems
    # leave those out when they install a package.
    write_build_info(tree / 'usr' / TEMPLATE_PLACE.parent / 'BUILD-INFO.json', version, commit, LINUX, binary)
    return tree


def control(version, depends, installed_size):
    """A `DEBIAN/control` file. `installed_size` is in KiB."""
    return (f'Package: {APP}\nVersion: {version}\nArchitecture: amd64\n'
            f'Maintainer: {MAINTAINER}\nInstalled-Size: {installed_size}\nDepends: {depends}\n'
            f'Section: science\nPriority: optional\nHomepage: {REPOSITORY}\n'
            f'Description: {description()}\n'
            ' A spectrogram and waveform editor for recorded signals: it views,\n'
            ' navigates, edits and analyses real and complex I/Q captures.\n')


def copyright_file():
    """Debian's machine-readable copyright: the package under MIT, notices beside it."""
    body = '\n'.join(' ' + line if line else ' .' for line in (ROOT / 'LICENSE').read_text().splitlines())
    holder = COPYRIGHT.removeprefix('Copyright (c) ')
    return (f'Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/\n'
            f'Upstream-Name: Argand\nSource: {REPOSITORY}\n\n'
            f'Files: *\nCopyright: {holder}\nLicense: MIT\n'
            'Comment: The executable also contains third-party components. Their\n'
            ' names, versions, licenses and notice texts are under\n'
            ' /usr/share/doc/argand/licenses/rust/.\n\n'
            f'License: MIT\n{body}\n')


def _normalise_modes(tree):
    for path in tree.rglob('*'):
        mode = 0o755 if path.is_dir() or path == tree / 'usr/bin' / APP else 0o644
        path.chmod(mode)


def write_deb(tree, output, version, depends):
    """Add the package metadata to a staged tree and pack it with dpkg-deb.

    Runs inside the Ubuntu image, where `depends` comes from dpkg-shlibdeps.
    """
    tree = Path(tree)
    installed = sum(path.stat().st_size for path in tree.rglob('*') if path.is_file())
    debian = tree / 'DEBIAN'
    debian.mkdir()
    (debian / 'control').write_text(control(version, depends, (installed + 1023) // 1024))
    # Debian expects the copyright file among the documents, not with the control files.
    (tree / 'usr/share/doc' / APP / 'copyright').write_text(copyright_file())
    _normalise_modes(tree)
    subprocess.run(['dpkg-deb', '--root-owner-group', '--build', str(tree), str(output)], check=True)
    return Path(output)


def spec_text(version, declared):
    """The RPM spec with every value in place."""
    summary = f'{description()}. This package holds the upstream project\'s prebuilt release binary.'
    return string.Template((TEMPLATES / 'argand.spec').read_text()).substitute(
        VERSION=version, LICENSES=declared, URL=REPOSITORY, SUMMARY=description(), DESCRIPTION=summary)


def _root_owned(info):
    info.uid = info.gid = 0
    info.uname = info.gname = 'root'
    return info


def write_rpm(tree, output, version, declared):
    """Pack a staged tree with rpmbuild, which derives the library requirements.

    Runs inside the Fedora image.
    """
    tree = Path(tree)
    check_version(LINUX, version)
    # The Debian build adds its metadata to the tree it is given.
    if any(path.exists() for path in (tree / 'DEBIAN', tree / 'usr/share/doc' / APP / 'copyright')):
        raise ValueError('the tree holds the metadata of a Debian build; '
                         'stage the RPM from a tree of its own')
    with tempfile.TemporaryDirectory(prefix='argand-rpm-') as temp:
        top = Path(temp)
        for name in ('SOURCES', 'SPECS', 'BUILD', 'RPMS', 'SRPMS'):
            (top / name).mkdir()
        prefix = f'{APP}-{version}'
        archive = top / 'SOURCES' / f'{prefix}.tar.gz'
        with tarfile.open(archive, 'x:gz') as tar:
            # Only the installed tree.
            for path in sorted((tree / 'usr').rglob('*')):
                tar.add(path, arcname=f'{prefix}/' + path.relative_to(tree).as_posix(), filter=_root_owned)
            tar.add(ROOT / 'LICENSE', arcname=f'{prefix}/LICENSE', filter=_root_owned)
        spec = top / 'SPECS' / f'{APP}.spec'
        spec.write_text(spec_text(version, declared))
        subprocess.run(['rpmbuild', '--define', f'_topdir {top}', '-bb', str(spec)], check=True)
        shutil.copyfile(next((top / 'RPMS' / 'x86_64').glob(f'{prefix}-*.rpm')), output)
    return Path(output)


def container(image, script, *arguments, mounts=()):
    """Run a container script with the repository read-only and further directories mounted."""
    command = ['docker', 'run', '--rm', '-v', f'{ROOT}:{SOURCE}:ro',
               '-e', f'HOST_UID={os.getuid()}', '-e', f'HOST_GID={os.getgid()}']
    for host, point, mode in mounts:
        command += ['-v', f'{Path(host).resolve()}:{point}:{mode}']
    try:
        subprocess.run([*command, image, 'bash',
                        f'{SOURCE}/.github/scripts/argand_release/container/{script}', *map(str, arguments)],
                       check=True)
    except FileNotFoundError as error:
        raise RuntimeError('the Linux system packages are built and tested with Docker') from error


def build_both(tree, output, version, declared):
    """The `.deb` of a staged tree and its `.rpm`, each from its pinned image."""
    output = Path(output)
    # The Debian build writes its metadata into the tree it is given, so it
    # builds from a copy of its own: the RPM would otherwise ship Debian's
    # copyright file beside its own documents.
    with tempfile.TemporaryDirectory(prefix='argand-debian-') as temp:
        debian = shutil.copytree(tree, Path(temp) / 'tree')
        container(UBUNTU, 'deb.sh', SOURCE, TREE, f'{OUT}/{deb_name(version)}', version,
                  mounts=[(debian, TREE, 'rw'), (output, OUT, 'rw')])
    container(FEDORA, 'rpm.sh', SOURCE, TREE, f'{OUT}/{rpm_name(version)}', version, declared,
              mounts=[(tree, TREE, 'ro'), (output, OUT, 'rw')])
    return [output / deb_name(version), output / rpm_name(version)]


def build_system_packages(binary_dir, output, version, commit):
    """Build the `.deb` in the pinned Ubuntu image and the `.rpm` in the pinned Fedora one."""
    check_version(LINUX, version)
    notice_files, notice_inventory = rust_notices()
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='argand-system-') as temp:
        tree = system_tree(binary_dir, Path(temp) / 'tree', version, commit,
                           notice_files, notice_inventory)
        return build_both(tree, output, version, licenses(notice_inventory))
