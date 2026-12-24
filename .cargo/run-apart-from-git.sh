#!/bin/sh
# Cargo starts every program of this workspace through this script on Linux and macOS. For a test it
# takes away what would lead Git to the contributor's own repository or settings, per
# `design@knowledge-architect@tests-apart-from-the-callers-git`. A program started by `cargo run` keeps its environment,
# since `klarch check --staged` in a hook has to read the index that Git names.
case "${1%/*}" in
deps | */deps | */rustdoctest*)
    # Beside the repository, a rebase also sets the editors that Git calls. The path of Git's own
    # programs stays, for a Git installed in an unusual place.
    for name in $(env | sed -n 's/^\(GIT_[A-Z0-9_]*\)=.*/\1/p'); do
        [ "$name" = GIT_EXEC_PATH ] || unset "$name"
    done
    export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
    ;;
esac
exec "$@"
