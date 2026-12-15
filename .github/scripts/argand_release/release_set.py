"""What a complete release contains, checked before anything is published."""

from . import APP, CLI, LINUX, MACOS, VERSION, WINDOWS


def artifact_names(version):
    """Every file a release publishes, by name."""
    return sorted([
        f'{APP}-v{version}-{LINUX}.tar.gz',
        f'{APP}_{version}_amd64.deb',
        f'{APP}-{version}-1.x86_64.rpm',
        f'{APP}-v{version}-{WINDOWS}.zip',
        f'{APP}-v{version}-{WINDOWS}-setup.exe',
        f'{APP}-v{version}-{MACOS}.dmg',
        f'{CLI}-v{version}-{LINUX}.tar.gz',
        f'{CLI}-v{version}-{WINDOWS}.zip',
    ])


def verify(dist, version):
    """Refuse a directory that holds anything but the whole release."""
    if not VERSION.fullmatch(version):
        raise ValueError(f'unsupported version {version!r}')
    expected = artifact_names(version)
    present = sorted(path.name for path in dist.iterdir())
    missing = sorted(set(expected) - set(present))
    unexpected = sorted(set(present) - set(expected))
    invalid = sorted(name for name in expected if name in present and not (dist / name).is_file())
    empty = sorted(name for name in expected
                   if name in present and name not in invalid and (dist / name).stat().st_size == 0)
    if missing or unexpected or invalid or empty:
        raise ValueError(f'incomplete release in {dist}: missing {missing}, '
                         f'unexpected {unexpected}, not files {invalid}, empty {empty}')
    return [dist / name for name in expected]
