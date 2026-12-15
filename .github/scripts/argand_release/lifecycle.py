"""Install, start, upgrade and uninstall each format on the system it was built for.

The packaging jobs run this after `package-release.py package`. The Linux
formats are exercised inside fresh copies of their pinned images, so only what
a package declares is installed before the application is started.
"""

import contextlib
import json
import os
from pathlib import Path
import plistlib
import shutil
import signal
import stat
import subprocess
import tempfile
import time
import tomllib
import wave

from . import (APP, IDENTIFIER, NAME, PUBLISHER, ROOT, TEMPLATE, TEMPLATE_PLACE, WINDOWS, run, sha256,
               version)
from . import installer, linux, macos, portable

# The stand-in for an earlier release declares this version and holds the same
# program, so an upgrade has something to replace.
OLDER = '0.0.0'
# A numeric locale no release ships with, and a session in the layout of an
# earlier version, which this one reads.
CONFIG = b'number_format = "de-DE"\n'
SESSION = b'version = 13\n'
LAUNCH_SECONDS = 15
# The uninstaller reports before it has removed its last files.
REMOVAL_SECONDS = 60
SILENT = ('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')
# Inno Setup names the uninstall entry after the AppId, braces included.
UNINSTALL = rf'Software\Microsoft\Windows\CurrentVersion\Uninstall\{{{installer.APP_ID}}}_is1'
ENTRY_FIELDS = ('DisplayName', 'DisplayVersion', 'Publisher', 'DisplayIcon',
                'Inno Setup: App Path', 'UninstallString')
SCOPES = {'/CURRENTUSER': 'HKEY_CURRENT_USER', '/ALLUSERS': 'HKEY_LOCAL_MACHINE'}


def linux_packages(dist, binary_dir):
    current = version()
    with tempfile.TemporaryDirectory(prefix='argand-lifecycle-') as temp:
        temp = Path(temp)
        packages, work = temp / 'packages', temp / 'work'
        for directory in (packages, work):
            directory.mkdir()
        notice_files, notice_inventory = linux.rust_notices()
        tree = linux.system_tree(binary_dir, temp / 'tree', OLDER, 'fixture',
                                 notice_files, notice_inventory)
        linux.build_both(tree, packages, OLDER, linux.licenses(notice_inventory))
        formats = ((linux.UBUNTU, 'deb-lifecycle.sh', linux.deb_name),
                   (linux.FEDORA, 'rpm-lifecycle.sh', linux.rpm_name))
        for image, script, name in formats:
            released = dist / name(current)
            if not released.is_file():
                raise ValueError(f'missing {released}; package the release before checking it')
            shutil.copyfile(released, packages / released.name)
            # The scripts compose the package names from versions.
            linux.container(image, script, linux.PACKAGES, linux.WORK, OLDER, current,
                            mounts=[(packages, linux.PACKAGES, 'ro'), (work, linux.WORK, 'rw')])


def check_installed_files(executable, template, build_info, release, program):
    """The executable of that release, and the template that came with it.

    `release` is what the package declares and `program` the version the
    executable reports: the stand-in for an earlier release declares a lower
    version and holds the same program.
    """
    if not executable.is_file():
        raise ValueError(f'{executable} is not installed')
    if template.read_bytes() != TEMPLATE.read_bytes():
        raise ValueError(f'the installed template {template} differs from its source')
    if (executable.parent / TEMPLATE.name).exists():
        raise ValueError(f'a template sits beside {executable}, where it outranks the user\'s file')
    identity = json.loads(build_info.read_text())
    if (identity['version'], identity['binary_sha256']) != (release, sha256(executable)):
        raise ValueError(f'{executable} is not recorded as the {release} executable in {build_info}')
    reported = run(str(executable), '--version')
    if reported != f'{APP} {program}':
        raise ValueError(f'{executable} reported {reported!r}')


# Where installers unpack themselves, and the links of a Windows profile that lead back into it.
SKIPPED_DIRECTORIES = {'Application Data', 'Local Settings', 'Temporary Internet Files', 'Temp'}


def linked(directory, name):
    """A junction or a symbolic link: an older Python follows a junction into its target."""
    try:
        return bool(getattr(os.lstat(os.path.join(directory, name)), 'st_file_attributes', 0)
                    & stat.FILE_ATTRIBUTE_REPARSE_POINT)
    except OSError:
        return True


def configurations(home, exclude=()):
    """Every argand.toml below a home directory, without following links or entering `exclude`.

    A per-user installation lives inside the profile, and holds the template
    the installer placed: that is not a default written into a person's
    configuration.
    """
    excluded = {os.path.normcase(os.path.abspath(path)) for path in exclude}
    found = []
    for directory, names, files in os.walk(home, followlinks=False):
        if os.path.normcase(os.path.abspath(directory)) in excluded:
            names[:] = []
            continue
        names[:] = [name for name in names
                    if name not in SKIPPED_DIRECTORIES and not linked(directory, name)]
        if 'argand.toml' in files:
            found.append(Path(directory) / 'argand.toml')
    return found


