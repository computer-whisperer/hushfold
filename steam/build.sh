#!/bin/bash
# Build Hushfold for Steam and lay it out for SteamPipe, in target/steampipe:
#   content/linux/    the Linux build, made in Valve's SDK for the Steam Linux Runtime 3.0
#                     (sniper), so it runs in the runtime Steam gives it, on the Deck too
#   content/windows/  the Windows build (MinGW-w64)
#   scripts/          app_build_<app>.vdf and the depots' scripts, from steam/*.vdf.in
#                     with the ids in steam/ids.env
#   output/           steamcmd's logs and cache, when it runs
# Each is built with `--features steam` in a container (podman, or docker), and carries
# the Steamworks library beside the game, and the licences of its code and fonts, and
# of the crates and runtime built into it (THIRD-PARTY-LICENSES.txt, by cargo-about).
# Nothing is uploaded: the script ends with the steamcmd command that would.
#
#   steam/build.sh [-p] [linux] [windows]      (both platforms when none is named)
#
#   -p  a preview build: steamcmd checks the content and writes logs, uploads nothing
#
# CONTAINER names the engine (default: podman if there is one, else docker).
set -euo pipefail
# A failure inside $(...) (an image that won't build) stops the script too.
shopt -s inherit_errexit

# One Rust for both platforms, the sniper SDK built against (one of Valve's tags), and
# the cargo-about the notices are made with (the release workflow's too).
RUST_VERSION=1.100.0
SNIPER_VERSION=3.0.20261021.266025
ABOUT_VERSION=0.9.3

usage() {
    sed -n '2,18p' "$0" | sed 's/^# \{0,1\}//'
    exit 2
}
PREVIEW=0
while getopts "p" o; do
    case $o in
        p) PREVIEW=1 ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
PLATFORMS=("$@")
[ ${#PLATFORMS[@]} -gt 0 ] || PLATFORMS=(linux windows)
for p in "${PLATFORMS[@]}"; do
    case $p in
        linux | windows) ;;
        *) usage ;;
    esac
done

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
OUT=target/steampipe
# The containers' target directories and cargo home (its downloads kept between runs).
WORK=target/steam

# The ids, read as build.rs reads them.
ids_get() { sed -n "s/^$1=//p" steam/ids.env | tr -d '[:space:]'; }
APP_ID=$(ids_get APP_ID)
DEPOT_LINUX=$(ids_get DEPOT_LINUX)
DEPOT_WINDOWS=$(ids_get DEPOT_WINDOWS)

ENGINE=${CONTAINER:-$(command -v podman > /dev/null && echo podman || echo docker)}

# image <linux|windows|tools>: the image to build in, or make the notices in (made the
# first time, then reused).
image() {
    local tag="hushfold-steam-$1:rust-$RUST_VERSION"
    case $1 in
        linux) tag+="-sniper-$SNIPER_VERSION" ;;
        *) tag+="-about-$ABOUT_VERSION" ;;
    esac
    "$ENGINE" build -q --target "$1" -t "$tag" -f steam/Containerfile \
        --build-arg RUST_VERSION="$RUST_VERSION" --build-arg SNIPER_VERSION="$SNIPER_VERSION" \
        --build-arg ABOUT_VERSION="$ABOUT_VERSION" steam > /dev/null
    echo "$tag"
}

# Rootless engines (podman's usual way) map the container's root to the user; a rootful
# docker's root is root, so the build runs as the user instead.
USER_ARGS=()
if [ "$(basename "$ENGINE")" = docker ] &&
    ! "$ENGINE" info --format '{{.SecurityOptions}}' 2> /dev/null | grep -q rootless; then
    USER_ARGS=(--user "$(id -u):$(id -g)")
fi

# run <image> <command...>: in the repository, its files written as the user's.
run() {
    local img=$1
    shift
    "$ENGINE" run --rm "${USER_ARGS[@]}" -v "$ROOT:/src:z" -w /src \
        -e CARGO_HOME="/src/$WORK/cargo-home" -e CARGO_TERM_COLOR="${CARGO_TERM_COLOR:-auto}" \
        "$img" "$@"
}

