"""Upstream notices for the locked dependency graph, shipped in every format."""

import hashlib
import json
import os
from pathlib import Path
import re
import tomllib

from . import SCRIPTS, ROOT


def supplemental_notices(package, source):
    support = SCRIPTS / 'notices'
    with (support / 'manifest.json').open() as provenance:
        entries = json.load(provenance)
    name = f"{package['name']}-{package['version']}"
    entry = entries.get(name)
    if entry is None:
        return []
    if package['checksum'] != entry['package_checksum']:
        raise ValueError(f'supplemental notice package mismatch for {name}')
    with (source / '.cargo_vcs_info.json').open() as vcs:
        if json.load(vcs)['git']['sha1'] != entry['source_revision']:
            raise ValueError(f'supplemental notice source revision mismatch for {name}')
    license_file = support / entry['license_file']
    if hashlib.sha256(license_file.read_bytes()).hexdigest() != entry['license_sha256']:
        raise ValueError(f'supplemental notice checksum mismatch for {name}')
    return [(Path(name) / 'LICENSE', license_file),
            (Path(name) / 'PROVENANCE.json', support / 'manifest.json')]


def rust_notices(cargo_home=None):
    """Keep upstream notices for the downloaded locked graph, including embedded assets."""
    cargo_home = cargo_home or Path(os.environ.get('CARGO_HOME', Path.home() / '.cargo'))
    with (ROOT / 'Cargo.lock').open('rb') as locked:
        packages = tomllib.load(locked)['package']
    files = []
    inventory = []
    for package in packages:
        if not package.get('source', '').startswith('registry+'):
            continue
        name = f"{package['name']}-{package['version']}"
        sources = list((cargo_home / 'registry/src').glob('*/' + name))
        if not sources:
            # Other targets and unused optional packages need not have been downloaded.
            continue
        source = sources[0]
        archive = cargo_home / 'registry/cache' / source.parent.name / (name + '.crate')
        if hashlib.sha256(archive.read_bytes()).hexdigest() != package['checksum']:
            raise ValueError(f'locked source checksum mismatch for {name}')
        with (source / 'Cargo.toml').open('rb') as manifest:
            metadata = tomllib.load(manifest)['package']
        notices = []
        explicit = metadata.get('license-file')
        for path in source.rglob('*'):
            if path.is_file() and (re.fullmatch(r'(licen[cs]e|copying|copyright|notice|ofl|ufl|unlicense)([._-].*)?',
                                              path.name, re.I) or path.relative_to(source).as_posix() == explicit):
                if path.suffix.lower() in ('.rs', '.svg', '.png', '.ttf', '.otf'):
                    continue
                relative = path.relative_to(source)
                files.append((Path(name) / relative, path))
                notices.append(relative.as_posix())
        extra = supplemental_notices(package, source)
        files.extend(extra)
        notices.extend(relative.name for relative, _ in extra)
        inventory.append({'name': package['name'], 'version': package['version'],
                          'license': metadata.get('license'), 'authors': metadata.get('authors', []),
                          'repository': metadata.get('repository'), 'readme': metadata.get('readme'),
                          'notices': sorted(notices)})
    lucide = Path('gpui-kit-assets-0.12.0/LICENSE-LUCIDE')
    if not any(relative == lucide for relative, _ in files):
        raise ValueError('missing locked GPUI Lucide/Feather asset notice')
    return files, inventory


def _bracketed(text):
    """Whether brackets enclose the whole expression."""
    depth = 0
    for index, char in enumerate(text):
        depth += char == '('
        depth -= char == ')'
        if not depth:
            return index == len(text) - 1
    return not text


def licenses(inventory):
    """Every license the locked graph declares, as one SPDX expression.

    Each declaration keeps its own meaning inside an RPM's `License`: a choice
    stays a choice in brackets, and the older slash spelling of a choice,
    `MIT/Apache-2.0`, is written as one.
    """
    terms = set()
    for entry in inventory:
        declared = (entry.get('license') or '').strip()
        if not declared:
            continue
        if re.fullmatch(r'[\w.\-]+(\s*/\s*[\w.\-]+)+', declared):
            declared = '(' + ' OR '.join(sorted(re.split(r'\s*/\s*', declared))) + ')'
        elif ' OR ' in declared and not _bracketed(declared):
            declared = f'({declared})'
        terms.add(declared)
    return ' AND '.join(sorted(terms))
