#!/usr/bin/env bash
# For a host in another repository that builds on this repository's
# crates and on X_eTaL's (docs/hosts.md): make work/xetal, the path this
# repository's crates name X_eTaL by, a link to the host's own clone of
# X_eTaL, so cargo sees one copy of each X_eTaL crate. Run it in the
# host's clone of this repository, never in a checkout that has built
# its own work/xetal: a directory there is never replaced or deleted.
#   scripts/link-xetal.sh DIR        # DIR: the host's X_eTaL clone
#   scripts/link-xetal.sh --check    # is work/xetal at XETAL_COMMIT?
#   scripts/link-xetal.sh --self-test
set -euo pipefail
root="${XETAL_EXT_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
me="link-xetal"
fail() { echo "$me: $*" >&2; exit 1; }

pin() { tr -d '[:space:]' < "$root/XETAL_COMMIT"; }

# the commit a clone is at, or nothing
head_of() { git -C "$1" rev-parse HEAD 2>/dev/null || true; }

check() {
    [ -e "$root/work/xetal" ] || fail "work/xetal is missing (scripts/xetal.sh, or scripts/link-xetal.sh DIR)"
    local at; at="$(head_of "$root/work/xetal")"
    [ "$at" = "$(pin)" ] || fail "work/xetal is at ${at:-no commit}, XETAL_COMMIT is $(pin): pin the host's X_eTaL and this repository to one commit"
    echo "$me: work/xetal is at $(pin | cut -c1-8)"
}

link() {
    local dir="$1" target at
    [ -d "$dir" ] || fail "$dir is not a directory"
    target="$(cd "$dir" && pwd)"
    at="$(head_of "$target")"
    [ -n "$at" ] || fail "$dir is not a git clone"
    [ "$at" = "$(pin)" ] || fail "$dir is at $at, XETAL_COMMIT here is $(pin): both must name one commit"
    if [ -e "$root/work/xetal" ] && [ ! -L "$root/work/xetal" ]; then
        fail "work/xetal is a directory of its own and is left as it is: use a clone of this repository that has none"
    fi
    mkdir -p "$root/work"
    ln -sfn "$target" "$root/work/xetal"
    echo "$me: work/xetal -> $target ($(pin | cut -c1-8))"
}

self_test() {
    local here; tmp="$(mktemp -d)"; here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/link-xetal.sh"
    trap 'rm -rf "$tmp"' EXIT
    mkdir -p "$tmp/ext" "$tmp/x"
    git -C "$tmp/x" init -q
    git -C "$tmp/x" -c user.name=t -c user.email=t@t commit -q --allow-empty -m one
    git -C "$tmp/x" rev-parse HEAD > "$tmp/ext/XETAL_COMMIT"
    export XETAL_EXT_ROOT="$tmp/ext"
    "$here" --check >/dev/null 2>&1 && fail "self-test: a missing work/xetal passed"
    "$here" "$tmp/x" >/dev/null || fail "self-test: linking failed"
    [ -L "$tmp/ext/work/xetal" ] || fail "self-test: no link made"
    "$here" --check >/dev/null || fail "self-test: the link does not check"
    "$here" "$tmp/x" >/dev/null || fail "self-test: linking again failed"
    git -C "$tmp/x" -c user.name=t -c user.email=t@t commit -q --allow-empty -m two
    "$here" --check >/dev/null 2>&1 && fail "self-test: another commit passed the check"
    "$here" "$tmp/x" >/dev/null 2>&1 && fail "self-test: another commit was linked"
    rm "$tmp/ext/work/xetal"; mkdir "$tmp/ext/work/xetal"; touch "$tmp/ext/work/xetal/kept"
    git -C "$tmp/x" rev-parse HEAD > "$tmp/ext/XETAL_COMMIT"
    "$here" "$tmp/x" >/dev/null 2>&1 && fail "self-test: a real directory was replaced"
    [ -e "$tmp/ext/work/xetal/kept" ] || fail "self-test: a real directory was touched"
    "$here" "$tmp/nowhere" >/dev/null 2>&1 && fail "self-test: a missing directory was linked"
    echo "$me: self-test ok"
}

case "${1:-}" in
    --check) check ;;
    --self-test) self_test ;;
    ""|-h|--help) sed -n '2,11p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//' ;;
    *) link "$1" ;;
esac
