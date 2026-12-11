"""What every Argand format carries besides the executable."""

import filecmp
import json
import shutil

from . import CLI, ROOT, TEMPLATE, TEMPLATE_PLACE, sha256

NOTICES = 'licenses/rust'
DEJAVU_NOTICE = ROOT / 'crates' / 'cli' / 'assets' / 'DejaVuSans.LICENSE'


def copy_template(destination_root):
    """Copy the configuration template under an installation root, then prove the copy."""
    destination = destination_root / TEMPLATE_PLACE
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(TEMPLATE, destination)
    if not filecmp.cmp(TEMPLATE, destination, shallow=False):
        raise ValueError('the packaged configuration template differs from its source')
    return destination


def documents(stage, product, notice_files, notice_inventory):
    """The README, licence, changelog and third-party notices, under `stage`."""
    for name in ('README.md', 'LICENSE', 'CHANGELOG.md'):
        shutil.copyfile(ROOT / name, stage / name)
    notices = stage / NOTICES
    notices.mkdir(parents=True, exist_ok=True)
    for relative, source in notice_files:
        destination = notices / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, destination)
    (notices / 'INDEX.json').write_text(json.dumps(notice_inventory, indent=2) + '\n')
    if product == CLI:
        shutil.copyfile(DEJAVU_NOTICE, stage / 'licenses' / DEJAVU_NOTICE.name)


def write_build_info(path, version, commit, target, binary, native_dependencies=()):
    """Record what a package holds and which commit built it."""
    identity = {'version': version, 'commit': commit, 'target': target,
                'toolkit': 'source-toolkit', 'binary_sha256': sha256(binary),
                'native_dependencies': sorted(native_dependencies)}
    path.write_text(json.dumps(identity, indent=2) + '\n')
    return identity
