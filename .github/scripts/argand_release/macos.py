"""Argand.app and the disk image it ships in."""

import os
import plistlib
from pathlib import Path
import shutil
import tempfile

from . import APP, ICNS, IDENTIFIER, MACOS, NAME, check_version, run
from .contents import documents, copy_template, write_build_info
from .third_party import rust_notices

DOCUMENT_TYPES = (
    ('WAVE audio', 'com.microsoft.waveform-audio', 'wav'),
    ('FLAC audio', 'org.xiph.flac', 'flac'),
)
# The Rust target's floor. Only the macOS release that CI runs on is tested.
MINIMUM_SYSTEM = '11.0'


def image_name(version):
    return f'{APP}-v{version}-{MACOS}.dmg'


def info_plist(version):
    """What Finder, the Dock and Launch Services read from the bundle."""
    return {
        'CFBundleDevelopmentRegion': 'en',
        'CFBundleDisplayName': NAME,
        'CFBundleDocumentTypes': [
            {'CFBundleTypeName': title, 'CFBundleTypeExtensions': [extension],
             'LSItemContentTypes': [uti], 'LSHandlerRank': 'Alternate'}
            for title, uti, extension in DOCUMENT_TYPES],
        'CFBundleExecutable': APP,
        'CFBundleIconFile': 'argand',
        'CFBundleIdentifier': IDENTIFIER,
        'CFBundleInfoDictionaryVersion': '6.0',
        'CFBundleName': NAME,
        'CFBundlePackageType': 'APPL',
        'CFBundleShortVersionString': version,
        'CFBundleVersion': version,
        'LSMinimumSystemVersion': MINIMUM_SYSTEM,
        'NSHighResolutionCapable': True,
        'NSPrincipalClass': 'NSApplication',
    }


def app_bundle(binary_dir, stage, version, commit, notice_files, notice_inventory):
    """Write `Argand.app` into a staging directory and return it."""
    binary = binary_dir / APP
    if not binary.is_file():
        raise ValueError(f'missing executable {binary}')
    contents = Path(stage) / f'{NAME}.app' / 'Contents'
    (contents / 'MacOS').mkdir(parents=True)
    resources = contents / 'Resources'
    resources.mkdir()
    shutil.copy2(binary, contents / 'MacOS' / APP)
    shutil.copyfile(ICNS, resources / 'argand.icns')
    copy_template(resources)
    documents(resources, APP, notice_files, notice_inventory)
    write_build_info(resources / 'BUILD-INFO.json', version, commit, MACOS, binary)
    (contents / 'Info.plist').write_bytes(plistlib.dumps(info_plist(version)))
    (contents / 'PkgInfo').write_text('APPL????')
    return contents.parent


def seal(app):
    """Sign without an identity, so the bundle's own integrity can be verified."""
    run('codesign', '--force', '--sign', '-', '--timestamp=none', str(app))
    run('codesign', '--verify', '--deep', '--strict', str(app))


def disk_image(app, output, version):
    """A compressed image holding the bundle and a link to /Applications."""
    with tempfile.TemporaryDirectory(prefix='argand-dmg-') as temp:
        folder = Path(temp)
        shutil.copytree(app, folder / app.name, symlinks=True)
        os.symlink('/Applications', folder / 'Applications')
        run('hdiutil', 'create', '-quiet', '-volname', f'{NAME} {version}', '-srcfolder', str(folder),
            '-ov', '-format', 'UDZO', str(output))
    run('hdiutil', 'verify', '-quiet', str(output))
    return output


def build_app(binary_dir, output, version, commit):
    check_version(MACOS, version)
    notice_files, notice_inventory = rust_notices()
    with tempfile.TemporaryDirectory(prefix='argand-release-') as temp:
        app = app_bundle(binary_dir, temp, version, commit, notice_files, notice_inventory)
        seal(app)
        return disk_image(app, output / image_name(version), version)
