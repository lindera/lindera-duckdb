# Every target of this Makefile is phony: the directories build, configure and test exist, and make
# would take a target of the same name for up to date.
.PHONY: clean clean-all format check-format lint check-docs build test e2e e2e-release tag help configure debug release test_debug test_release dictionary

PROJ_DIR := $(dir $(abspath $(lastword $(MAKEFILE_LIST))))

EXTENSION_NAME=lindera

# Mark the extension as C_STRUCT_UNSTABLE: DuckDB 2.x requires the _init_c_api_v2 entrypoint.
# Binaries load only in the exact TARGET_DUCKDB_VERSION, not in newer DuckDB releases.
USE_UNSTABLE_C_API=1
CAPI_VERSION=2

# Target DuckDB version
TARGET_DUCKDB_VERSION=v2.0.1

# make with no target lists the targets, as in lindera-sqlite.
.DEFAULT_GOAL := help

# Include makefiles from DuckDB
CI_TOOLS_MAKEFILES=extension-ci-tools/makefiles/c_api_extensions/base.Makefile \
	extension-ci-tools/makefiles/c_api_extensions/rust.Makefile
include $(CI_TOOLS_MAKEFILES)

# extension-ci-tools is a submodule, which a clone without --recurse-submodules leaves empty. When
# the makefiles above are missing, make runs this rule and reads the Makefile again. The rule runs
# once for each makefile: the test keeps the second run from calling git again.
$(CI_TOOLS_MAKEFILES):
	test -f $@ || git submodule update --init extension-ci-tools

# Build the native crate rather than the CI tools' Wasm example target. The extension has no Wasm
# build, because Wasm cannot read a dictionary from the filesystem.
IS_EXAMPLE=
TARGET_INFO+=--package lindera-duckdb

# The CI tools cross-compile only for macOS. The release builds the extension for Windows on Arm
# on an x86_64 runner, with DUCKDB_PLATFORM=windows_arm64.
ifeq ($(DUCKDB_PLATFORM),windows_arm64)
	TARGET_INFO+=--target aarch64-pc-windows-msvc
	TARGET_PATH=./target/aarch64-pc-windows-msvc
endif

# help lists the targets in sections. The text after ## on the line of a target is what help shows
# for it, under the section that the last line starting with ##@ names.

#############################################
### Targets of both lindera-duckdb and lindera-sqlite
#############################################

# These targets have the names, the descriptions and the options of the targets of lindera-sqlite,
# but for the names DuckDB and SQLite. Their commands are those that the DuckDB extension needs.

##@ Targets of both lindera-duckdb and lindera-sqlite

clean: clean_build clean_rust ## Remove the outputs of the build

format: ## Format the code
	cargo fmt --all

check-format: ## Check the format of the code, as the CI does
	cargo fmt --all -- --check

lint: ## Run clippy on all targets, with warnings as errors
	cargo clippy --all-targets --locked -- -D warnings

check-docs: ## Check the documentation with rustdoc, with warnings as errors
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --document-private-items

# build, e2e and e2e-release run each step in a make of its own, one after the other, so that
# make -j does not build the extension before configure: check_configure stops a build that comes
# first. build writes the extension to build/release/lindera.duckdb_extension.
build: ## Build the extension in release mode
	$(MAKE) configure
	$(MAKE) release

test: ## Run the tests of the crate
	cargo test --locked

# e2e and e2e-release run the SQL tests in test/sql on build/debug and on build/release, with the
# dictionary that dictionary downloads. The tests that tokenize text run only when
# LINDERA_TEST_CONFIG_FILE names a configuration file.
e2e: ## Build the extension in debug mode, load it into DuckDB, and run the end-to-end tests
	$(MAKE) configure
	$(MAKE) debug
	$(MAKE) dictionary
	LINDERA_TEST_CONFIG_FILE="$(TEST_CONFIG_FILE)" $(MAKE) test_debug

e2e-release: ## Build the extension in release mode, load it into DuckDB, and run the end-to-end tests
	$(MAKE) configure
	$(MAKE) release
	$(MAKE) dictionary
	LINDERA_TEST_CONFIG_FILE="$(TEST_CONFIG_FILE)" $(MAKE) test_release

