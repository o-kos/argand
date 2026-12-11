"""Release packaging for Argand: one identity and one template in every format."""

import hashlib
from pathlib import Path
import re
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[3]
SCRIPTS = Path(__file__).resolve().parents[1]
TEMPLATES = Path(__file__).resolve().parent / 'templates'

APP = 'argand'
CLI = 'aspec'
PORTABLE_PRODUCTS = (APP, CLI)

NAME = 'Argand'
IDENTIFIER = 'io.github.o_kos.argand'
PUBLISHER = 'Oleg Kosyankov'
MAINTAINER = 'Oleg Kosyankov <kosyankov@gmail.com>'
COPYRIGHT = 'Copyright (c) 2026 Oleg Kosyankov'
REPOSITORY = 'https://github.com/o-kos/argand'

LINUX = 'x86_64-unknown-linux-gnu'
WINDOWS = 'x86_64-pc-windows-msvc'
MACOS = 'aarch64-apple-darwin'
PORTABLE_TARGETS = (LINUX, WINDOWS)
TARGETS = PORTABLE_TARGETS + (MACOS,)

ASSETS = ROOT / 'crates' / 'app' / 'assets'
ICONS = ASSETS / 'icons'
ICON = ICONS / 'argand.ico'
ICNS = ICONS / 'argand.icns'
ICON_SIZES = (16, 24, 32, 48, 64, 128, 256, 512, 1024)
DESKTOP_ENTRY = ASSETS / f'{IDENTIFIER}.desktop'
TEMPLATE = ASSETS / 'argand.toml'
# Relative to an installation root, and never beside an executable: a file
# there outranks the user's own configuration.
TEMPLATE_PLACE = Path('share') / APP / 'argand.toml'

VERSION = re.compile(r'\d+\.\d+\.\d+')


def manifest(product):
    """The parsed manifest of the `argand` or the `aspec` crate."""
    crate = 'app' if product == APP else 'cli'
    with (ROOT / 'crates' / crate / 'Cargo.toml').open('rb') as source:
        return tomllib.load(source)


def version():
    with (ROOT / 'Cargo.toml').open('rb') as source:
        return tomllib.load(source)['workspace']['package']['version']


def description(product=APP):
    return manifest(product)['package']['description']


def check_version(target, version_text):
    if target not in TARGETS or not VERSION.fullmatch(version_text):
        raise ValueError('unsupported target or version')


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def run(*args):
    """Run a command and return what it printed. A failure reports what the command said."""
    result = subprocess.run(args, text=True, errors='replace', check=False, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT)
    if result.returncode:
        raise RuntimeError(f'{" ".join(map(str, args))} exited with {result.returncode}:'
                           f'\n{result.stdout.strip()}')
    return result.stdout.strip()
