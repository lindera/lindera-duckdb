# Every target of this Makefile is phony: the directories build, configure and test exist, and make
# would take a target of the same name for up to date.
.PHONY: clean clean_all format lint check-docs build test e2e tag help configure debug release test_debug test_release dictionary test_dictionary_debug test_dictionary_release

PROJ_DIR := $(dir $(abspath $(lastword $(MAKEFILE_LIST))))

# The version of the crate, which tag makes a tag of. Set with ?=, it is expanded when tag uses it.
LINDERA_DUCKDB_VERSION ?= $(shell cargo metadata --no-deps --format-version=1 | jq -r '.packages[] | select(.name=="lindera-duckdb") | .version')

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

#############################################
### Targets of lindera-sqlite
#############################################

# These targets have the names of the targets of lindera-sqlite, and do the same for the DuckDB
# extension. The text after ## on the line of a target is what help shows for it.

clean: clean_build clean_rust ## Remove build and the build of Cargo
clean_all: clean_configure clean ## Also remove configure and the dictionaries in .tmp
	rm -rf .tmp

format: ## Format the code
	cargo fmt

lint: ## Run clippy on all targets, with warnings as errors
	cargo clippy --all-targets --locked -- -D warnings

check-docs: ## Check the documentation with rustdoc, with warnings as errors
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked

# build and e2e run each step in a make of its own, one after the other, so that make -j does not
# build the extension before configure: check_configure stops a build that comes first.
build: ## Build the extension into build/release/lindera.duckdb_extension
	$(MAKE) configure
	$(MAKE) release

test: ## Run the unit tests
	cargo test --locked

e2e: ## Build the extension, load it into DuckDB, and run the SQL tests with the IPADIC dictionary
	$(MAKE) configure
	$(MAKE) debug
	$(MAKE) test_dictionary_debug

tag: ## Make a new tag for the current version, which starts the Release workflow
	git tag v$(LINDERA_DUCKDB_VERSION)
	git push origin v$(LINDERA_DUCKDB_VERSION)

# help reads this Makefile only: grep prefixes each line with the name of its file when it reads
# the included makefiles too, and awk would then take the file name for the target.
help: ## Show help
	@echo "Available targets:"
	@grep -E '^[a-zA-Z0-9_-]+:.*?## .*$$' $(firstword $(MAKEFILE_LIST)) | awk 'BEGIN {FS = ":.*?## "}; {printf "  %-24s %s\n", $$1, $$2}'

#############################################
### Targets of extension-ci-tools
#############################################

# The build pipeline of DuckDB runs configure_ci, debug or release, and test_debug or test_release.

configure: venv platform extension_version ## Make the venv with DuckDB and the test runner, and detect the platform

debug: build_extension_library_debug build_extension_with_metadata_debug ## Build the extension into build/debug
release: build_extension_library_release build_extension_with_metadata_release ## Build the extension into build/release

test_debug: test_extension_debug ## Run the SQL tests on build/debug; those that tokenize need LINDERA_TEST_CONFIG_FILE
test_release: test_extension_release ## Run the SQL tests on build/release; those that tokenize need LINDERA_TEST_CONFIG_FILE

#############################################
### Tests with a dictionary
#############################################

# The tests in test/sql that tokenize text need a dictionary, which the extension does not embed.
# They run only when LINDERA_TEST_CONFIG_FILE names a configuration file; these targets download
# a dictionary from the Lindera release, write a configuration file for it, and run the tests.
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

test_dictionary_debug: dictionary ## Run every SQL test on build/debug with the dictionary
	LINDERA_TEST_CONFIG_FILE="$(TEST_CONFIG_FILE)" $(MAKE) test_debug

test_dictionary_release: dictionary ## Run every SQL test on build/release with the dictionary
	LINDERA_TEST_CONFIG_FILE="$(TEST_CONFIG_FILE)" $(MAKE) test_release
