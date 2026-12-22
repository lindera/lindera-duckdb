.PHONY: clean clean_all dictionary test_dictionary_debug test_dictionary_release lint check-docs

PROJ_DIR := $(dir $(abspath $(lastword $(MAKEFILE_LIST))))

EXTENSION_NAME=lindera

# Mark the extension as C_STRUCT_UNSTABLE: DuckDB 2.x requires the _init_c_api_v2 entrypoint.
# Binaries load only in the exact TARGET_DUCKDB_VERSION, not in newer DuckDB releases.
USE_UNSTABLE_C_API=1
CAPI_VERSION=2

# Target DuckDB version
TARGET_DUCKDB_VERSION=v2.0.1

all: configure debug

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

configure: venv platform extension_version

debug: build_extension_library_debug build_extension_with_metadata_debug
release: build_extension_library_release build_extension_with_metadata_release

test: test_debug
test_debug: test_extension_debug
test_release: test_extension_release

clean: clean_build clean_rust
clean_all: clean_configure clean
	rm -rf .tmp

#############################################
### Lint
#############################################

lint:
	cargo clippy --all-targets --locked -- -D warnings

check-docs:
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked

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

dictionary: $(TEST_CONFIG_FILE)

test_dictionary_debug: dictionary
	LINDERA_TEST_CONFIG_FILE="$(TEST_CONFIG_FILE)" $(MAKE) test_debug

test_dictionary_release: dictionary
	LINDERA_TEST_CONFIG_FILE="$(TEST_CONFIG_FILE)" $(MAKE) test_release
