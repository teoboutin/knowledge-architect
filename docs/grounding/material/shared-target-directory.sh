#!/bin/sh
# shared-target-directory.sh <new directory>: what Cargo does when two checkouts of one package share a target
# directory, and when a program started by `cargo run` starts Cargo again. The findings are
# `grounding@knowledge-architect@shared-target-directory`.
set -eu
D=$1; mkdir -p "$D"; cd "$D"; D=$PWD
export CARGO_TARGET_DIR="$D/target" CARGO_BUILD_RUSTC_WRAPPER= CARGO_TERM_COLOR=never
unset CHECKOUT || :

# checkout <name>: the program prints a text that differs between the checkouts, the directory
# compiled into it, and the variable if the build reads it.
checkout() {
    mkdir -p "$1/src"
    printf '[package]\nname = "p"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n' > "$1/Cargo.toml"
    printf 'fn main() { println!("text of %s, manifest {}, variable {:?}", env!("CARGO_MANIFEST_DIR").rsplit(%s).next().unwrap(), %s); }\n' \
        "$1" "'/'" "$2" > "$1/src/main.rs"
    touch -d '1 hour ago' "$1/src/main.rs" "$1/Cargo.toml"
}
configure() {
    mkdir -p "$1/.cargo"
    printf '[env]\nCHECKOUT = { value = ".", relative = true%s }\n' "$2" > "$1/.cargo/config.toml"
}
run() { echo "$1: $(cd "$1" && cargo run 2>&1 | grep -E 'Compiling|^text' | sed "s|$D/||g" | tr '\n' ' ')"; }

echo "== nothing ties the build"
checkout a 'None::<&str>'; checkout b 'None::<&str>'
run a; run b

echo "== a variable that names the checkout, read with option_env!"
rm -rf a b target
READ='option_env!("CHECKOUT").map(|v| v.trim_end_matches("/.").rsplit(\x27/\x27).next())'
READ=$(printf "$(printf %s "$READ" | sed 's/\\x27/\\047/g')")
checkout a "$READ"; checkout b "$READ"; configure a ', force = true'; configure b ', force = true'
run a; run b; run a

echo "== Cargo started in a, with --manifest-path naming b"
echo "$(cd a && cargo run --manifest-path ../b/Cargo.toml 2>&1 | grep '^text')"
echo "== started outside both"
echo "$(cargo run --manifest-path b/Cargo.toml 2>&1 | grep '^text')"

echo "== a program started by cargo run in a starts Cargo in b"
for forced in ', force = true' ''; do
    rm -rf outer target; mkdir -p outer/src
    configure b "$forced"
    printf '[package]\nname = "outer"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n' > outer/Cargo.toml
    printf 'fn main() { std::process::Command::new("cargo").arg("run").current_dir("%s/b").status().unwrap(); }\n' "$D" > outer/src/main.rs
    configure outer ', force = true'
    echo "b has [${forced#, }]: $(cd outer && cargo run 2>&1 | grep '^text')"
done

echo "== a build script that writes where it runs and a text of its own source"
for rerun in '' 'println!("cargo:rerun-if-env-changed=CHECKOUT"); '; do
    rm -rf a b target
    for c in a b; do
        checkout $c "$READ"'.map(|_| env!("SCRIPT"))'; configure $c ', force = true'
        printf 'fn main() { %sprintln!("cargo:rerun-if-changed=build.rs"); let d = std::env::current_dir().unwrap(); println!("cargo:rustc-env=SCRIPT=ran in {}, source of %s", d.file_name().unwrap().to_str().unwrap()); }\n' "$rerun" "$c" > $c/build.rs
        touch -d '1 hour ago' $c/build.rs
    done
    echo "[${rerun:-nothing}]"; run a; run b
done
