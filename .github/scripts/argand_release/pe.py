"""Reading a Windows executable without an SDK tool: its imports and its resources."""

import struct

from . import APP, NAME, PUBLISHER

WINDOWS_LIBS = set('''advapi32 bcrypt bcryptprimitives cfgmgr32 comctl32 comdlg32
    combase crypt32 cryptbase cryptnet cryptui d2d1 d3d11 d3d12 d3dcompiler_47 dbghelp dcomp
    dwmapi dwrite dxgi gdi32 gdiplus icuin icuuc imm32 iphlpapi kernel32 kernelbase mpr msimg32
    msvcrt ncrypt netapi32 normaliz ntdll ole32 oleacc oleaut32 opengl32 powrprof
    propsys psapi rpcrt4 secur32 setupapi shell32 shcore shlwapi synchronization
    uiautomationcore ucrtbase user32 userenv uxtheme version windowscodecs winhttp wininet winmm
    winscard winspool wintrust wldap32 ws2_32 wtsapi32'''.split())

RT_ICON, RT_GROUP_ICON, RT_VERSION = 3, 14, 16
# What Explorer, the taskbar and Alt+Tab ask the icon group for.
REQUIRED_ICON_SIZES = {16, 32, 48, 256}


def _sections(data, name):
    """The optional header's offset and a mapping from a virtual address to a file offset."""
    if data[:2] != b'MZ':
        raise ValueError(f'not a PE executable: {name}')
    pe = struct.unpack_from('<I', data, 0x3c)[0]
    if data[pe:pe + 4] != b'PE\0\0':
        raise ValueError(f'invalid PE signature: {name}')
    machine, count = struct.unpack_from('<HH', data, pe + 4)
    size = struct.unpack_from('<H', data, pe + 20)[0]
    optional = pe + 24
    if machine != 0x8664 or struct.unpack_from('<H', data, optional)[0] != 0x20b:
        raise ValueError(f'expected x86-64 PE32+: {name}')
    sections = optional + size

    def offset(rva):
        for index in range(count):
            at = sections + index * 40
            virtual_size, start, raw_size, raw = struct.unpack_from('<IIII', data, at + 8)
            if start <= rva < start + max(virtual_size, raw_size):
                return raw + rva - start
        raise ValueError(f'unmapped PE RVA {rva:x}')

    return optional, offset


