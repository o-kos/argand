# Shared by the package lifecycle checks. A check script sources this and sets
# WORK, a writable directory where a user's home directory is stood in for.
#
#   write_user_files          a configuration with a non-default numeric locale, and a session file
#   check_installed VERSION   the executable, template, desktop entry and icons of that version
#   check_removed             nothing of the package is left
#   check_user_files          both user files are byte for byte what they were, and nothing else was written
#   check_user_configuration   the configuration alone: starting the application may rewrite its own session
#   start_under_xvfb          start the application without a GPU and see it read the user's configuration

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
    [ "$(argand --version)" = "argand $version" ] ||
        fail "argand --version reported '$(argand --version)', expected 'argand $version'"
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
    left=$(find /usr/share/icons/hicolor -name 'io.github.o_kos.argand.*' -print -quit)
    [ -z "$left" ] || fail "an icon is left behind: $left"
}

start_under_xvfb() {
    export HOME=$WORK/home
    export XDG_CONFIG_HOME=$HOME/.config XDG_STATE_HOME=$HOME/.local/state XDG_CACHE_HOME=$HOME/.cache
    # Mesa's software Vulkan driver stands in for a GPU.
    export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json
    local status=0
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
