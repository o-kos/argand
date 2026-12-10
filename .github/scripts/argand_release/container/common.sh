# Shared by the package lifecycle checks. A check script sources this and sets
# WORK, a writable directory where a user's home directory is stood in for.
#
#   write_user_files          a configuration with a non-default numeric locale, and a session file
#   check_installed VERSION   the executable, template, desktop entry and icons of the package declaring VERSION
#   check_removed             nothing of the package is left
#   check_user_files          before the application has run: both user files are byte for byte what they were
#   check_user_kept           after it has run: its own session file is still there, and the configuration is the user's
#   check_user_configuration   the configuration alone, and no other configuration written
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
    printf '# A session an earlier version left behind.\n' > "$home/.local/state/argand/session.toml"
    cp "$home/.config/argand/argand.toml" "$WORK/before/argand.toml"
    cp "$home/.local/state/argand/session.toml" "$WORK/before/session.toml"
}

check_user_files() {
    cmp "$WORK/before/session.toml" "$WORK/home/.local/state/argand/session.toml" ||
        fail "the user's session file changed"
    check_user_configuration
}

# The application may rewrite the session file that is its own. Removing the
# package must not take it away.
check_user_kept() {
    [ -f "$WORK/home/.local/state/argand/session.toml" ] ||
        fail "the user's session file was removed"
    check_user_configuration
}

check_user_configuration() {
    cmp "$WORK/before/argand.toml" "$WORK/home/.config/argand/argand.toml" ||
        fail "the user's configuration changed"
    local found
    found=$(find "$WORK/home" -name argand.toml)
    [ "$found" = "$WORK/home/.config/argand/argand.toml" ] ||
        fail "configuration files other than the user's own: $found"
}

check_installed() {
    local version=$1 size expected
    [ -x /usr/bin/argand ] || fail "the executable is not installed"
    [ ! -e /usr/bin/argand.toml ] ||
        fail "a template sits beside the executable, where it outranks the user's file"
    cmp /src/crates/app/assets/argand.toml /usr/share/argand/argand.toml ||
        fail "the installed template differs from its source"
    [ "$(argand --version)" = "argand $newer" ] ||
        fail "argand --version reported '$(argand --version)', expected 'argand $newer'"
    # What the package declares about itself.
    expected=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' \
        /usr/share/doc/argand/BUILD-INFO.json)
    [ "$expected" = "$version" ] ||
        fail "the installed package declares version $expected, expected $version"
    expected=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["binary_sha256"])' \
        /usr/share/doc/argand/BUILD-INFO.json)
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

check_removed() {
    local path left
    for path in /usr/bin/argand /usr/share/applications/io.github.o_kos.argand.desktop \
        /usr/share/argand/argand.toml /usr/share/doc/argand; do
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
