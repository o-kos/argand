# Shared by the package lifecycle checks. A check script sources this, sets
# WORK, a writable directory where a user's home directory is stood in for, and
# defines for its package manager:
#   package_dependencies       what the installed package declares it depends on
#   software_vulkan_installed  whether Mesa's software Vulkan driver is installed
#
#   write_user_files          a non-default numeric locale, and a session file of an earlier layout
#   check_installed VERSION   the executable, template, desktop entry and icons of the package declaring VERSION
#   remember_test_stack       whether the software Vulkan driver is installed before any package operation
#   remember_dependencies     what the installed package declares it depends on
#   check_declares_the_same   the release declares what the installation it replaced declared
#   check_test_stack_untouched  the package changed nothing about the software Vulkan driver
#   check_removed             nothing of the package is left
#   check_user_files          both user files are byte for byte what they were
#   keep_session              take over the session file as the application left it
#   check_user_configuration   the configuration alone, and no other copy anywhere but the packaged template
#   start_under_xvfb          start the application without a GPU and see it read the user's configuration
#
# The calling script names the earlier stand-in `older` and the real release
# `newer`. Both hold the same program, which reports the version it was built
# with: `newer`.

fail() {
    echo "lifecycle: $*" >&2
    exit 1
}

write_user_files() {
    home=$WORK/home
    mkdir -p "$home/.config/argand" "$home/.local/state/argand" "$WORK/before"
    printf 'number_format = "de-DE"\n' > "$home/.config/argand/argand.toml"
    # A session in the layout of an earlier version, which this one reads.
    printf 'version = 13\n' > "$home/.local/state/argand/session.toml"
    cp "$home/.config/argand/argand.toml" "$WORK/before/argand.toml"
    cp "$home/.local/state/argand/session.toml" "$WORK/before/session.toml"
}

check_user_files() {
    cmp "$WORK/before/session.toml" "$WORK/home/.local/state/argand/session.toml" ||
        fail "the user's session file changed or was removed"
    check_user_configuration
}

# The application may write the session file that is its own. Once it has run,
# what it left there is what the package operations that follow must leave.
keep_session() {
    session=$WORK/home/.local/state/argand/session.toml
    [ -f "$session" ] || fail "the application left no session file"
    cp "$session" "$WORK/before/session.toml"
}

check_user_configuration() {
    cmp "$WORK/before/argand.toml" "$WORK/home/.config/argand/argand.toml" ||
        fail "the user's configuration changed or was removed"
    local found
    found=$(find "$WORK/home" -name argand.toml)
    [ "$found" = "$WORK/home/.config/argand/argand.toml" ] ||
        fail "configuration files other than the user's own: $found"
    # The package operations ran as the system's administrator, with a home
    # directory of their own, so the whole system is looked at. The packaged
    # template is the one other copy. Other file systems hold the repository
    # and this check's own directories.
    found=$(find / -xdev -name argand.toml 2> /dev/null |
        grep -v -x /usr/share/argand/argand.toml || true)
    [ -z "$found" ] || fail "a configuration was written outside the user's own: $found"
}

check_installed() {
    local version=$1 size expected
    [ -x /usr/bin/argand ] || fail "the executable is not installed"
    [ ! -e /usr/bin/argand.toml ] ||
        fail "a template sits beside the executable, where it outranks the user's file"
    cmp /src/crates/app/assets/argand.toml /usr/share/argand/argand.toml ||
        fail "the installed template differs from its source"
    # Nothing is installed yet but what the package requires, so every library
    # the executable links has to have come with it.
    if ldd /usr/bin/argand | grep -F 'not found' > /dev/null; then
        fail "a library the executable links is not installed: $(ldd /usr/bin/argand | grep -F 'not found')"
    fi
    [ "$(argand --version)" = "argand $newer" ] ||
        fail "argand --version reported '$(argand --version)', expected 'argand $newer'"
    # What the package declares about itself.
    expected=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' \
        /usr/share/argand/BUILD-INFO.json)
    [ "$expected" = "$version" ] ||
        fail "the installed package declares version $expected, expected $version"
    expected=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["binary_sha256"])' \
        /usr/share/argand/BUILD-INFO.json)
    [ "$(sha256sum /usr/bin/argand | cut -d ' ' -f 1)" = "$expected" ] ||
        fail "the installed executable is not the one that was packaged"
    desktop-file-validate /usr/share/applications/io.github.o_kos.argand.desktop ||
        fail "the desktop entry is not valid"
    for size in 16 24 32 48 64 128 256 512 1024; do
        [ -f "/usr/share/icons/hicolor/${size}x${size}/apps/io.github.o_kos.argand.png" ] ||
            fail "the ${size}-pixel icon is not installed"
    done
    [ -f /usr/share/icons/hicolor/scalable/apps/io.github.o_kos.argand.svg ] ||
        fail "the scalable icon is not installed"
}

remember_dependencies() {
    declared=$(package_dependencies)
}

# The start test follows an upgrade. A library that the stand-in for an earlier
# release brought would hide what the release fails to declare.
check_declares_the_same() {
    [ "$(package_dependencies)" = "$declared" ] ||
        fail "the release declares other dependencies than the installation it replaced"
}

# The display stack of the start test is installed by the test. A package that
# brought the software Vulkan driver could hide a missing declaration behind it,
# so whether that driver is installed has to stay as it was before.
remember_test_stack() {
    stack=$(software_vulkan_installed && echo installed || echo absent)
}

check_test_stack_untouched() {
    [ "$(software_vulkan_installed && echo installed || echo absent)" = "$stack" ] ||
        fail "installing the package changed whether the software Vulkan driver is installed"
}

check_removed() {
    local path left
    for path in /usr/bin/argand /usr/share/applications/io.github.o_kos.argand.desktop \
        /usr/share/argand /usr/share/doc/argand; do
        [ ! -e "$path" ] || fail "$path is left behind"
    done
    # Removing the package may take a library away that brought the icon theme.
    left=$(find /usr/share/icons/hicolor -name 'io.github.o_kos.argand.*' -print -quit 2> /dev/null || true)
    [ -z "$left" ] || fail "an icon is left behind: $left"
}

start_under_xvfb() {
    export HOME=$WORK/home
    export XDG_CONFIG_HOME=$HOME/.config XDG_STATE_HOME=$HOME/.local/state XDG_CACHE_HOME=$HOME/.cache
    # Mesa's software Vulkan driver stands in for a GPU. The name of its
    # manifest differs between releases of the distributions.
    local manifests=(/usr/share/vulkan/icd.d/lvp_icd*.json) status=0
    [ -f "${manifests[0]}" ] || fail "Mesa's software Vulkan driver is not installed"
    export VK_ICD_FILENAMES=${manifests[0]}
    timeout 20 xvfb-run -a -s '-screen 0 1280x800x24' argand > "$WORK/start.log" 2>&1 || status=$?
    if [ "$status" -ne 124 ]; then
        cat "$WORK/start.log"
        fail "the application ended with status $status instead of running"
    fi
    if ! grep -F 'number_format: "de-DE"' "$WORK/start.log" > /dev/null; then
        cat "$WORK/start.log"
        fail "the application did not read the user's configuration"
    fi
}
