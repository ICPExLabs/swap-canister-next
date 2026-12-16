#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

prepare_orbstack() {
    # Honor Docker's selected context, including a per-command DOCKER_CONTEXT.
    if ! command -v orbctl >/dev/null || [[ "$(docker context show)" != orbstack ]]; then
        return 0
    fi

    if [[ "$(orbctl status || true)" == Stopped ]]; then
        echo "Starting OrbStack..." >&2
        orbctl start
    fi

    # OrbStack may already be starting when dfx invokes another build.
    local attempt
    for ((attempt = 0; attempt < 30; attempt++)); do
        if docker info >/dev/null 2>&1; then
            return 0
        fi
        sleep 1
    done
    echo "OrbStack's Docker engine is unavailable. Check 'orbctl status' and 'docker info'." >&2
    return 1
}

build() {
    local output=$1
    shift
    prepare_orbstack
    docker buildx build --platform linux/amd64 --output "type=local,dest=$output" "$@" .
}

case "${1:-}" in
    "")
        build artifacts
        ;;
    --verify)
        temp=$(mktemp -d)
        trap 'rm -rf "$temp"' EXIT
        # Reuse downloaded tools and crates, never compiled objects or Wasm.
        build "$temp" --no-cache-filter build
        build artifacts --no-cache-filter build
        for file in archive_token.wasm.gz archive_swap.wasm.gz swap.wasm.gz SHA256SUMS; do
            cmp "$temp/$file" "artifacts/$file"
        done
        echo "Both builds produced identical modules and checksums."
        ;;
    *)
        echo "Usage: $0 [--verify]" >&2
        exit 2
        ;;
esac
cat artifacts/SHA256SUMS
