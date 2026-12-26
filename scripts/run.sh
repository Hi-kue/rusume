#!/usr/bin/env bash

# README
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*
# This script runs rusume, which builds the site into
# dist/ without cleaning or running any checks. Use
# build.sh for a version that is ready to deploy.
#
# Compat: Linux             AND
#         macOS (Bash 3.2+) AND
#         Windows WSL       AND
#         Git Bash (Windows)
# Current File: run.sh
# Commands: N/A
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
source "$SCRIPT_DIR/logs.sh"

set -eo pipefail

cd "$ROOT_DIR"

info "Running 'rusume'..."
cargo run --release
success "The site is in dist/."
