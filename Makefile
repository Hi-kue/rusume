# README
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*
# This Makefile is rusumes codebase Makefile. 
# The idea is to have a file that reduces the
# need for writing complex large commands, and
# instead run make.
#
# Current File: Makefile
# Commands: run 'make help'
# *=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*=*

SCRIPT = bash scripts/$(1).sh

CLEAN := $(call SCRIPT,clean)
BUILD := $(call SCRIPT,build)
RUN := $(call SCRIPT,run)
ENABLE := $(call SCRIPT,enable)

# NOTE: Extra flags for the last step of a command, e.g. make build ARGS="--skip-checks".
ARGS ?=

# NOTE: --project-name must match the name in wrangler.toml. --commit-dirty=true hides the uncommitted changes warning.
DEPLOY := npx wrangler pages deploy --project-name=hikue-rusume --commit-dirty=true

# NOTE: Chained commands pass --dry-run to every step, so nothing is cleaned or built for real.
DRY_RUN := $(filter --dry-run,$(ARGS))

.DEFAULT_GOAL := help

define HELP_TEXT
Usage: make <command> [ARGS="--dry-run"]

  setup            Make the scripts executable.
  build            Clean, then build into dist/ with every check (fmt, clippy, tests).
  deploy           Clean, build with every check, then deploy dist/ to Cloudflare Pages.
  clean            Remove target/, dist/ and .wrangler/, after a prompt
                   (ARGS=--yes skips the prompt).
  run              Build into dist/ quickly, without cleaning or checks.
  test             Run tests.
  help             Show this message.
endef

.PHONY: help setup build deploy clean test run

help:
	$(info $(HELP_TEXT))
	@exit 0

setup:
	$(ENABLE)

build:
	$(CLEAN) --yes $(DRY_RUN)
	$(BUILD) $(ARGS)

run:
	$(RUN)

deploy:
	$(CLEAN) --yes $(DRY_RUN)
	$(BUILD) $(DRY_RUN)
	$(if $(DRY_RUN),@echo "[dry-run] $(DEPLOY)",$(DEPLOY) $(ARGS))

clean:
	$(CLEAN) $(ARGS)

test:
	cargo test $(ARGS)