# tag reads the version once, in the shell, and stops when cargo or jq gives no version, rather
# than make the tag v.
tag: ## Make a new tag for the current version, which starts the Release workflow
	version=$$(cargo metadata --no-deps --format-version=1 | jq -r '.packages[] | select(.name == "lindera-duckdb") | .version') && \
	if [ -z "$$version" ]; then echo "tag: no version of lindera-duckdb in cargo metadata" >&2; exit 1; fi && \
	git tag "v$$version" && \
	git push origin "v$$version"

# help reads this Makefile only, not the included makefiles, and takes the width of the column of
# the names from the longest name in each section, so that the section of the targets of both
# repositories looks the same in both.
help: ## Show help
	@echo "Available targets:"
	@awk 'BEGIN { FS = ":.*## " } /^##@ / { head[++n] = substr($$0, 5); s = n; next } /^[a-zA-Z0-9_-]+:.*## / { name[++n] = $$1; desc[n] = $$2; sec[n] = s; if (length($$1) > w[s]) w[s] = length($$1) } END { for (i = 1; i <= n; i++) if (i in head) printf "\n%s:\n", head[i]; else printf "  %-" w[sec[i]] "s  %s\n", name[i], desc[i] }' $(firstword $(MAKEFILE_LIST))

#############################################
### Targets of lindera-duckdb only
#############################################

##@ Targets of lindera-duckdb only

clean-all: clean_configure clean ## Do what clean does, and remove the venv in configure and the dictionaries in .tmp
	rm -rf .tmp

# The tests in test/sql that tokenize text need a dictionary, which the extension does not embed.
# dictionary downloads a dictionary from the Lindera release and writes a configuration file for
# it, which e2e and e2e-release name in LINDERA_TEST_CONFIG_FILE.
# The paths are relative to the repository, where the tests run: an absolute path of Git Bash
# (/d/a/...) is not a path that the extension can open on Windows.
LINDERA_VERSION ?= 7.4.2
LINDERA_DICTIONARY ?= ipadic
DICTIONARY_ZIP := .tmp/lindera-$(LINDERA_DICTIONARY)-$(LINDERA_VERSION).zip
DICTIONARY_DIR := .tmp/dictionaries/$(LINDERA_VERSION)
DICTIONARY_PATH := $(DICTIONARY_DIR)/lindera-$(LINDERA_DICTIONARY)
TEST_CONFIG_FILE := .tmp/lindera-$(LINDERA_DICTIONARY)-$(LINDERA_VERSION).yml

$(DICTIONARY_ZIP):
	mkdir -p .tmp
	curl -fsSL -o $@.part https://github.com/lindera/lindera/releases/download/v$(LINDERA_VERSION)/lindera-$(LINDERA_DICTIONARY)-$(LINDERA_VERSION).zip
	mv $@.part $@

# The Python of the venv that `make configure` makes unpacks the archive: the Git Bash of the
# Windows runners has no unzip.
$(DICTIONARY_PATH)/metadata.json: $(DICTIONARY_ZIP) | configure/venv
	mkdir -p $(DICTIONARY_DIR)
	$(PYTHON_VENV_BIN) -m zipfile -e $< $(DICTIONARY_DIR)
	touch $@

$(TEST_CONFIG_FILE): $(DICTIONARY_PATH)/metadata.json
	printf 'segmenter:\n  mode: "normal"\n  dictionary: "%s"\n' "$(DICTIONARY_PATH)" > $@

dictionary: $(TEST_CONFIG_FILE) ## Download the IPADIC dictionary into .tmp and write a configuration file for it

#############################################
### Targets of extension-ci-tools
#############################################

# The build pipeline of DuckDB runs configure_ci, debug or release, and test_debug or test_release.

##@ Targets of extension-ci-tools, which the build pipeline of DuckDB runs

configure: venv platform extension_version ## Make the venv with DuckDB and the test runner, and detect the platform

debug: build_extension_library_debug build_extension_with_metadata_debug ## Build the extension into build/debug
release: build_extension_library_release build_extension_with_metadata_release ## Build the extension into build/release

test_debug: test_extension_debug ## Run the SQL tests on build/debug; those that tokenize need LINDERA_TEST_CONFIG_FILE
test_release: test_extension_release ## Run the SQL tests on build/release; those that tokenize need LINDERA_TEST_CONFIG_FILE
