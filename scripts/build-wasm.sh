#!/usr/bin/env bash
# Runs inside the build stage with the network disabled.
set -euo pipefail

target=wasm32-unknown-unknown
mkdir -p /artifacts
build_canister() {
    local package=$1
    local name=${package//-/_}
    local sources=canisters/$package/sources
    local wasm=$sources/source_opt.wasm

    # Check the same interface that dfx will use, without editing the checkout.
    mv "$sources/source.did" "$sources/committed.did"
    cargo test --frozen -p "$package" --lib update_candid -- --ignored
    if ! cmp "$sources/committed.did" "$sources/source.did"; then
        echo "Update $sources/source.did with cargo test -p $package --lib update_candid -- --ignored" >&2
        exit 1
    fi

    cargo build --frozen -p "$package" --lib --target "$target" --release
    ic-wasm "target/$target/release/$name.wasm" -o "$wasm" metadata candid:service -f "$sources/source.did" -v public
    ic-wasm "$wasm" -o "$wasm" shrink
    gzip -n -6 -c "$wasm" > "$wasm.gz"
    cp "$wasm.gz" "/artifacts/$name.wasm.gz"
}

# Swap embeds both compressed archive modules with include_bytes!.
build_canister archive-token
build_canister archive-swap
build_canister swap

cd /artifacts
sha256sum archive_token.wasm.gz archive_swap.wasm.gz swap.wasm.gz > SHA256SUMS
