# README
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*
# Shortcuts for the scripts in scripts/. Every script
# is Bash, so on Windows run make from Git Bash.
#
# Current File: Makefile
# Commands: run 'make help'
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*

SCRIPT = bash scripts/$(1).sh

CLEAN := $(call SCRIPT,clean)
BUILD := $(call SCRIPT,build)
ENABLE := $(call SCRIPT,enable)

# NOTE: Extra flags for the last step of a command, e.g. make build ARGS="--skip-checks".
ARGS ?=

# NOTE: Chained commands pass --dry-run to every step, so nothing is cleaned or built for real.
DRY_RUN := $(filter --dry-run,$(ARGS))

.DEFAULT_GOAL := help

define HELP_TEXT
Usage: make <command> [ARGS="--dry-run"]

  setup            Make the scripts executable.
  build            Clean, then build to wasm with every check (fmt, clippy) into dist/.
  deploy           Clean, build with every check, then deploy dist/ to Cloudflare Pages.
  clean            Remove target/, dist/ and .wrangler/, after a prompt
                   (ARGS=--yes skips the prompt).
  test             Run tests.
  help             Show this message.
endef

.PHONY: help setup build deploy clean test

help:
	$(info $(HELP_TEXT))
	@exit 0

setup:
	$(ENABLE)

build:
	$(CLEAN) --yes $(DRY_RUN)
	$(BUILD) $(ARGS)

deploy:
	$(CLEAN) --yes $(DRY_RUN)
	$(BUILD) $(DRY_RUN)
	npx wrangler pages deploy $(ARGS)

clean:
	$(CLEAN) $(ARGS)

test:
	cargo test $(ARGS)