def windows_imports(binary):
    """Read normal and delay-load import tables without a host-specific SDK tool."""
    data = binary.read_bytes()
    optional, offset = _sections(data, binary)
    imports = set()
    for directory, width, name_index in ((1, 20, 3), (13, 32, 1)):
        rva, length = struct.unpack_from('<II', data, optional + 112 + directory * 8)
        if not rva:
            continue
        table = offset(rva)
        for at in range(table, table + length, width):
            fields = struct.unpack_from('<' + 'I' * (width // 4), data, at)
            if not any(fields):
                break
            if directory == 13 and fields[0] != 1:
                raise ValueError('unsupported delay import addressing')
            name = offset(fields[name_index])
            end = data.index(b'\0', name)
            imports.add(data[name:end].decode('ascii').lower())
    return imports


def check_windows(binary):
    imports = windows_imports(binary)
    for name in imports:
        stem = name.removesuffix('.dll')
        if stem not in WINDOWS_LIBS and not stem.startswith(('api-ms-win-', 'ext-ms-win-')):
            raise ValueError(f'{binary.name} requires non-OS DLL {name}; use a static CRT build; '
                             f"all PE imports: {', '.join(sorted(imports))}")
    return sorted(imports)


def _resource_tree(data, name):
    """Every resource as {(type, identifier): {language: bytes}}."""
    optional, offset = _sections(data, name)
    address, _ = struct.unpack_from('<II', data, optional + 112 + 2 * 8)
    if not address:
        return {}
    base = offset(address)

    def level(at):
        named, numbered = struct.unpack_from('<HH', data, at + 12)
        entries = [struct.unpack_from('<II', data, at + 16 + 8 * index) for index in range(named + numbered)]
        # Only numbered identifiers are looked up; string names are left alone.
        return [(identifier, target) for identifier, target in entries if not identifier & 0x80000000]

    tree = {}
    for kind, types in level(base):
        if not types & 0x80000000:
            raise ValueError(f'malformed resource directory in {name}')
        for identifier, names in level(base + (types & 0x7FFFFFFF)):
            if not names & 0x80000000:
                raise ValueError(f'malformed resource directory in {name}')
            for language, entry in level(base + (names & 0x7FFFFFFF)):
                if entry & 0x80000000:
                    raise ValueError(f'malformed resource directory in {name}')
                start, size, _, _ = struct.unpack_from('<IIII', data, base + entry)
                tree.setdefault((kind, identifier), {})[language] = data[offset(start):offset(start) + size]
    return tree


def _node(data, at):
    """One node of a version resource: its size, value size, key and aligned value offset."""
    length, value_length, kind = struct.unpack_from('<HHH', data, at)
    key_end = at + 6
    while data[key_end:key_end + 2] != b'\0\0':
        key_end += 2
        if key_end > len(data):
            raise ValueError('unterminated key in the version resource')
    key = data[at + 6:key_end].decode('utf-16-le')
    return length, value_length, kind, key, (key_end + 2 + 3) & ~3


def _strings(data, start, end):
    """The string table inside a block, following the resource's 32-bit alignment."""
    found = {}
    at = start
    while at < end:
        length, value_length, kind, key, value_at = _node(data, at)
        if not length and not any(data[at:end]):
            break
        if length < 6 or at + length > end:
            raise ValueError('malformed version resource')
        if kind == 1:
            # A string's value length counts characters, not bytes.
            value_end = value_at + 2 * value_length
            found[key] = data[value_at:value_end].decode('utf-16-le').rstrip('\0')
        elif value_length:
            # A binary value such as the translation table; nothing to compare by name.
            value_end = value_at + value_length
        else:
            value_end = value_at
            found.update(_strings(data, value_at, at + length))
        at = (value_end + 3) & ~3
    return found


def _icon_sizes(tree):
    group = tree.get((RT_GROUP_ICON, 1))
    if not group:
        raise ValueError('no icon group with identifier 1, the one the window class loads')
    data = next(iter(group.values()))
    _, _, count = struct.unpack_from('<HHH', data, 0)
    sizes = set()
    for index in range(count):
        width, _, _, _, _, _, _, identifier = struct.unpack_from('<BBBBHHIH', data, 6 + 14 * index)
        if (RT_ICON, identifier) not in tree:
            raise ValueError(f'icon group 1 refers to a missing icon {identifier}')
        sizes.add(width or 256)
    return sizes


def windows_resources(binary):
    """The version numbers, version strings and icon sizes inside an executable."""
    data = binary.read_bytes()
    tree = _resource_tree(data, binary.name)
    versions = tree.get((RT_VERSION, 1))
    if not versions:
        raise ValueError(f'{binary.name} has no version resource with identifier 1')
    resource = next(iter(versions.values()))
    length, _, _, key, value_at = _node(resource, 0)
    if key != 'VS_VERSION_INFO' or length > len(resource):
        raise ValueError(f'{binary.name} has a malformed version resource')
    fixed = struct.unpack_from('<13I', resource, value_at)
    if fixed[0] != 0xFEEF04BD:
        raise ValueError(f'{binary.name} has malformed fixed version information')
    return {
        'file_version': (fixed[2] >> 16, fixed[2] & 0xFFFF, fixed[3] >> 16, fixed[3] & 0xFFFF),
        'product_version': (fixed[4] >> 16, fixed[4] & 0xFFFF, fixed[5] >> 16, fixed[5] & 0xFFFF),
        'strings': _strings(resource, (value_at + 52 + 3) & ~3, length),
        'icon_sizes': _icon_sizes(tree),
    }


def check_windows_resources(binary, version):
    """Refuse an executable whose icon or version is not what was agreed."""
    resources = windows_resources(binary)
    numbers = (*map(int, version.split('.')), 0)
    expected = {'ProductName': NAME, 'FileVersion': version, 'ProductVersion': version,
                'CompanyName': PUBLISHER, 'OriginalFilename': f'{APP}.exe'}
    strings = resources['strings']
    wrong = [f'{field} is {resources[field]}' for field in ('file_version', 'product_version')
             if resources[field] != numbers]
    wrong += [f'{key} is {strings.get(key)!r}' for key, value in expected.items()
              if strings.get(key) != value]
    if not REQUIRED_ICON_SIZES <= resources['icon_sizes']:
        wrong.append(f'icon sizes are {sorted(resources["icon_sizes"])}')
    if wrong:
        raise ValueError(f'{binary.name} lacks the expected Windows resources: ' + '; '.join(wrong))
    return resources
