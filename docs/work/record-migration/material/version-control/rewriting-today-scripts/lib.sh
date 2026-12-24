# source me. new <name>: a fresh repository under exp/, entered. K is the klarch to run.
S=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
K=$S/bin/klarch
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CEILING_DIRECTORIES=$S/exp
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e.invalid
new() { rm -rf "$S/exp/$1"; mkdir -p "$S/exp/$1"; cd "$S/exp/$1" || exit 1; git init -q -b main; [ "$(git rev-parse --show-toplevel)" = "$S/exp/$1" ] || exit 1; echo "=================== $1"; }
ci() { git add -A; git commit -q "$@"; }
h() { echo "\$ klarch history $*"; "$K" history "$@" 2>&1; echo "[exit $?]"; }
