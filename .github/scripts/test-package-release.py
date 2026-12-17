"""Validate release packaging without compiling Rust or starting a GUI."""
import contextlib
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import unittest
from unittest.mock import MagicMock, call, patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))

from argand_release import (APP, CLI, COPYRIGHT, DESKTOP_ENTRY, IDENTIFIER, LINUX, MACOS,  # noqa: E402
                            NAME, PUBLISHER, ROOT, TEMPLATE, TEMPLATE_PLACE, WINDOWS, description,
                            version)
from argand_release import installer, lifecycle, linux, macos, pe, portable, release_set  # noqa: E402
from argand_release import third_party  # noqa: E402

SCRIPTS = Path(__file__).resolve().parent
LINUX_BINARY = 'needs /bin/true on a POSIX system'
POSIX = 'needs POSIX shell scripts'
DPKG = 'needs dpkg-deb'


def resource_section(types):
    """A `.rsrc` section at RVA 0x2000 holding `{type: {identifier: bytes}}`, one language each."""
    types = sorted((kind, sorted(identifiers.items())) for kind, identifiers in types.items())
    directory = lambda count: struct.pack('<IIHHHH', 0, 0, 0, 0, 0, count)
    # Directory levels precede the data entries, which precede the resources themselves.
    level2 = [(directory(len(identifiers)), 16 + 8 * len(identifiers))
              for _, identifiers in types]
    leaves = sum(len(identifiers) for _, identifiers in types)
    level2_at = 16 + 8 * len(types)
    level3_at = level2_at + sum(size for _, size in level2)
    data_at = level3_at + 24 * leaves
    blob_at = data_at + 16 * leaves
    section = directory(len(types))
    at = level2_at
    for index, (kind, _) in enumerate(types):
        section += struct.pack('<II', kind, 0x80000000 | at)
        at += level2[index][1]
    at = level3_at
    for (header, _), (_, identifiers) in zip(level2, types):
        section += header
        for identifier, _ in identifiers:
            section += struct.pack('<II', identifier, 0x80000000 | at)
            at += 24
    entries, blobs = b'', b''
    for _, identifiers in types:
        for _, blob in identifiers:
            section += directory(1)
            section += struct.pack('<II', 0x409, data_at + len(entries))
            entries += struct.pack('<IIII', 0x2000 + blob_at + len(blobs), len(blob), 0, 0)
            blobs += blob
    return section + entries + blobs


def version_node(key, value=None, *children):
    """One node of a VERSIONINFO resource, laid out as a resource compiler writes it."""
    text = isinstance(value, str)
    stored = value.encode('utf-16-le') + b'\0\0' if text else value or b''
    counted = len(value) + 1 if text else len(stored)
    head = struct.pack('<HHH', 0, counted, int(text)) + key.encode('utf-16-le') + b'\0\0'
    head += b'\0' * (-len(head) & 3)
    body = stored + b''.join(children)
    # A string's length leaves its trailing alignment out; a block's includes its children.
    padding = b'\0' * (-len(body) & 3) if not children else b''
    return struct.pack('<HHH', len(head) + len(body), counted, int(text)) + head[6:] + body + padding


def version_resource(version, strings):
    """The VERSIONINFO resource of a release: its fixed numbers and its string table."""
    major, minor, patch = map(int, version.split('.'))
    upper, lower = major << 16 | minor, patch << 16
    fixed = struct.pack('<13I', 0xFEEF04BD, 0x10000, upper, lower, upper, lower,
                        0x3F, 0, 0x40004, 1, 0, 0, 0)
    table = version_node('040904b0', None,
                         *(version_node(key, value) for key, value in strings.items()))
    return version_node('VS_VERSION_INFO', fixed,
                        version_node('StringFileInfo', None, table),
                        version_node('VarFileInfo', None, version_node('Translation', b'\t\x04\xb0\x04')))


def release_strings(version):
    return {'CompanyName': PUBLISHER, 'FileDescription': description(), 'FileVersion': version,
            'InternalName': APP, 'LegalCopyright': COPYRIGHT, 'OriginalFilename': f'{APP}.exe',
            'ProductName': NAME, 'ProductVersion': version}


def icon_resources(sizes=(16, 24, 32, 48, 64, 128, 256)):
    """An icon group with identifier 1 and the images it refers to."""
    images = {identifier: b'\x89PNG' + bytes([identifier]) * 32 for identifier in range(1, len(sizes) + 1)}
    group = struct.pack('<HHH', 0, 1, len(sizes)) + b''.join(
        struct.pack('<BBBBHHIH', size % 256, size % 256, 0, 0, 1, 32, len(image), identifier)
        for size, (identifier, image) in zip(sizes, images.items()))
    return {pe.RT_ICON: images, pe.RT_GROUP_ICON: {1: group}}


def release_resources(version, **strings):
    return {pe.RT_VERSION: {1: version_resource(version, release_strings(version) | strings)},
            **icon_resources()}


def pe_fixture(dll, delay=False, resources=None):
    """A minimal x86-64 PE32+ file: one import table, and a resource section when given."""
    data = bytearray(0x800)
    data[:2] = b'MZ'
    struct.pack_into('<I', data, 0x3c, 128)
    data[128:132] = b'PE\0\0'
    struct.pack_into('<HH', data, 132, 0x8664, 2 if resources is not None else 1)
    struct.pack_into('<H', data, 148, 240)
    struct.pack_into('<H', data, 152, 0x20b)
    struct.pack_into('<II', data, 264 + (13 if delay else 1) * 8, 0x1000, 64)
    struct.pack_into('<IIII', data, 400, 512, 0x1000, 512, 512)
    if delay:
        struct.pack_into('<II', data, 512, 1, 0x1080)
    else:
        struct.pack_into('<I', data, 524, 0x1080)
    encoded = dll.encode('ascii') + b'\0'
    data[640:640 + len(encoded)] = encoded
    if resources is not None:
        section = resource_section(resources)
        data += section
        data[432:440] = b'.rsrc\0\0\0'
        struct.pack_into('<IIII', data, 440, len(section), 0x2000, len(section), 0x800)
        struct.pack_into('<II', data, 264 + 2 * 8, 0x2000, len(section))
    return data


def binaries(directory, resources=None, windows=False):
    """Two programs standing in for the release build: `argand` and `aspec`."""
    directory.mkdir(parents=True, exist_ok=True)
    for product in (APP, CLI):
        if windows:
            (directory / f'{product}.exe').write_bytes(
                pe_fixture('KERNEL32.dll', resources=resources if product == APP else None))
        else:
            shutil.copy2('/bin/true', directory / product)
    return directory


def fixture_notices():
    lucide = SCRIPTS / 'fixtures' / 'LICENSE-LUCIDE'
    files = [(Path('gpui-kit-assets-1.0.0/LICENSE-LUCIDE'), lucide),
             (Path('gpui-kit-1.0.0/LICENSE'), SCRIPTS / 'notices' / 'gpui-kit-1.0.0.LICENSE'),
             (Path('taffy-0.16.1/LICENSE'), SCRIPTS / 'notices' / 'taffy-0.16.1.LICENSE')]
    inventory = [{'name': 'gpui-kit-assets', 'version': '1.0.0', 'license': 'ISC AND MIT'},
                 {'name': 'gpui-kit', 'version': '1.0.0', 'license': 'Apache-2.0'}]
    return files, inventory