def check_user_files(user_files, home, exclude=()):
    """Both user files are byte for byte what they were, and no other configuration was written.

    After the application has run, the session file is compared with what it
    left there; `report_launch` takes that over.
    """
    for path, content in user_files.items():
        if not path.is_file() or path.read_bytes() != content:
            raise ValueError(f'{path} changed or was removed')
    config = next(path for path in user_files if path.name == 'argand.toml')
    stray = sorted(str(path) for path in configurations(home, exclude) if path != config)
    if stray:
        raise ValueError(f'configuration files other than the user\'s own: {stray}')


def uninstall_entry(scope):
    """What Add/Remove Programs lists, and where the installation is."""
    import winreg
    try:
        key = winreg.OpenKey(getattr(winreg, SCOPES[scope]), UNINSTALL, 0,
                             winreg.KEY_READ | winreg.KEY_WOW64_64KEY)
    except FileNotFoundError:
        return None
    with key:
        try:
            return {name: winreg.QueryValueEx(key, name)[0] for name in ENTRY_FIELDS}
        except FileNotFoundError as error:
            raise ValueError(f'Argand has an incomplete installation entry for {scope}') from error


def shortcut(scope):
    root = os.environ['APPDATA'] if scope == '/CURRENTUSER' else os.environ['ProgramData']
    return Path(root) / 'Microsoft/Windows/Start Menu/Programs' / NAME / f'{NAME}.lnk'


def check_windows(release, scope):
    """The installation of that release as the system lists it. Returns its directory."""
    program = version()
    entry = uninstall_entry(scope)
    if not entry:
        raise ValueError(f'{scope}: the installer left no Add/Remove Programs entry')
    expected = {'DisplayName': NAME, 'DisplayVersion': release, 'Publisher': PUBLISHER}
    wrong = {name: entry.get(name) for name, value in expected.items() if entry.get(name) != value}
    if wrong:
        raise ValueError(f'{scope}: Add/Remove Programs shows {wrong}')
    application = Path(entry['Inno Setup: App Path'])
    executable = application / f'{APP}.exe'
    check_installed_files(executable, application / TEMPLATE_PLACE,
                          application / 'BUILD-INFO.json', release, program)
    if not entry['DisplayIcon'].lower().startswith(str(executable).lower()):
        raise ValueError(f'{scope}: the entry shows the icon {entry["DisplayIcon"]}')
    if not shortcut(scope).is_file():
        raise ValueError(f'{scope}: the Start Menu shortcut is missing')
    # What Explorer's file properties read, asked through the operating system.
    command = (f"(Get-Item -LiteralPath '{executable}').VersionInfo"
               ' | Select-Object ProductName, FileVersion, CompanyName | ConvertTo-Json -Compress')
    reported = json.loads(subprocess.check_output(
        ['powershell', '-NoProfile', '-Command', command], text=True))
    # The fourth part of the version is left at zero, and may be shown.
    shown = (program, f'{program}.0')
    if (reported.get('ProductName'), reported.get('CompanyName')) != (NAME, PUBLISHER) \
            or reported.get('FileVersion') not in shown:
        raise ValueError(f'{scope}: the file properties report {reported}')
    return application


def remove_windows_fixture(path, original):
    """Never claim ownership of session bytes merely observed after launch."""
    if path.is_file() and not path.is_symlink() and path.read_bytes() == original:
        path.unlink()


