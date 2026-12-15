"""Portable archives a person unpacks anywhere: tar.gz on Linux, ZIP on Windows."""

from pathlib import Path
import shutil
import tarfile
import tempfile
import zipfile

from . import APP, CLI, PORTABLE_PRODUCTS, PORTABLE_TARGETS, ROOT, WINDOWS, check_version, run
from .contents import documents, copy_template, write_build_info
from .pe import check_windows, check_windows_resources
from .third_party import rust_notices


def stage_portable(stage, product, binary_dir, target, version, commit, notice_files, notice_inventory,
                   program=None):
    """Fill one archive's directory. The installer lays its files out the same way.

    `version` is what the package declares and `program` the version the
    executable carries in its resources: the stand-in for an earlier release
    declares a lower version and holds the current build.
    """
    windows = target.endswith('msvc')
    suffix = '.exe' if windows else ''
    binary = binary_dir.resolve() / (product + suffix)
    if not binary.is_file():
        raise ValueError(f'missing executable {binary}')
    dependencies = []
    if windows:
        dependencies = check_windows(binary)
        if product == APP:
            check_windows_resources(binary, program or version)
    stage.mkdir(parents=True)
    shutil.copy2(binary, stage / binary.name)
    documents(stage, product, notice_files, notice_inventory)
    if product == APP:
        copy_template(stage)
    write_build_info(stage / 'BUILD-INFO.json', version, commit, target, binary, dependencies)
    return stage / binary.name


def smoke_test(executable, product, version, directory):
    """Run the packaged program the way a user starts it."""
    reported = run(str(executable), '--version')
    if reported != f'{product} {version}':
        raise ValueError(f'unexpected packaged version: {reported}')
    if product == CLI:
        image = Path(directory) / 'flac-smoke.png'
        run(str(executable), str(ROOT / '.github/scripts/fixtures/iq-2k.flac'), '-o', str(image))
        if not image.is_file() or image.stat().st_size == 0:
            raise ValueError('packaged aspec did not render the stereo FLAC fixture')


def archive(stage, output, windows):
    """Zip a staged directory on Windows and tar it everywhere else."""
    stem = stage.name
    if windows:
        path = output / (stem + '.zip')
        with zipfile.ZipFile(path, 'x', zipfile.ZIP_DEFLATED) as zipped:
            for item in sorted(stage.rglob('*')):
                if item.is_file():
                    zipped.write(item, item.relative_to(stage.parent))
    else:
        path = output / (stem + '.tar.gz')
        with tarfile.open(path, 'x:gz') as tar:
            tar.add(stage, arcname=stem)
    return path


def stage_app(binary_dir, target, version, commit, directory, program=None):
    """Stage `argand` for the Windows installer, with the notices beside it."""
    notice_files, notice_inventory = rust_notices()
    stage = Path(directory) / f'{APP}-v{version}-{target}'
    stage_portable(stage, APP, binary_dir, target, version, commit, notice_files, notice_inventory,
                   program)
    return stage


def package(binary_dir, output, target, version, commit, smoke=True):
    check_version(target, version)
    if target not in PORTABLE_TARGETS:
        raise ValueError(f'{target} ships as an application bundle, not as an archive')
    notice_files, notice_inventory = rust_notices()
    output = output.resolve()
    # Never reuse or clear a caller's existing staging/output directory.
    output.mkdir(parents=True, exist_ok=False)
    archives = []
    for product in PORTABLE_PRODUCTS:
        stem = f'{product}-v{version}-{target}'
        with tempfile.TemporaryDirectory(prefix='argand-release-') as temp:
            stage = Path(temp) / stem
            executable = stage_portable(stage, product, binary_dir, target, version, commit,
                                        notice_files, notice_inventory)
            if smoke:
                smoke_test(executable, product, version, temp)
            archives.append(archive(stage, output, target == WINDOWS))
    return archives
