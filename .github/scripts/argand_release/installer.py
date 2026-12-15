"""The Windows installer: Inno Setup compiles it from the staged application."""

import os
from pathlib import Path
import shutil
import string
import subprocess
import tempfile

from . import (APP, COPYRIGHT, ICON, NAME, PUBLISHER, REPOSITORY, ROOT, TEMPLATES, TEMPLATE_PLACE,
               WINDOWS, check_version, description)
from .portable import stage_app

SCRIPT = TEMPLATES / 'argand.iss'
# Inno Setup derives the uninstall entry from this, so an upgrade finds the
# previous installation by it. It must never change.
APP_ID = 'B9A84F2D-5983-489F-BCAA-0F1DC3A79EF2'


def installer_name(version):
    return f'{APP}-v{version}-{WINDOWS}-setup.exe'


def script_text(stage, output, version):
    """The installer script with every value in place."""
    stage = Path(stage)
    # The compiler reads these paths itself and translates no constants in them,
    # so a brace in a path is written as it is. AppId is the one value with
    # braces of its own, which the template writes twice.
    values = {
        'APP_ID': APP_ID,
        'NAME': NAME,
        'VERSION': version,
        'COPYRIGHT': COPYRIGHT,
        'PUBLISHER': PUBLISHER,
        'DESCRIPTION': description(),
        'REPOSITORY': REPOSITORY,
        'LICENSE': ROOT / 'LICENSE',
        'STEM': installer_name(version).removesuffix('.exe'),
        'OUTPUT': output,
        'ICON': ICON,
        'STAGE': stage,
        'STAGE_TEMPLATE': stage / TEMPLATE_PLACE,
    }
    return string.Template(SCRIPT.read_text()).substitute(**values)


def compiler():
    """Inno Setup's compiler: on PATH, or where its installer puts it."""
    roots = [Path(os.environ.get('LOCALAPPDATA', '')) / 'Programs',
             Path(os.environ.get('ProgramFiles(x86)', 'C:/Program Files (x86)')),
             Path(os.environ.get('ProgramFiles', 'C:/Program Files'))]
    for candidate in [shutil.which('ISCC.exe'), shutil.which('ISCC'),
                      *(root / 'Inno Setup 6' / 'ISCC.exe' for root in roots)]:
        if candidate and Path(candidate).is_file():
            return str(candidate)
    raise FileNotFoundError('Inno Setup 6 is not installed; the installer is built on Windows only')


def compile_installer(stage, output, version):
    """Compile the installer of a staged application into `output`."""
    # Inno Setup resolves a relative OutputDir against the script's own
    # directory, which is removed after the compilation.
    built = Path(output).resolve() / installer_name(version)
    with tempfile.TemporaryDirectory(prefix='argand-inno-') as temp:
        script = Path(temp) / 'argand.iss'
        text = script_text(stage, built.parent, version)
        try:
            script.write_text(text, encoding='ascii', newline='\r\n')
        except UnicodeEncodeError as error:
            raise ValueError('the installer script must be ASCII; build from an ASCII-only path') from error
        result = subprocess.run([compiler(), '/Q', str(script)], text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        if result.returncode != 0:
            raise ValueError(f'Inno Setup could not compile the installer '
                             f'(exit {result.returncode}):\n{result.stdout}')
    if not built.is_file():
        raise ValueError(f'Inno Setup reported success but wrote no {built}')
    return built


def build_installer(binary_dir, output, version, commit):
    check_version(WINDOWS, version)
    with tempfile.TemporaryDirectory(prefix='argand-release-') as temp:
        stage = stage_app(binary_dir, WINDOWS, version, commit, temp)
        return compile_installer(stage, output, version)
