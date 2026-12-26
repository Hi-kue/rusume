#!/usr/bin/env bash

# README
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*
# This script removes build and cache artifacts:
# cargo's target/, the staged dist/ for Cloudflare
# Pages, and Wrangler's local .wrangler/ state.
#
# Compat: Linux             AND
#         macOS (Bash 3.2+) AND
#         Windows WSL       AND
#         Git Bash (Windows)
# Current File: clean.sh
# Commands: [--dry-run] [--yes|-y] [--help|-h]
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
source "$SCRIPT_DIR/logs.sh"

set -eo pipefail

ARTIFACT_DIRS=(target dist .wrangler)

usage() {
    info "Usage: ./scripts/clean.sh [options]"
    info "Removes: ${ARTIFACT_DIRS[*]}"
    info "Options:"
    info "  --dry-run           List directories that would be deleted without removing them"
    info "  --yes, -y           Skip confirmation prompt"
    info "  --help, -h          Show this help message"
    info "Examples:"
    info "  ./scripts/clean.sh --dry-run"
    info "  ./scripts/clean.sh --yes"
}

main() {
    local dry_run=false
    local skip_confirm=false

    while [[ $# -gt 0 ]]; do
        case "$1" in
            --help | -h)
                usage
                exit 0
                ;;
            --dry-run)
                dry_run=true
                ;;
            --yes | -y)
                skip_confirm=true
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

    local targets=()
    for dir in "${ARTIFACT_DIRS[@]}"; do
        [[ -d "$dir" ]] && targets+=("$dir")
    done

    if (( ${#targets[@]} == 0 )); then
        info "Nothing to clean up."
        return 0
    fi

    info "Found ${#targets[@]} director$( (( ${#targets[@]} == 1 )) && echo y || echo ies ) to remove:"
    for dir in "${targets[@]}"; do
        info "  - $ROOT_DIR/$dir"
    done

    if $dry_run; then
        info "Dry-run was set, nothing was deleted."
        return 0
    fi

    if ! $skip_confirm; then
        read -r -p "Delete all of the above? [y/N] " answer
        case "$answer" in
            [yY] | [yY][eE][sS]) ;;
            *) info "Aborted."; return 0 ;;
        esac
    fi

    local errors=0
    for dir in "${targets[@]}"; do
        rm -rf "$dir" || { warn "Could not remove: $dir"; errors=$(( errors + 1 )); }
    done

    if (( errors > 0 )); then
        warn "$errors director$( (( errors == 1 )) && echo y || echo ies ) could not be removed, see output above."
        exit 1
    fi
    success "Removed ${targets[*]}."
}

main "$@"