# steam_api <file>: the Steamworks library the game links to, from the steamworks-sys
# that Cargo.lock names (`linux64/libsteam_api.so`, `win64/steam_api64.dll`).
steam_api() {
    local v
    v=$(awk '$0 == "name = \"steamworks-sys\"" { getline; gsub(/"/, "", $3); print $3 }' Cargo.lock)
    local f=("$WORK"/cargo-home/registry/src/*/"steamworks-sys-$v/lib/steam/redistributable_bin/$1")
    [ -f "${f[0]}" ] || { echo "build.sh: no $1 for steamworks-sys $v" >&2; exit 1; }
    echo "${f[0]}"
}

# extras <dir>: the licences, as the GitHub releases carry them.
extras() {
    cp LICENSE-MIT LICENSE-APACHE "$1/"
    for family in assets/fonts/*/; do
        mkdir -p "$1/fonts/$(basename "$family")"
        cp "$family"*.txt "$1/fonts/$(basename "$family")/"
    done
}

# notices <target> <dir>: THIRD-PARTY-LICENSES.txt, the licences of the crates built in
# for that target (about.toml, about.hbs), made where cargo-about is.
notices() {
    local img
    img=$(image tools)
    run "$img" cargo about generate --locked --fail --features steam --target "$1" \
        -o "$2/THIRD-PARTY-LICENSES.txt" about.hbs
}

# The section a notice adds to THIRD-PARTY-LICENSES.txt (as about.hbs sets them out).
section() {
    printf '\n%s\n%s\n%s\n\n' "$(printf '=%.0s' {1..80})" "$1" "$(printf -- '-%.0s' {1..80})"
}

build_linux() {
    local img api dir=$OUT/content/linux
    img=$(image linux)
    echo "== Linux: Steam Linux Runtime 3.0 SDK $SNIPER_VERSION, Rust $RUST_VERSION"
    run "$img" cargo build --release --locked --features steam --target-dir "$WORK/linux"
    api=$(steam_api linux64/libsteam_api.so)
    rm -rf "$dir"
    mkdir -p "$dir"
    cp "$WORK/linux/release/hushfold" "$api" "$dir/"
    extras "$dir"
    notices x86_64-unknown-linux-gnu "$dir"
    # What it asks of the runtime: no glibc past sniper's 2.31, and the library beside it.
    run "$img" sh -c "objdump -T $dir/hushfold | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1;
        readelf -d $dir/hushfold | grep -E 'NEEDED|RUNPATH' | sed 's/.*: //'" | tr '\n' ' ' |
        sed 's/^/   needs: /; s/$/\n/'
}

build_windows() {
    local img api dir=$OUT/content/windows
    img=$(image windows)
    echo "== Windows: MinGW-w64, Rust $RUST_VERSION"
    run "$img" cargo build --release --locked --features steam --target x86_64-pc-windows-gnu \
        --target-dir "$WORK/windows"
    api=$(steam_api win64/steam_api64.dll)
    rm -rf "$dir"
    mkdir -p "$dir"
    cp "$WORK/windows/x86_64-pc-windows-gnu/release/hushfold.exe" "$api" "$dir/"
    extras "$dir"
    notices x86_64-pc-windows-gnu "$dir"
    # MinGW-w64's runtime, built into the exe: its package's copyright file, whole.
    {
        section "MinGW-w64 runtime, built into hushfold.exe (Debian's copyright file for it;
much of it covers headers, which are not built in)"
        run "$img" cat /usr/share/doc/mingw-w64-x86-64-dev/copyright
    } >> "$dir/THIRD-PARTY-LICENSES.txt"
    run "$img" sh -c "x86_64-w64-mingw32-objdump -p $dir/hushfold.exe | sed -n 's/^\s*DLL Name: //p'" |
        tr '\n' ' ' | sed 's/^/   needs: /; s/$/\n/'
}

# The SteamPipe scripts, for the platforms built this time.
scripts() {
    local s=$OUT/scripts version rev
    version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
    rev=$(git rev-parse --short HEAD)$(git diff --quiet HEAD -- || echo "+changes")
    fill() {
        sed -e "s|@APP_ID@|$APP_ID|g" -e "s|@DEPOT_LINUX@|$DEPOT_LINUX|g" \
            -e "s|@DEPOT_WINDOWS@|$DEPOT_WINDOWS|g" -e "s|@PREVIEW@|$PREVIEW|g" \
            -e "s|@DESC@|Hushfold $version ($rev)|g" "$1"
    }
    rm -rf "$s"
    mkdir -p "$s" "$OUT/output"
    fill steam/app_build.vdf.in > "$s/app_build_$APP_ID.vdf"
    for p in linux windows; do
        if [[ " ${PLATFORMS[*]} " == *" $p "* ]]; then
            fill "steam/depot_build_$p.vdf.in" > "$s/depot_build_$p.vdf"
        else
            sed -i "/depot_build_$p.vdf/d" "$s/app_build_$APP_ID.vdf"
        fi
    done
}

# No scripts from an earlier run stay to upload what a failed one left half laid out.
rm -rf "$OUT/scripts"
for p in "${PLATFORMS[@]}"; do
    "build_$p"
done
scripts

echo
echo "Laid out in $OUT (scripts/app_build_$APP_ID.vdf; preview: $PREVIEW)."
[ "$APP_ID" = 480 ] &&
    echo "Note: app 480 is Valve's test app; an upload needs Hushfold's own id in steam/ids.env."
for d in "$DEPOT_LINUX" "$DEPOT_WINDOWS"; do
    [[ $d =~ ^[0-9]+$ ]] || echo "Note: depot id \"$d\" is a placeholder; set it in steam/ids.env."
done
echo "To upload, with a Steamworks account that may build the app:"
echo "  steamcmd +login <account> +run_app_build \"$ROOT/$OUT/scripts/app_build_$APP_ID.vdf\" +quit"
