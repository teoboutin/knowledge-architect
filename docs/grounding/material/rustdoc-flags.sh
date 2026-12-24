#!/bin/bash
# Which source of rustdoc flags wins. Run it in a new empty directory. RUSTUP_TOOLCHAIN chooses the toolchain.
unset RUSTDOCFLAGS CARGO_ENCODED_RUSTDOCFLAGS
cargo new -q --lib probe && cd probe || exit 1
printf '//! Crate doc linking [`Nowhere`].\n' > src/lib.rs
row() { local name=$1; shift; "$@" > out.txt 2>&1; echo "$name: exit $?, $(grep -cE '^(warning|error): unresolved link' out.txt) report(s) of the link"; }
deny=$(printf '%s\037%s' -D warnings)
row "1 no flag" cargo doc --no-deps -q
row "2 RUSTDOCFLAGS" env RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -q
row "3 RUSTDOCFLAGS, with an empty CARGO_ENCODED_RUSTDOCFLAGS" env CARGO_ENCODED_RUSTDOCFLAGS= RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -q
row "4 build.rustdocflags" cargo doc --no-deps -q --config 'build.rustdocflags=["-D","warnings"]'
row "5 build.rustdocflags, with RUSTDOCFLAGS exported" env RUSTDOCFLAGS="--cfg foo" cargo doc --no-deps -q --config 'build.rustdocflags=["-D","warnings"]'
row "6 CARGO_ENCODED_RUSTDOCFLAGS, with both others" env CARGO_ENCODED_RUSTDOCFLAGS="$deny" RUSTDOCFLAGS="--cfg foo" cargo doc --no-deps -q --config 'build.rustdocflags=["--cfg","bar"]'
row "7 cargo test --doc with RUSTDOCFLAGS" env RUSTDOCFLAGS="-D warnings" cargo test --doc -q
printf '[lints.rustdoc]\nbroken_intra_doc_links = "deny"\n' >> Cargo.toml
row "8 [lints.rustdoc] in the manifest" cargo doc --no-deps -q