def windows_installer(dist, binary_dir):
    # This check installs and removes the real AppId in both scopes and uses
    # native profile paths. Do not run it in a user's persistent profile.
    if (os.environ.get('GITHUB_ACTIONS'), os.environ.get('RUNNER_ENVIRONMENT')) != (
            'true', 'github-hosted'):
        raise ValueError('Windows installer lifecycle requires a disposable GitHub-hosted runner')
    current = version()
    released = dist / installer.installer_name(current)
    if not released.is_file():
        raise ValueError(f'missing {released}; package the release before checking it')
    # The check installs and removes Argand under its real identity, so it must
    # not meet an installation that somebody uses.
    for scope in SCOPES:
        entry = uninstall_entry(scope)
        if entry:
            raise ValueError(f'Argand is already installed for {scope} at '
                             f'{entry["Inno Setup: App Path"]}; this check installs and removes Argand')
    home = Path(os.environ['USERPROFILE'])
    user_files = {Path(os.environ['APPDATA']) / APP / 'argand.toml': CONFIG,
                  Path(os.environ['LOCALAPPDATA']) / APP / 'session.toml': SESSION}
    for path in user_files:
        if path.exists() or path.is_symlink():
            raise ValueError(f'{path} already exists; this check needs unused paths for its fixtures')
    with tempfile.TemporaryDirectory(prefix='argand-lifecycle-') as name, contextlib.ExitStack() as fixtures:
        temp = Path(name)
        older = installer.compile_installer(
            portable.stage_app(binary_dir, WINDOWS, OLDER, 'fixture', temp, program=current),
            temp, OLDER)
        for path, content in user_files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open('xb') as stream:
                fixtures.callback(remove_windows_fixture, path, content)
                stream.write(content)
        for scope in SCOPES:
            other = next(name for name in SCOPES if name != scope)
            log = temp / scope.removeprefix('/').lower()
            subprocess.run([str(older), *SILENT, scope, f'/LOG={log}-older.log'], check=True)
            application = check_windows(OLDER, scope)
            # What the installation holds beside the template the installer
            # placed is still looked at, as everywhere else in the profile.
            check_user_files(user_files, home, exclude=(application / TEMPLATE_PLACE.parent,))
            # The upgrade names no mode: Setup is required to keep the mode of
            # the installation it replaces.
            subprocess.run([str(released), *SILENT, f'/LOG={log}-release.log'], check=True)
            application = check_windows(current, scope)
            if uninstall_entry(other):
                raise ValueError(f'the upgrade made a second installation, for {other}')
            check_user_files(user_files, home, exclude=(application / TEMPLATE_PLACE.parent,))
            entry = uninstall_entry(scope)
            application = Path(entry['Inno Setup: App Path'])
            report_launch(application / f'{APP}.exe', home, user_files)
            remove_windows(entry, scope, application)
            check_user_files(user_files, home)


def uninstall_command(entry):
    """The uninstaller's own path. Inno Setup records it with its switches, quoted."""
    command = entry['UninstallString']
    if command.startswith('"'):
        return command[1:command.index('"', 1)]
    return command.split(' /')[0]


def windows_left(scope, application):
    """What an uninstallation has not removed yet."""
    left = []
    if uninstall_entry(scope):
        left.append('the Add/Remove Programs entry')
    if shortcut(scope).exists():
        left.append('the Start Menu shortcut')
    if application.exists():
        left.append(f'{application}')
    return left


def remove_windows(entry, scope, application):
    """Uninstall, then wait: the uninstaller answers before its last files are gone."""
    subprocess.run([uninstall_command(entry), *SILENT], check=True)
    deadline = time.monotonic() + REMOVAL_SECONDS
    while left := windows_left(scope, application):
        if time.monotonic() > deadline:
            raise ValueError(f'{scope}: the uninstaller left {", ".join(left)}')
        time.sleep(1)


@contextlib.contextmanager
def mounted(image):
    """A disk image attached without opening a Finder window."""
    with tempfile.TemporaryDirectory(prefix='argand-volume-') as mount:
        run('hdiutil', 'attach', '-readonly', '-nobrowse', '-noautoopen',
            '-mountpoint', mount, str(image))
        try:
            yield Path(mount)
        finally:
            run('hdiutil', 'detach', mount)


def check_macos(app, record, release):
    program = version()
    contents = app / 'Contents'
    info = plistlib.loads((contents / 'Info.plist').read_bytes())
    expected = {'CFBundleIdentifier': IDENTIFIER, 'CFBundleName': NAME, 'CFBundleDisplayName': NAME,
                'CFBundleExecutable': APP, 'CFBundleIconFile': 'argand',
                'CFBundleShortVersionString': release, 'CFBundleVersion': release}
    wrong = {key: info.get(key) for key, value in expected.items() if info.get(key) != value}
    if wrong:
        raise ValueError(f'{app} declares {wrong}')
    # Launch Services wants the role of every declared type, and the application
    # offers to open them without becoming their default.
    types = info.get('CFBundleDocumentTypes') or []
    if len(types) != len(macos.DOCUMENT_TYPES) or any(
            kind.get('CFBundleTypeRole') != 'Editor' or kind.get('LSHandlerRank') != 'Alternate'
            for kind in types):
        raise ValueError(f'{app} declares its document types as {types}')
    if not (contents / 'Resources/argand.icns').read_bytes().startswith(b'icns'):
        raise ValueError(f'{app} has no icon file')
    run('codesign', '--verify', '--deep', '--strict', str(app))
    check_installed_files(contents / 'MacOS' / APP, contents / 'Resources' / TEMPLATE_PLACE,
                          record, release, program)


def bundle_processes(app):
    """Only instances of the executable in this check's temporary bundle."""
    executable = str(app / 'Contents/MacOS' / APP)
    processes = subprocess.check_output(['ps', '-axww', '-o', 'pid=,command='], text=True)
    return {int(pid) for pid, command in (line.split(maxsplit=1) for line in processes.splitlines())
            if command == executable or command.startswith(f'{executable} ')}


