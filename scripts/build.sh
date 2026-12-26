#!/usr/bin/env bash

# README
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*
# This script checks the code, then builds the site
# into dist/, the directory Cloudflare Pages serves
# (SEE: pages_build_output_dir in wrangler.toml).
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

DRY_RUN=false
STEP=0
TOTAL=0

usage() {
    info "Usage: ./scripts/build.sh [options]"
    info "Steps:"
    info "  1. Format check   (cargo fmt --check)"
    info "  2. Lint           (cargo clippy, warnings are errors)"
    info "  3. Tests          (cargo test)"
    info "  4. Build dist/    (cargo run --release)"
    info "Options:"
    info "  --skip-checks       Skip steps 1 to 3 (fast local build, never for production)"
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

    if ! command -v cargo >/dev/null 2>&1; then
        error "Missing required tool: cargo. Install Rust from https://rustup.rs"
        exit 1
    fi

    if $skip_checks; then
        TOTAL=1
        warn "Skipping format, lint and test checks. Do not deploy this build."
    else
        TOTAL=4
    fi

    info "Building 'rusume'..."

    $skip_checks || run_step "Format check" cargo fmt --check
    $skip_checks || run_step "Lint" cargo clippy --release --all-targets -- -D warnings
    $skip_checks || run_step "Tests" cargo test --release
    run_step "Build dist/" cargo run --release

    if $DRY_RUN; then
        info "Dry-run complete. Nothing was built."
    else
        success "Built 'rusume' successfully. Output is in dist/."
    fi
}

main "$@"