class PackagingTests(unittest.TestCase):
    def setUp(self):
        for patcher in (patch.object(portable, 'rust_notices', return_value=fixture_notices()),):
            patcher.start()
            self.addCleanup(patcher.stop)

    def test_locked_asset_and_dependency_notices_are_collected(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            packages = []
            for name in ('gpui-kit-assets', 'gpui-component'):
                package = root / 'registry/src/fixture' / (name + '-1.0.0')
                package.mkdir(parents=True)
                (package / 'Cargo.toml').write_text(
                    '[package]\nlicense = "Apache-2.0"\n' if name == 'gpui-component' else '[package]\nlicense = "MIT"\n')
                archive = root / 'registry/cache/fixture' / (name + '-1.0.0.crate')
                archive.parent.mkdir(parents=True, exist_ok=True)
                archive.write_bytes(b'fixture package archive')
                checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
                if name == 'gpui-kit-assets':
                    shutil.copyfile(SCRIPTS / 'fixtures' / 'LICENSE-LUCIDE', package / 'LICENSE-LUCIDE')
                else:
                    shutil.copyfile(SCRIPTS / 'notices' / 'gpui-kit-1.0.0.LICENSE', package / 'LICENSE')
                packages.append({'name': name, 'version': '1.0.0', 'source': 'registry+fixture',
                                 'checksum': checksum})
            (root / 'Cargo.lock').write_text(''.join(
                '[[package]]\n' + ''.join(f'{key} = "{value}"\n' for key, value in entry.items())
                for entry in packages))
            with patch.object(third_party, 'ROOT', root):
                files, inventory = third_party.rust_notices(root)
                paths = {relative.as_posix(): source for relative, source in files}
                lucide = paths['gpui-kit-assets-1.0.0/LICENSE-LUCIDE'].read_text()
                self.assertIn('Lucide Icons and Contributors', lucide)
                self.assertIn('Cole Bemis', lucide)
                self.assertTrue(any(entry['name'] == 'gpui-component' for entry in inventory))
                self.assertIn('gpui-component-1.0.0/LICENSE', paths)
                archive.write_bytes(b'wrong archive')
                with self.assertRaisesRegex(ValueError, 'checksum mismatch'):
                    third_party.rust_notices(root)
                archive.write_bytes(b'fixture package archive')
                (root / 'registry/src/fixture/gpui-kit-assets-1.0.0/LICENSE-LUCIDE').unlink()
                with self.assertRaisesRegex(ValueError, 'missing locked GPUI'):
                    third_party.rust_notices(root)
                self.assertEqual(third_party.licenses(fixture_notices()[1]), 'Apache-2.0 AND ISC AND MIT')

    def test_supplemental_notice_for_published_crate_without_license(self):
        with (ROOT / 'Cargo.lock').open('rb') as locked:
            packages = {item['name']: item for item in tomllib.load(locked)['package']}
        cases = [
            ('taffy', 'd0ab9cf7344d702d2d24774d31e5237bde989c14', '0.16.2',
             ('Copyright (c) 2018 Visly Inc.', 'Copyright (c) 2026 Taffy Authors')),
            ('gpui-kit', '9c586e3a6ee147841a75aed97a33dcc8f47a870f', '1.0.1',
             ('Apache License', 'Version 2.0, January 2004')),
        ]
        for crate_name, sha1, other_version, needles in cases:
            with self.subTest(crate_name), tempfile.TemporaryDirectory() as temp:
                package = packages[crate_name]
                source = Path(temp)
                vcs = source / '.cargo_vcs_info.json'
                vcs.write_text(json.dumps({'git': {'sha1': sha1}}))
                self.assertFalse((source / 'LICENSE').exists())
                notices = third_party.supplemental_notices(package, source)
                license_file = next(path for relative, path in notices if relative.name == 'LICENSE')
                text = license_file.read_text()
                for needle in needles:
                    self.assertIn(needle, text)
                self.assertEqual(third_party.supplemental_notices(dict(package, version=other_version), source), [])
                with self.assertRaisesRegex(ValueError, 'package mismatch'):
                    third_party.supplemental_notices(dict(package, checksum='incorrect'), source)
                vcs.write_text('{"git":{"sha1":"incorrect"}}')
                with self.assertRaisesRegex(ValueError, 'revision mismatch'):
                    third_party.supplemental_notices(package, source)

    # What every release artifact ships byte for byte. The notices are pinned by
    # their digests in `third_party.py`.
    SHIPPED = ('.github/scripts/notices/taffy-0.16.1.LICENSE',
               '.github/scripts/notices/gpui-kit-1.0.0.LICENSE',
               'README.md', 'LICENSE', 'CHANGELOG.md', 'crates/app/assets/argand.toml')

    def test_files_shipped_in_artifacts_keep_their_bytes_through_a_windows_checkout(self):
        # A checkout that converts line endings would otherwise put CRLF into
        # what the other platforms ship with LF.
        original = {relative: (ROOT / relative).read_bytes() for relative in self.SHIPPED}
        self.assertEqual(hashlib.sha256(original[self.SHIPPED[0]]).hexdigest(),
                         'f97daf1a0124413dccf399a4e6626b4b74acd05282f80b6d64ac82225650b77a')
        self.assertEqual(hashlib.sha256(original[self.SHIPPED[1]]).hexdigest(),
                         'd1b0449e5478c574ba4f686c2656df7fe77d66821a61f8b6ed3378a58ed9a811')
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)

            def git(*args):
                return subprocess.run(['git', '-C', str(root), *args], check=True,
                                      text=True, capture_output=True)

            def checkout():
                """Take every file out of the index again, with the attributes in force."""
                for relative in self.SHIPPED:
                    (root / relative).unlink()
                git('checkout-index', '--all')

            git('init', '--quiet')
            git('config', 'core.autocrlf', 'true')
            for relative, data in original.items():
                (root / relative).parent.mkdir(parents=True, exist_ok=True)
                (root / relative).write_bytes(data)
                git('add', '--', relative)
            checkout()
            for relative in self.SHIPPED:
                self.assertNotEqual((root / relative).read_bytes(), original[relative], relative)
            shutil.copyfile(ROOT / '.gitattributes', root / '.gitattributes')
            git('add', '--', '.gitattributes')
            checkout()
            for relative in self.SHIPPED:
                with self.subTest(relative):
                    self.assertEqual((root / relative).read_bytes(), original[relative])
            attributes = git('check-attr', 'text', 'eol', '--', *self.SHIPPED).stdout
            self.assertEqual(attributes.count('text: set'), len(self.SHIPPED))
            self.assertEqual(attributes.count('eol: lf'), len(self.SHIPPED))

    def test_pe_imports_accept_os_and_reject_non_os_in_both_tables(self):
        with tempfile.TemporaryDirectory() as temp:
            binary = Path(temp) / 'fixture.exe'
            for delay in (False, True):
                for name in ('KERNEL32.dll', 'gdiplus.dll', 'icuin.dll', 'icuuc.dll',
                             'api-ms-win-core-synch-l1-2-0.dll'):
                    binary.write_bytes(pe_fixture(name, delay))
                    self.assertEqual(pe.check_windows(binary), [name.lower()])
                for name in ('VCRUNTIME140.dll', 'MSVCP140.dll', 'gpui_kit_sdk.dll'):
                    binary.write_bytes(pe_fixture(name, delay))
                    with self.assertRaisesRegex(ValueError, 'non-OS DLL'):
                        pe.check_windows(binary)

    def test_pe_rejection_includes_all_sorted_actual_imports(self):
        imports = {'kernel32.dll', 'gdiplus.dll', 'icuuc.dll', 'icuin.dll',
                   'vcruntime140.dll', 'gpui_kit_sdk.dll', 'msvcp140.dll'}
        with patch.object(pe, 'windows_imports', return_value=imports):
            with self.assertRaises(ValueError) as failure:
                pe.check_windows(Path('fixture.exe'))
        message = str(failure.exception)
        self.assertIn('requires non-OS DLL ', message)
        self.assertIn('use a static CRT build; all PE imports: ', message)
        self.assertEqual(message.split('all PE imports: ', 1)[1], ', '.join(sorted(imports)))

    def test_windows_resources_are_read_and_a_wrong_executable_is_refused(self):
        with tempfile.TemporaryDirectory() as temp:
            binary = Path(temp) / 'argand.exe'
            binary.write_bytes(pe_fixture('KERNEL32.dll', resources=release_resources('0.2.0')))
            resources = pe.check_windows_resources(binary, '0.2.0')
            self.assertEqual(resources['file_version'], (0, 2, 0, 0))
            self.assertEqual(resources['strings']['ProductName'], NAME)
            self.assertIn(256, resources['icon_sizes'])
            for name, wrong, complaint in (
                    ('no-icon', {pe.RT_VERSION: {1: version_resource('0.2.0', release_strings('0.2.0'))}},
                     'no icon group with identifier 1'),
                    ('no-version', icon_resources(), 'no version resource'),
                    ('other-version', release_resources('0.3.0'), 'file_version is (0, 3, 0, 0)'),
                    ('other-name', release_resources('0.2.0', ProductName='argand'), "ProductName is 'argand'"),
                    ('small-icons', {**release_resources('0.2.0'),
                                     **icon_resources((16, 32))}, 'icon sizes are [16, 32]')):
                complaint = re.escape(complaint)
                with self.subTest(name):
                    binary.write_bytes(pe_fixture('KERNEL32.dll', resources=wrong))
                    with self.assertRaisesRegex(ValueError, complaint):
                        pe.check_windows_resources(binary, '0.2.0')
            binary.write_bytes(pe_fixture('KERNEL32.dll'))
            with self.assertRaisesRegex(ValueError, 'no version resource'):
                pe.check_windows_resources(binary, '0.2.0')

    def test_windows_archives_keep_names_and_identity(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            archives = portable.package(binaries(root / 'build with spaces', release_resources('0.2.0'),
                                                 windows=True),
                                         root / 'output', WINDOWS, '0.2.0', 'fixture-commit', smoke=False)
            for product, archive in zip((APP, CLI), archives):
                self.assertEqual(archive.name, f'{product}-v0.2.0-{WINDOWS}.zip')
                with zipfile.ZipFile(archive) as zipped:
                    stem = archive.stem
                    self.assertIn(f'{stem}/{product}.exe', zipped.namelist())
                    self.assertIn(f'{stem}/licenses/rust/INDEX.json', zipped.namelist())
                    lucide = zipped.read(f'{stem}/licenses/rust/gpui-kit-assets-1.0.0/LICENSE-LUCIDE').decode()
                    self.assertIn('Lucide Icons and Contributors', lucide)
                    self.assertIn('Cole Bemis', lucide)
                    kit = zipped.read(f'{stem}/licenses/rust/gpui-kit-1.0.0/LICENSE').decode()
                    self.assertIn('Apache License', kit)
                    taffy = zipped.read(f'{stem}/licenses/rust/taffy-0.16.1/LICENSE').decode()
                    self.assertIn('2018 Visly Inc.', taffy)
                    self.assertIn('2026 Taffy Authors', taffy)
                    if product == CLI:
                        font = zipped.read(f'{stem}/licenses/DejaVuSans.LICENSE').decode()
                        self.assertIn('Bitstream', font)
                    identity = json.loads(zipped.read(f'{stem}/BUILD-INFO.json'))
                    self.assertEqual(identity['commit'], 'fixture-commit')
                    self.assertEqual(identity['native_dependencies'], ['kernel32.dll'])
                    names = zipped.namelist()
                    if product == APP:
                        self.assertEqual(zipped.read(f'{stem}/{TEMPLATE_PLACE.as_posix()}'),
                                         TEMPLATE.read_bytes())
                    self.assertNotIn(f'{stem}/argand.toml', names)

    def test_an_executable_without_its_resources_is_not_packaged(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            with self.assertRaisesRegex(ValueError, 'no version resource'):
                portable.package(binaries(root / 'binaries', windows=True), root / 'output',
                                 WINDOWS, '0.2.0', 'fixture', smoke=False)
            self.assertFalse((root / 'output' / f'{APP}-v0.2.0-{WINDOWS}.zip').exists())

    def test_existing_output_is_preserved(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / 'output'
            output.mkdir()
            marker = output / 'preserve-me'
            marker.write_text('unchanged')
            with self.assertRaises(FileExistsError):
                portable.package(Path(temp), output, LINUX, '0.2.0', 'fixture')
            self.assertEqual(marker.read_text(), 'unchanged')

    @unittest.skipUnless(os.name == 'posix' and Path('/bin/true').exists(), LINUX_BINARY)
    def test_linux_archive_uses_system_libraries(self):
        with tempfile.TemporaryDirectory(prefix='argand package with spaces ') as temp:
            root = Path(temp)
            archives = portable.package(binaries(root / 'binaries'), root / 'output', LINUX,
                                         '0.2.0', 'fixture-commit', smoke=False)
            with tarfile.open(archives[0]) as archive:
                archive.extractall(root / 'unpacked', filter='data')
            app = root / 'unpacked' / archives[0].name.removesuffix('.tar.gz')
            subprocess.run([str(app / APP), 'argument with spaces'], check=True)
            self.assertTrue((app / 'licenses').is_dir())
            self.assertIn('Cole Bemis', (app / 'licenses/rust/gpui-kit-assets-1.0.0/LICENSE-LUCIDE').read_text())
            self.assertIn('Apache License', (app / 'licenses/rust/gpui-kit-1.0.0/LICENSE').read_text())
            taffy = (app / 'licenses/rust/taffy-0.16.1/LICENSE').read_text()
            self.assertIn('2018 Visly Inc.', taffy)
            self.assertIn('2026 Taffy Authors', taffy)
            with tarfile.open(archives[1]) as archive:
                font_path = archives[1].name.removesuffix('.tar.gz') + '/licenses/DejaVuSans.LICENSE'
                self.assertIn(b'Bitstream', archive.extractfile(font_path).read())
            self.assertEqual((app / APP).read_bytes(), (root / 'binaries' / APP).read_bytes())
            self.assertFalse((app / 'argand-bin').exists())
            self.assertFalse((app / 'lib').exists())
            self.assertFalse(any(path.name.endswith('.so') or '.so.' in path.name
                                 for path in app.rglob('*')))

    def test_only_the_application_archive_carries_the_template(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            members = {LINUX: lambda path: tarfile.open(path).getnames(),
                       WINDOWS: lambda path: zipfile.ZipFile(path).namelist()}
            for target in (LINUX, WINDOWS):
                extension = '.tar.gz' if target == LINUX else '.zip'
                with self.subTest(target):
                    archives = portable.package(binaries(root / target, release_resources('0.2.0'),
                                                         windows=target == WINDOWS),
                                                 root / f'{target}-out', target, '0.2.0', 'fixture',
                                                 smoke=False)
                    for product, archive in zip((APP, CLI), archives):
                        stem = archive.name.removesuffix(extension)
                        templates = [name for name in members[target](archive)
                                     if name.endswith('argand.toml')]
                        # Only the application reads the configuration, so only its archive carries it.
                        expected = [] if product == CLI else [f'{stem}/{TEMPLATE_PLACE.as_posix()}']
                        self.assertEqual(templates, expected)

    @unittest.skipUnless(os.name == 'posix' and Path('/bin/true').exists(), LINUX_BINARY)
    def test_macos_bundle_declares_the_application_and_keeps_the_template_off_the_search_path(self):
        with tempfile.TemporaryDirectory() as temp:
            stage = Path(temp) / 'stage'
            app = macos.app_bundle(binaries(Path(temp) / 'binaries'), stage, '0.2.0', 'fixture-commit',
                                   *fixture_notices())
            contents = app / 'Contents'
            info = plistlib.loads((contents / 'Info.plist').read_bytes())
            self.assertEqual(info['CFBundleIdentifier'], IDENTIFIER)
            self.assertEqual((info['CFBundleName'], info['CFBundleExecutable']), (NAME, APP))
            self.assertEqual((info['CFBundleShortVersionString'], info['CFBundleVersion']), ('0.2.0', '0.2.0'))
            self.assertEqual(info['CFBundleIconFile'], 'argand')
            self.assertEqual(info['CFBundlePackageType'], 'APPL')
            self.assertEqual([types['CFBundleTypeExtensions'] for types in info['CFBundleDocumentTypes']],
                             [['wav'], ['flac']])
            # Launch Services wants the role of every declared type, and the
            # application offers to open them without becoming their default.
            self.assertEqual({(types['CFBundleTypeRole'], types['LSHandlerRank'])
                              for types in info['CFBundleDocumentTypes']},
                             {('Editor', 'Alternate')})
            self.assertEqual((contents / 'Resources/argand.icns').read_bytes(),
                             (ROOT / 'crates/app/assets/icons/argand.icns').read_bytes())
            self.assertTrue(os.access(contents / 'MacOS' / APP, os.X_OK))
            self.assertEqual((contents / 'Resources' / TEMPLATE_PLACE).read_bytes(), TEMPLATE.read_bytes())
            self.assertFalse((contents / 'MacOS/argand.toml').exists())
            # The record follows a signature, so it is written after one, outside the
            # bundle: another signature would change the executable it names.
            recorded = macos.record(stage, contents, '0.2.0', 'fixture-commit')
            executable = contents / 'MacOS' / APP
            self.assertEqual(recorded, hashlib.sha256(executable.read_bytes()).hexdigest())
            record = json.loads((stage / 'BUILD-INFO.json').read_text())
            self.assertEqual((record['version'], record['target']), ('0.2.0', MACOS))
            self.assertEqual(record['binary_sha256'], recorded)
            self.assertFalse((contents / 'Resources/BUILD-INFO.json').exists())
            self.assertEqual((contents / 'PkgInfo').read_text(), 'APPL????')
            self.assertEqual(macos.image_name('0.2.0'), f'{APP}-v0.2.0-{MACOS}.dmg')

    @unittest.skipUnless(os.name == 'posix', POSIX)
    def test_a_failed_command_reports_what_it_said(self):
        # Some packaging tools run on a CI runner only: a failure there has to
        # carry the tool's own message.
        with self.assertRaisesRegex(RuntimeError, 'create failed - Resource busy') as failed:
            macos.run('sh', '-c', 'echo "hdiutil: create failed - Resource busy" >&2; exit 1')
        self.assertIn('exited with 1', str(failed.exception))
        self.assertEqual(macos.run('sh', '-c', 'echo out; echo err >&2'), 'out\nerr')

    def test_installer_script_carries_the_identity_and_a_fixed_app_id(self):
        # The staging and output paths hold a brace. The compiler translates no
        # constants in the paths it reads itself, so they are written as they are.
        stage = Path('C:/staging {1}/argand-v0.2.0')
        text = installer.script_text(stage, Path('C:/out {2}'), '0.2.0')
        self.assertNotIn('$', text)
        self.assertNotIn('{{', text.replace('AppId={{', 'AppId={'))
        self.assertIn('AppId={{' + installer.APP_ID + '}', text)
        self.assertEqual(installer.APP_ID, 'B9A84F2D-5983-489F-BCAA-0F1DC3A79EF2')
        for line in ('AppName="Argand"', 'AppVersion=0.2.0', 'VersionInfoCompany="Oleg Kosyankov"',
                     f'VersionInfoCopyright="{COPYRIGHT}"',
                     'OutputBaseFilename=argand-v0.2.0-x86_64-pc-windows-msvc-setup',
                     # The lifecycle check looks for the shortcut in a folder of this name.
                     f'DefaultGroupName={NAME}', 'PrivilegesRequired=lowest',
                     # An upgrade follows the installation it replaces only when Setup
                     # may ask. Without the dialog it installs for the current user,
                     # whatever the previous installation's mode was.
                     'PrivilegesRequiredOverridesAllowed=commandline dialog',
                     # Setup itself is 32-bit; the executable is x64 and imports
                     # what Windows 10 version 1703 first supplies.
                     'ArchitecturesAllowed=x64compatible', 'MinVersion=10.0.15063',
                     'CloseApplications=yes'):
            self.assertIn(line, text)
        self.assertIn('Name: "{group}\\' + NAME + '"', text)
        self.assertIn('"C:/staging {1}/argand-v0.2.0\\argand.exe"', text)
        self.assertIn('OutputDir="C:/out {2}"', text)
        # What the portable archive carries beside the executable is installed too.
        self.assertIn('Source: "C:/staging {1}/argand-v0.2.0\\LICENSE"; DestDir: "{app}"', text)
        template_source = next(line for line in text.splitlines()
                               if line.startswith('Source:') and 'argand.toml' in line)
        self.assertTrue(template_source.split('"')[1].endswith(TEMPLATE_PLACE.name), template_source)
        self.assertIn('DestDir: "{app}\\share\\argand"', template_source)
        self.assertEqual(installer.installer_name('0.2.0'), f'{APP}-v0.2.0-{WINDOWS}-setup.exe')

    @unittest.skipUnless(os.name == 'posix' and Path('/bin/true').exists(), LINUX_BINARY)
    def test_system_tree_places_the_files_where_a_desktop_expects_them(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            tree = linux.system_tree(binaries(root / 'binaries'), root / 'tree', '0.2.0', 'fixture-commit',
                                     *fixture_notices())
            self.assertEqual((tree / 'usr/bin/argand').read_bytes(), Path('/bin/true').read_bytes())
            self.assertFalse((tree / 'usr/bin/argand.toml').exists())
            self.assertEqual((tree / 'usr' / TEMPLATE_PLACE).read_bytes(), TEMPLATE.read_bytes())
            self.assertEqual((tree / f'usr/share/applications/{DESKTOP_ENTRY.name}').read_bytes(),
                             DESKTOP_ENTRY.read_bytes())
            icons = sorted(tree.glob(f'usr/share/icons/hicolor/*/apps/{IDENTIFIER}.*'))
            self.assertEqual(len(icons), len(linux.ICON_SIZES) + 1)
            # Not among the documents: images and minimal systems leave those out
            # when they install a package.
            record = tree / 'usr' / TEMPLATE_PLACE.parent / 'BUILD-INFO.json'
            self.assertEqual(json.loads(record.read_text())['commit'], 'fixture-commit')
            self.assertFalse((tree / 'usr/share/doc/argand/BUILD-INFO.json').exists())
            self.assertTrue((tree / 'usr/share/doc/argand/licenses/rust/INDEX.json').is_file())

    def test_package_metadata_names_the_same_application_everywhere(self):
        control = linux.control('0.2.0', 'libc6 (>= 2.34), libvulkan1', 1234)
        self.assertIn('Package: argand\nVersion: 0.2.0\nArchitecture: amd64\n', control)
        self.assertIn('Installed-Size: 1234\nDepends: libc6 (>= 2.34), libvulkan1\n', control)
        self.assertIn('Maintainer: Oleg Kosyankov <kosyankov@gmail.com>\n', control)
        self.assertIn(f'Description: {description()}\n', control)
        copyright_file = linux.copyright_file()
        self.assertIn(f'Copyright: {COPYRIGHT.removeprefix("Copyright (c) ")}\nLicense: MIT\n', copyright_file)
        self.assertIn('Permission is hereby granted', copyright_file)
        self.assertIn('The executable also contains third-party components', copyright_file)
        spec = linux.spec_text('0.2.0', 'MIT AND ISC')
        self.assertIn('Version:        0.2.0\nRelease:        1\n', spec)
        self.assertIn('License:        MIT AND ISC\n', spec)
        self.assertIn('%global debug_package %{nil}', spec)
        self.assertNotIn('$', spec)
        # The record sits beside the template, so the package owns that directory.
        self.assertIn('/usr/share/argand\n', spec)
        # What the application loads rather than links, and where its icons live: the
        # dependency generator cannot see either, so both packages declare them.
        for requirement in ('vulkan-loader', 'libwayland-client', 'libwayland-cursor',
                            'libwayland-egl', 'hicolor-icon-theme'):
            self.assertIn(f'Requires:       {requirement}\n', spec)
        declared = next(line for line in
                        (SCRIPTS / 'argand_release/container/deb.sh').read_text().splitlines()
                        if line.startswith('depends="$depends, '))
        declared = {part.strip('"') for part in declared.split(', ')}
        self.assertLessEqual({'libvulkan1', 'libwayland-client0', 'libwayland-cursor0',
                              'libwayland-egl1', 'hicolor-icon-theme'}, declared)
        entry = DESKTOP_ENTRY.read_text()
        self.assertIn(f'Name={NAME}\n', entry)
        self.assertIn(f'Icon={IDENTIFIER}\n', entry)
        self.assertIn('Exec=argand %f\n', entry)
        self.assertIn(ROOT.joinpath('LICENSE').read_text().splitlines()[2], COPYRIGHT)
        ico_sizes = {struct.unpack_from('<B', (ROOT / 'crates/app/assets/icons/argand.ico').read_bytes(),
                                         6 + 16 * index)[0] or 256 for index in range(7)}
        self.assertLessEqual(pe.REQUIRED_ICON_SIZES, ico_sizes)

    def test_the_licence_expression_keeps_each_declaration_s_meaning(self):
        entries = [{'license': value} for value in
                   ('MIT/Apache-2.0', 'Apache-2.0 / MIT', '(MIT OR Apache-2.0) AND Unicode-3.0',
                    'Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT', 'ISC', None, '')]
        expression = third_party.licenses(entries)
        # A choice stays a choice between brackets, and the older slash spelling becomes one.
        self.assertEqual(expression.count('(Apache-2.0 OR MIT)'), 1)
        self.assertIn('((MIT OR Apache-2.0) AND Unicode-3.0)', expression)
        top_level = expression
        while '(' in top_level:
            top_level = re.sub(r'\([^()]*\)', '', top_level)
        self.assertNotRegex(top_level, r' OR |/')
        self.assertTrue(expression.endswith(' AND ISC'), expression)

    @unittest.skipUnless(shutil.which('dpkg-deb') is not None, DPKG)
    def test_deb_holds_the_tree_and_its_metadata(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            tree = linux.system_tree(binaries(root / 'binaries'), root / 'tree', '0.2.0', 'fixture-commit',
                                     *fixture_notices())
            package = linux.write_deb(tree, root / linux.deb_name('0.2.0'), '0.2.0', 'libc6 (>= 2.34)')
            fields = subprocess.check_output(['dpkg-deb', '--field', str(package)], text=True)
            self.assertIn('Package: argand\n', fields)
            self.assertIn('Version: 0.2.0\n', fields)
            self.assertIn('Depends: libc6 (>= 2.34)\n', fields)
            self.assertIn('Architecture: amd64', fields)
            listing = subprocess.check_output(['dpkg-deb', '--contents', str(package)], text=True)
            self.assertIn('./usr/bin/argand\n', listing)
            self.assertIn(f'./usr/{TEMPLATE_PLACE.as_posix()}\n', listing)
            self.assertIn('./usr/share/argand/BUILD-INFO.json\n', listing)
            self.assertIn('./usr/share/doc/argand/copyright\n', listing)
            self.assertNotIn('./bin/argand.toml', listing)

    @unittest.skipUnless(shutil.which('dpkg-deb') is not None, DPKG)
    def test_an_rpm_is_refused_from_a_tree_the_debian_build_wrote_into(self):
        # The Debian build adds its metadata to the tree it is given. An RPM
        # built from that tree shipped Debian's copyright file.
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            tree = linux.system_tree(binaries(root / 'binaries'), root / 'tree', '0.2.0', 'fixture-commit',
                                     *fixture_notices())
            linux.write_deb(tree, root / linux.deb_name('0.2.0'), '0.2.0', 'libc6 (>= 2.34)')
            with self.assertRaisesRegex(ValueError, 'metadata of a Debian build'):
                linux.write_rpm(tree, root / linux.rpm_name('0.2.0'), '0.2.0', 'MIT')

    @unittest.skipUnless(os.name == 'posix' and Path('/bin/true').exists(), LINUX_BINARY)
    def test_the_deb_and_the_rpm_are_built_from_separate_trees(self):
        with tempfile.TemporaryDirectory() as temp:
            dist = Path(temp) / 'dist'
            dist.mkdir()
            with patch.object(linux, 'container') as container, \
                    patch.object(linux, 'rust_notices', return_value=fixture_notices()):
                linux.build_system_packages(binaries(Path(temp) / 'binaries'), dist, '0.2.0', 'fixture-commit')
            trees = [call.kwargs['mounts'][0][0] for call in container.call_args_list]
            scripts = [call.args[1] for call in container.call_args_list]
        self.assertEqual(scripts, ['deb.sh', 'rpm.sh'])
        self.assertNotEqual(trees[0], trees[1])

    def test_macos_packaging_refuses_an_existing_output_directory(self):
        with tempfile.TemporaryDirectory() as temp:
            dist = Path(temp)
            existing_image = dist / macos.image_name('0.2.0')
            existing_image.write_bytes(b'previous image')
            with patch.object(macos, 'check_version'), patch.object(macos, 'run') as command:
                with self.assertRaises(FileExistsError):
                    macos.build_app(dist / 'binaries', dist, '0.2.0', 'fixture-commit')
                command.assert_not_called()
            self.assertEqual(existing_image.read_bytes(), b'previous image')

    def test_release_set_refuses_anything_but_the_whole_release(self):
        expected = release_set.artifact_names('0.2.0')
        self.assertEqual(len(expected), 8)
        with tempfile.TemporaryDirectory() as temp:
            dist = Path(temp)
            for name in expected:
                (dist / name).write_bytes(b'archive')
            self.assertEqual(release_set.verify(dist, '0.2.0'), [dist / name for name in expected])
            last = dist / expected[-1]
            last.unlink()
            with self.assertRaisesRegex(ValueError, re.escape(f"missing ['{expected[-1]}']")):
                release_set.verify(dist, '0.2.0')
            (dist / 'argand-v0.2.0-aarch64-apple-darwin.tar.gz').write_bytes(b'stray')
            with self.assertRaisesRegex(ValueError, 'unexpected'):
                release_set.verify(dist, '0.2.0')
            last.mkdir()
            with self.assertRaisesRegex(ValueError, re.escape(f"not files ['{expected[-1]}']")):
                release_set.verify(dist, '0.2.0')
            last.rmdir()
            last.write_bytes(b'')
            with self.assertRaisesRegex(ValueError, 'empty'):
                release_set.verify(dist, '0.2.0')
            with self.assertRaisesRegex(ValueError, 'unsupported version'):
                release_set.verify(dist, '0.2.0-rc1')

    @unittest.skipUnless(os.name == 'posix', POSIX)
    def test_lifecycle_checks_notice_a_shadowing_template_and_a_foreign_record(self):
        with tempfile.TemporaryDirectory(prefix='argand lifecycle ') as temp:
            home = Path(temp)
            executable = home / 'bin' / 'argand'
            executable.parent.mkdir()
            executable.write_text('#!/bin/sh\necho "argand 0.2.0"\n')
            executable.chmod(0o755)
            template = home / TEMPLATE_PLACE
            template.parent.mkdir(parents=True)
            shutil.copyfile(TEMPLATE, template)
            build_info = home / 'BUILD-INFO.json'
            identity = {'version': '0.2.0',
                        'binary_sha256': hashlib.sha256(executable.read_bytes()).hexdigest()}
            build_info.write_text(json.dumps(identity))
            lifecycle.check_installed_files(executable, template, build_info, '0.2.0', '0.2.0')
            shadowing = executable.parent / 'argand.toml'
            shutil.copyfile(TEMPLATE, shadowing)
            with self.assertRaisesRegex(ValueError, 'a template sits beside'):
                lifecycle.check_installed_files(executable, template, build_info, '0.2.0', '0.2.0')
            shadowing.unlink()
            with self.assertRaisesRegex(ValueError, 'is not recorded as the 0.3.0 executable'):
                lifecycle.check_installed_files(executable, template, build_info, '0.3.0', '0.2.0')
            with self.assertRaisesRegex(ValueError, "reported 'argand 0.2.0'"):
                lifecycle.check_installed_files(executable, template, build_info, '0.2.0', '0.3.0')
            # The stand-in for an earlier release declares a lower version and holds the same program.
            earlier = home / 'earlier.json'
            earlier.write_text(json.dumps({**identity, 'version': lifecycle.OLDER}))
            lifecycle.check_installed_files(executable, template, earlier, lifecycle.OLDER, '0.2.0')

    @unittest.skipUnless(os.name == 'posix', POSIX)
    def test_lifecycle_keeps_what_the_application_left_in_its_session_file(self):
        with tempfile.TemporaryDirectory(prefix='argand lifecycle ') as temp:
            home = Path(temp) / 'home'
            user_files = {home / '.config/argand/argand.toml': lifecycle.CONFIG,
                          home / '.local/state/argand/session.toml': lifecycle.SESSION}
            for path, content in user_files.items():
                path.parent.mkdir(parents=True)
                path.write_bytes(content)
            session, config = (home / '.local/state/argand/session.toml', home / '.config/argand/argand.toml')
            lifecycle.check_user_files(user_files, home)
            # Before the application has run, anything done to either file is noticed.
            session.write_bytes(b'version = 14\n')
            with self.assertRaisesRegex(ValueError, 'session.toml changed'):
                lifecycle.check_user_files(user_files, home)
            session.write_bytes(lifecycle.SESSION)
            # Byte for byte: another line ending is a change, whatever the platform.
            config.write_bytes(lifecycle.CONFIG.replace(b'\n', b'\r\n'))
            with self.assertRaisesRegex(ValueError, 'argand.toml changed'):
                lifecycle.check_user_files(user_files, home)
            config.write_bytes(lifecycle.CONFIG)
            lifecycle.check_user_files(user_files, home)
            # What the application wrote once it has run is what has to stay,
            # through every package operation that follows.
            session.write_bytes(b'version = 14\n')
            with self.assertRaisesRegex(ValueError, 'session.toml changed'):
                lifecycle.check_user_files(user_files, home)
            program = home / 'stand-in'
            program.write_bytes(b'#!/bin/sh\nprintf "version = 14\\n" > "$HOME/.local/state/argand/session.toml"\n')
            program.chmod(0o755)
            lifecycle.report_launch(program, home, user_files)
            lifecycle.check_user_files(user_files, home)
            session.write_bytes(lifecycle.SESSION)
            with self.assertRaisesRegex(ValueError, 'session.toml changed'):
                lifecycle.check_user_files(user_files, home)
            # An application that left no session file gives nothing to keep.
            session.unlink()
            with self.assertRaisesRegex(ValueError, 'left no'):
                lifecycle.report_launch(home / 'never-started', home, user_files)

    @unittest.skipUnless(os.name == 'posix', POSIX)
    def test_lifecycle_tells_an_installed_template_from_a_written_configuration(self):
        # A per-user installation lives inside the profile, and holds the template
        # the installer placed.
        with tempfile.TemporaryDirectory(prefix='argand lifecycle ') as temp:
            home = Path(temp) / 'home'
            user_files = {home / '.config/argand/argand.toml': lifecycle.CONFIG,
                          home / '.local/state/argand/session.toml': lifecycle.SESSION}
            for path, content in user_files.items():
                path.parent.mkdir(parents=True)
                path.write_bytes(content)
            application = home / 'AppData/Local/Programs/Argand'
            placed = application / TEMPLATE_PLACE
            placed.parent.mkdir(parents=True)
            shutil.copyfile(TEMPLATE, placed)
            with self.assertRaisesRegex(ValueError, "other than the user's own"):
                lifecycle.check_user_files(user_files, home)
            lifecycle.check_user_files(user_files, home, exclude=(placed.parent,))
            # What else an installation holds is looked at like everything else.
            beside = application / TEMPLATE.name
            shutil.copyfile(TEMPLATE, beside)
            with self.assertRaisesRegex(ValueError, "other than the user's own"):
                lifecycle.check_user_files(user_files, home, exclude=(placed.parent,))

    def test_the_packaging_tool_is_wholly_tracked(self):
        # A file that git ignores is still on its author's disk, so only CI would miss it.
        tool = SCRIPTS / 'argand_release'
        tracked = set(subprocess.check_output(
            ['git', '-C', str(ROOT), 'ls-files', '--', tool.relative_to(ROOT).as_posix()],
            text=True).splitlines())
        on_disk = {path.relative_to(ROOT).as_posix() for path in tool.rglob('*')
                   if path.is_file() and '__pycache__' not in path.parts}
        self.assertEqual(on_disk - tracked, set())
        self.assertIn('.github/scripts/argand_release/__init__.py', tracked)

    def test_the_uninstaller_command_names_the_program_alone(self):
        program = 'C:\\Apps\\Argand\\uninstall\\argand.exe'
        for command in (f'"{program}" /SILENT', f'"{program}"', f'{program} /SILENT', program):
            with self.subTest(command):
                self.assertEqual(lifecycle.uninstall_command({'UninstallString': command}), program)

    def test_an_incomplete_windows_installation_entry_is_not_absent(self):
        registry = MagicMock()
        registry.KEY_READ = 1
        registry.KEY_WOW64_64KEY = 2
        registry.QueryValueEx.side_effect = FileNotFoundError('missing registry value')
        with patch.dict(sys.modules, {'winreg': registry}):
            with self.assertRaisesRegex(ValueError, 'incomplete installation entry'):
                lifecycle.uninstall_entry('/CURRENTUSER')
            registry.OpenKey.side_effect = FileNotFoundError('missing registry key')
            self.assertIsNone(lifecycle.uninstall_entry('/CURRENTUSER'))

    def windows_lifecycle(self, root, installed_before=None, second_installation=False,
                          external_session=None):
        """Run the Windows lifecycle against a modelled installer.

        Returns the commands that were run, the stand-ins for its checks and
        what it refused, if it did. The modelled Setup keeps the mode of the
        installation it upgrades, unless `second_installation` makes it add one.
        """
        dist = root / 'dist'
        dist.mkdir()
        released = dist / installer.installer_name(version())
        released.write_bytes(b'installer')
        installed, calls, refused = dict(installed_before or {}), [], {}

        def entry(scope):
            release = installed.get(scope)
            return None if release is None else {'Inno Setup: App Path': str(root / scope.strip('/'))}

        def run(command, check):
            self.assertTrue(check)
            calls.append(command)
            mode = next((part for part in command if part in lifecycle.SCOPES), None)
            if mode:
                installed[mode] = lifecycle.OLDER
            else:
                scope = next(name for name, release in installed.items() if release == lifecycle.OLDER)
                installed[scope] = version()
                if second_installation:
                    installed['/ALLUSERS'] = version()

        def remove(entry, scope, application):
            del installed[scope]

        def launch(executable, home):
            if external_session is not None:
                (root / 'local/argand/session.toml').write_bytes(external_session)
            return 'it could not be started'

        stand_ins = {'older': patch.object(installer, 'compile_installer', return_value=root / 'older'),
                     'stage': patch.object(portable, 'stage_app', return_value=root / 'stage'),
                     'entry': patch.object(lifecycle, 'uninstall_entry', side_effect=entry),
                     'checked': patch.object(lifecycle, 'check_windows'),
                     'files': patch.object(lifecycle, 'check_user_files'),
                     'launched': patch.object(lifecycle, 'report_launch', wraps=lifecycle.report_launch),
                     'process': patch.object(lifecycle, 'launch', side_effect=launch),
                     'removed': patch.object(lifecycle, 'remove_windows', side_effect=remove),
                     'run': patch.object(lifecycle.subprocess, 'run', side_effect=run)}
        environment = {'USERPROFILE': str(root / 'profile'), 'APPDATA': str(root / 'roaming'),
                       'LOCALAPPDATA': str(root / 'local'),
                       'GITHUB_ACTIONS': 'true', 'RUNNER_ENVIRONMENT': 'github-hosted'}
        with patch.dict(os.environ, environment), contextlib.ExitStack() as stack:
            mocks = {name: stack.enter_context(patcher) for name, patcher in stand_ins.items()}
            try:
                lifecycle.windows_installer(dist, root / 'binaries')
            except ValueError as error:
                refused['error'] = str(error)
        return calls, mocks, refused

    def test_the_windows_lifecycle_upgrades_in_the_mode_of_the_first_installation(self):
        # The upgrade names no mode: an upgrade has to keep the mode of the
        # installation it replaces, whatever an administrator would choose for
        # a first one. The session file is taken over once the application ran.
        with tempfile.TemporaryDirectory(prefix='argand lifecycle ') as temp:
            root = Path(temp)
            calls, stand_ins, refused = self.windows_lifecycle(root)
            self.assertEqual(refused, {})
            for first, upgrade in ((calls[0], calls[1]), (calls[2], calls[3])):
                self.assertIn(first[4], lifecycle.SCOPES)
                self.assertEqual(first[0], str(root / 'older'))
                self.assertEqual(upgrade[0], str(root / 'dist' / installer.installer_name(version())))
                self.assertFalse(set(upgrade) & set(lifecycle.SCOPES))
            self.assertEqual((calls[0][4], calls[2][4]), ('/CURRENTUSER', '/ALLUSERS'))
            self.assertEqual(stand_ins['checked'].call_args_list, [
                call(lifecycle.OLDER, '/CURRENTUSER'), call(version(), '/CURRENTUSER'),
                call(lifecycle.OLDER, '/ALLUSERS'), call(version(), '/ALLUSERS')])
            self.assertEqual((stand_ins['launched'].call_count, stand_ins['removed'].call_count), (2, 2))
            self.assertFalse((root / 'roaming/argand/argand.toml').exists())
            self.assertFalse((root / 'local/argand/session.toml').exists())

    def test_the_windows_lifecycle_refuses_a_persistent_profile(self):
        for environment in ({}, {'GITHUB_ACTIONS': 'true', 'RUNNER_ENVIRONMENT': 'self-hosted'}):
            with self.subTest(environment), patch.dict(os.environ, environment, clear=True):
                with self.assertRaisesRegex(ValueError, 'disposable GitHub-hosted runner'):
                    lifecycle.windows_installer(Path('dist'), Path('bin'))

    def test_the_windows_lifecycle_does_not_remove_a_session_observed_after_launch(self):
        with tempfile.TemporaryDirectory(prefix='argand lifecycle ') as temp:
            root = Path(temp)
            other_session = b'version = 13\n# Written by another process\n'
            _, stand_ins, refused = self.windows_lifecycle(root, external_session=other_session)
            self.assertEqual(refused, {})
            self.assertEqual(stand_ins['launched'].call_count, 2)
            self.assertEqual((root / 'local/argand/session.toml').read_bytes(), other_session)
            self.assertFalse((root / 'roaming/argand/argand.toml').exists())

    def test_the_windows_lifecycle_leaves_a_preexisting_session_alone(self):
        with tempfile.TemporaryDirectory(prefix='argand lifecycle ') as temp:
            root = Path(temp)
            session = root / 'local/argand/session.toml'
            session.parent.mkdir(parents=True)
            session.write_bytes(b'current session')
            calls, _, refused = self.windows_lifecycle(root)
            self.assertIn('session.toml already exists', refused['error'])
            self.assertEqual(calls, [])
            self.assertEqual(session.read_bytes(), b'current session')
            self.assertFalse((root / 'roaming/argand/argand.toml').exists())

    def test_the_windows_lifecycle_refuses_where_argand_is_installed(self):
        # The check installs and removes Argand under its real identity.
        with tempfile.TemporaryDirectory(prefix='argand lifecycle ') as temp:
            root = Path(temp)
            calls, _, refused = self.windows_lifecycle(root, {'/ALLUSERS': version()})
        self.assertIn('already installed for /ALLUSERS', refused['error'])
        self.assertEqual(calls, [])

    def test_the_windows_lifecycle_refuses_a_second_installation_beside_an_upgrade(self):
        with tempfile.TemporaryDirectory(prefix='argand lifecycle ') as temp:
            root = Path(temp)
            calls, stand_ins, refused = self.windows_lifecycle(root, second_installation=True)
            self.assertFalse((root / 'roaming/argand/argand.toml').exists())
            self.assertFalse((root / 'local/argand/session.toml').exists())
        self.assertIn('second installation, for /ALLUSERS', refused['error'])
        self.assertEqual(len(calls), 2)
        self.assertEqual((stand_ins['launched'].call_count, stand_ins['removed'].call_count), (0, 0))

    @unittest.skipUnless(os.name == 'posix' and Path('/bin/true').exists(), LINUX_BINARY)
    def test_linux_lifecycle_hands_the_container_scripts_versions(self):
        # The scripts compose package names from versions, and compare the version
        # the program reports with the newer one.
        with tempfile.TemporaryDirectory() as temp:
            dist = Path(temp) / 'dist'
            dist.mkdir()
            for name in (linux.deb_name(version()), linux.rpm_name(version())):
                (dist / name).write_bytes(b'package')
            with patch.object(linux, 'container') as container, \
                    patch.object(linux, 'rust_notices', return_value=fixture_notices()):
                lifecycle.linux_packages(dist, binaries(Path(temp) / 'binaries'))
            calls = [call.args for call in container.call_args_list]
        self.assertEqual([call[1] for call in calls],
                         ['deb.sh', 'rpm.sh', 'deb-lifecycle.sh', 'rpm-lifecycle.sh'])
        older, newer = calls[2][4:]
        self.assertEqual((older, newer), (lifecycle.OLDER, version()))
        self.assertEqual(calls[3][4:], (older, newer))
        self.assertEqual((calls[0][4], calls[0][5]), (f'/out/argand_{older}_amd64.deb', older))
        self.assertEqual(calls[1][4], f'/out/argand-{older}-1.x86_64.rpm')

    def test_linux_lifecycle_checks_the_user_files_from_the_first_installation_on(self):
        # A package operation is checked against files that exist before it, and
        # what the application left in its session file is compared after the
        # removal. Nothing the package brings may add to the display stack of the
        # start test, and the release may not declare less or more than the
        # installation it replaces.
        def steps(text):
            """The checks and the package operations of a lifecycle script, in order."""
            return ['remove' if line.startswith(('apt-get purge', 'dnf remove')) else line
                    for line in text.splitlines()
                    if line.startswith(('write_user_files', 'remember_', 'check_', 'start_under_xvfb',
                                        'keep_session', 'apt-get purge', 'dnf remove'))]

        expected = ['write_user_files', 'remember_test_stack',
                    'check_installed "$older"', 'check_user_files', 'remember_dependencies',
                    'check_test_stack_untouched',
                    'check_installed "$newer"', 'check_declares_the_same',
                    'check_test_stack_untouched', 'check_user_files',
                    'start_under_xvfb', 'check_user_configuration', 'keep_session',
                    'remove', 'check_removed', 'check_user_files']
        for script in ('deb-lifecycle.sh', 'rpm-lifecycle.sh'):
            text = (SCRIPTS / 'argand_release/container' / script).read_text()
            with self.subTest(script):
                self.assertEqual(steps(text), expected)
                for definition in ('package_dependencies() {', 'software_vulkan_installed() {'):
                    self.assertIn(definition, text)
        # Fedora installs weak dependencies by default, which would bring what the
        # package merely recommends before the application is started.
        rpm = (SCRIPTS / 'argand_release/container/rpm-lifecycle.sh').read_text()
        installs = [line for line in rpm.splitlines() if line.startswith('dnf install')]
        self.assertTrue(installs)
        self.assertIn('strict=--setopt=install_weak_deps=False', rpm)
        for line in installs:
            self.assertIn('"$strict"', line)

    def test_container_scripts_parse_and_install_what_they_run(self):
        for script in sorted((SCRIPTS / 'argand_release/container').glob('*.sh')):
            with self.subTest(script.name):
                subprocess.run(['bash', '-n', str(script)], check=True)
                self.assertTrue(script.read_bytes().startswith(b'#!') or script.name == 'common.sh')
                if script.name != 'common.sh':
                    # A base image is not assumed to hold the packaging tool's interpreter.
                    first = next(line for line in script.read_text().splitlines()
                                 if line.startswith(('apt-get install', 'dnf install')))
                    self.assertIn('python3', first.split())

    def test_release_notes_and_version_rejections_without_cargo(self):
        notes = SCRIPTS / 'release-notes.sh'
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            scripts = root / '.github/scripts'
            scripts.mkdir(parents=True)
            shutil.copyfile(notes, scripts / notes.name)
            (root / 'Cargo.toml').write_text('[workspace.package]\nversion = "0.2.0"\n')
            changelog = root / 'CHANGELOG.md'
            changelog.write_text('## [Unreleased]\n\n## [0.2.0] - 2026-11-15\n\n### Added\n\n- Fixture\n\n## [0.1.0]\nOld\n')
            for tag, succeeds in (('v0.2.0', True), ('v0.1.0', False), ('0.2.0', False),
                                  ('v0.2.0-rc1', False), ('v0.2.0/../../file', False)):
                result = subprocess.run(['bash', str(scripts / notes.name), tag],
                                        text=True, capture_output=True)
                self.assertEqual(result.returncode == 0, succeeds, result.stderr)
                if succeeds:
                    self.assertEqual(result.stdout, '### Added\n\n- Fixture\n')
            changelog.write_text('## [Unreleased]\n')
            result = subprocess.run(['bash', str(scripts / notes.name), 'v0.2.0'], capture_output=True)
            self.assertNotEqual(result.returncode, 0)


if __name__ == '__main__':
    unittest.main()