def wait_for_recent(session, capture):
    """History only records a capture after its reader has opened successfully."""
    deadline = time.monotonic() + LAUNCH_SECONDS
    while time.monotonic() < deadline:
        with session.open('rb') as stream:
            recent = tomllib.load(stream).get('recent', [])
        if recent and Path(recent[0]['path']) == capture:
            return
        time.sleep(0.25)
    raise ValueError(f'Launch Services did not open {capture.name}')


def check_macos_document_open(app, home, session):
    """Send document events to a cold bundle and to the same running instance."""
    cold = home / 'cold #т.flac'
    warm = home / 'warm %.wav'
    shutil.copyfile(ROOT / '.github/scripts/fixtures/iq-2k.flac', cold)
    with wave.open(str(warm), 'wb') as audio:
        audio.setparams((1, 2, 48000, 0, 'NONE', 'not compressed'))
        audio.writeframes(bytes(48000 * 2))
    log = home / 'argand-open.log'
    log.touch()
    try:
        subprocess.run(
            ['open', '-n', '-a', str(app), '--env', f'HOME={home}', '--stderr', str(log), str(cold)],
            check=True, timeout=LAUNCH_SECONDS)
        wait_for_recent(session, cold)
        processes = bundle_processes(app)
        if len(processes) != 1:
            raise ValueError(f'expected one running bundle after opening {cold.name}, got {processes}')
        subprocess.run(['open', '-a', str(app), str(warm)], check=True, timeout=LAUNCH_SECONDS)
        wait_for_recent(session, warm)
        if bundle_processes(app) != processes:
            raise ValueError('opening a document in the running bundle replaced the process')
        print('Launch Services opened the FLAC on startup and the WAV in the same process', flush=True)
    except (OSError, ValueError, subprocess.SubprocessError):
        print(log.read_text(errors='replace'), flush=True)
        raise
    finally:
        for pid in bundle_processes(app):
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGTERM)
        deadline = time.monotonic() + LAUNCH_SECONDS
        while bundle_processes(app):
            if time.monotonic() >= deadline:
                raise ValueError(f'the temporary bundle did not exit: {app}')
            time.sleep(0.25)


def macos_bundle(dist, binary_dir):
    current = version()
    image = dist / macos.image_name(current)
    if not image.is_file():
        raise ValueError(f'missing {image}; package the release before checking it')
    with tempfile.TemporaryDirectory(prefix='argand-lifecycle-') as temp:
        temp = Path(temp).resolve()
        home = temp / 'home'
        support = home / 'Library/Application Support/argand'
        session = support / 'session.toml'
        user_files = {support / 'argand.toml': CONFIG, session: SESSION}
        for path, content in user_files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        notice_files, notice_inventory = macos.rust_notices()
        older = macos.sealed_app(binary_dir, temp, OLDER, 'fixture', notice_files, notice_inventory)
        installed = temp / 'Applications' / f'{NAME}.app'
        # Moving a bundle into Applications, then replacing it with a newer one.
        shutil.copytree(older, installed, symlinks=True)
        check_macos(installed, temp / 'BUILD-INFO.json', OLDER)
        check_user_files(user_files, home)
        with mounted(image) as volume:
            shutil.rmtree(installed)
            shutil.copytree(volume / f'{NAME}.app', installed, symlinks=True)
            check_macos(installed, volume / 'BUILD-INFO.json', current)
        check_user_files(user_files, home)
        check_macos_document_open(installed, home, session)
        user_files[session] = session.read_bytes()
        shutil.rmtree(installed)
        check_user_files(user_files, home)


def launch(executable, home):
    """Start the application as a person would and say how long it ran."""
    try:
        process = subprocess.Popen([str(executable)], env={**os.environ, 'HOME': str(home)},
                                   stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                   text=True, errors='replace')
    except OSError as error:
        return f'it could not be started: {error}'
    try:
        output, _ = process.communicate(timeout=LAUNCH_SECONDS)
    except subprocess.TimeoutExpired:
        process.kill()
        output, _ = process.communicate()
        return f'it was still running after {LAUNCH_SECONDS} seconds and was ended; output:\n{output}'
    return f'it ended on its own with status {process.returncode}; output:\n{output}'


def report_launch(executable, home, user_files):
    """Start the application as a person would, report how long it ran, and keep its session file.

    The application has ended when this returns. What it left in the session
    file is what the package operations that follow must leave in place.
    """
    print(f'Launch attempt on this runner, reported rather than required: {launch(executable, home)}',
          flush=True)
    session = next(path for path in user_files if path.name == 'session.toml')
    if not session.is_file():
        raise ValueError(f'the application left no {session}')
    user_files[session] = session.read_bytes()
