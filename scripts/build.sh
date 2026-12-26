#!/usr/bin/env bash

# README
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*
# This script compiles the rusume crate to wasm
# (wasm32-unknown-unknown) and stages the output in
# dist/, the directory Cloudflare Pages serves (SEE:
# pages_build_output_dir in wrangler.toml).
#
# Compat: Linux             AND
#         macOS (Bash 3.2+) AND
#         Windows WSL       AND
#         Git Bash (Windows)
# Current File: build.sh
# Commands: [--skip-checks] [--dry-run] [--help|-h]
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
source "$SCRIPT_DIR/logs.sh"

set -eo pipefail

TARGET="wasm32-unknown-unknown"
WASM="target/$TARGET/release/rusume.wasm"
DIST="dist"
DRY_RUN=false
STEP=0
TOTAL=0

usage() {
    info "Usage: ./scripts/build.sh [options]"
    info "Steps:"
    info "  1. Ensure the $TARGET target is installed   (rustup target add)"
    info "  2. Format check                              (cargo fmt --check)"
    info "  3. Lint                                      (cargo clippy, warnings are errors)"
    info "  4. Release build to wasm                     (cargo build --release --target $TARGET)"
    info "  5. Stage the wasm and static assets in $DIST/"
    info "Options:"
    info "  --skip-checks       Skip steps 2 and 3 (fast local build, never for production)"
    info "  --dry-run           Log the build steps without running them"
    info "  --help, -h          Show this help message"
    info "Examples:"
    info "  ./scripts/build.sh"
    info "  ./scripts/build.sh --skip-checks"
}

run_step() {
    local label="$1"
    shift
    STEP=$(( STEP + 1 ))
    if $DRY_RUN; then
        info "[dry-run] (${STEP}/${TOTAL}) ${label}: $*"
        return 0
    fi
    info "(${STEP}/${TOTAL}) ${label}..."
    if ! "$@"; then
        error "(${STEP}/${TOTAL}) ${label} failed. Fix the errors above before deploying."
        exit 1
    fi
    success "(${STEP}/${TOTAL}) ${label} passed."
}

ensure_target() {
    rustup target list --installed | grep -qx "$TARGET" || rustup target add "$TARGET"
}

stage_dist() {
    if [[ ! -f "$WASM" ]]; then
        error "Missing build output: $WASM"
        return 1
    fi
    mkdir -p "$DIST"
    cp "$WASM" styles.css "$DIST/"
}

main() {
    local skip_checks=false

    while [[ $# -gt 0 ]]; do
        case "$1" in
            --help | -h)
                usage
                exit 0
                ;;
            --skip-checks)
                skip_checks=true
                ;;
            --dry-run)
                DRY_RUN=true
                ;;
            *)
                error "Unknown option: $1"
                usage
                exit 1
                ;;
        esac
        shift
    done

    cd "$ROOT_DIR"

    for tool in cargo rustup; do
        if ! command -v "$tool" >/dev/null 2>&1; then
            error "Missing required tool: $tool. Install Rust from https://rustup.rs"
            exit 1
        fi
    done

    if $skip_checks; then
        TOTAL=3
        warn "Skipping format and lint checks. Do not deploy this build."
    else
        TOTAL=5
    fi

    info "Building 'rusume' for $TARGET..."

    run_step "Ensure $TARGET target" ensure_target
    $skip_checks || run_step "Format check" cargo fmt --check
    $skip_checks || run_step "Lint" cargo clippy --release --target "$TARGET" -- -D warnings
    run_step "Release build" cargo build --release --target "$TARGET"
    run_step "Stage $DIST/" stage_dist

    if $DRY_RUN; then
        info "Dry-run complete. Nothing was built."
    else
        success "Built 'rusume' successfully. Output is in $DIST/."
    fi
}

main "$@"
