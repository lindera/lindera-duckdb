# Every target of this Makefile is phony: the directories build, configure and test exist, and make
# would take a target of the same name for up to date.
.PHONY: clean clean-all format check-format lint lint-features check-docs build test test-features e2e e2e-release bench tag help configure debug release test_debug test_release dictionary wasm test-wasm build_library_debug build_library_release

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

# DuckDB loads a cdylib, and extension-ci-tools links the module for DuckDB-Wasm from a staticlib.
# It is not built from the example that the CI tools expect: an example would take the features of
# the dev-dependencies, and embed IPADIC.
CRATE_TYPE=cdylib
ifneq ($(DUCKDB_WASM_PLATFORM),)
  CRATE_TYPE=staticlib
  TARGET_INFO=--target $(TARGET)
endif
TARGET_INFO+=--package lindera-duckdb

# The library that cargo makes. The CI tools expect the name of the extension, lindera, which is the
# name of a crate that this one depends on.
CRATE_LIBNAME=$(subst $(EXTENSION_NAME),lindera_duckdb,$(RUST_LIBNAME))

# The features that debug, release and build build the extension with, on top of the default ones:
# none by default, as in a release, whose extension embeds no dictionary.
# docs/src/guide/embedded_dictionaries.md lists them.
FEATURES ?=
TARGET_INFO+=--features=$(FEATURES)

# The features of the tests of the IPADIC, UniDic and JUMAN configurations and of the dependency
# filter, which test-features runs and builds the extension with, and lint-features lints.
TEST_FEATURES := embed-ipadic,embed-unidic,embed-jumandic,embed-dependency-ipadic

# help lists the targets in sections. The text after ## on the line of a target is what help shows
# for it, under the section that the last line starting with ##@ names.

#############################################
### Targets of both lindera-duckdb and lindera-sqlite
#############################################

# These targets have the names, the descriptions and the options of the targets of lindera-sqlite,
# but for the names of the products (DuckDB and SQLite, DuckDB-Wasm and SQLite WASM), in the same
# order. Their commands are those that the DuckDB extension needs. What lindera-duckdb alone does is
# in the comments above the targets, not in their descriptions.
#
# The build pipeline of DuckDB runs some of these targets by name: configure, through configure_ci
# of extension-ci-tools, then debug or release, and test_debug or test_release. It also runs
# set_duckdb_tag, which extension-ci-tools defines. These targets keep the names and the commands
# of extension-ci-tools.

##@ Targets of both lindera-duckdb and lindera-sqlite

clean: clean_build clean_rust ## Remove the outputs of the build
	cargo clean --manifest-path examples/rust/Cargo.toml

# clean-all removes the venv in configure and the dictionaries in .tmp.
clean-all: clean_configure clean ## Do what clean does, and remove the venv and the downloaded files
	rm -rf .tmp

format: ## Format the code
	cargo fmt --all
	cargo fmt --manifest-path examples/rust/Cargo.toml

check-format: ## Check the format of the code, as the CI does
	cargo fmt --all -- --check
	cargo fmt --manifest-path examples/rust/Cargo.toml -- --check

# lint covers the crate as the extension and, with the feature static, as a library of an application.
lint: ## Run clippy on all targets, with warnings as errors
	cargo clippy --all-targets --locked -- -D warnings
	cargo clippy --all-targets --locked --no-default-features --features=static -- -D warnings
	cargo clippy --manifest-path examples/rust/Cargo.toml --all-targets --locked -- -D warnings

lint-features: ## Run clippy on all targets with the features of test-features, with warnings as errors
	cargo clippy --all-targets --locked --features=$(TEST_FEATURES) -- -D warnings

check-docs: ## Check the documentation with rustdoc, with warnings as errors
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --no-default-features --features=static,dependency
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --no-default-features --features=static,dependency --document-private-items
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --document-private-items

# configure makes the venv in configure, with DuckDB and the test runner of SQLLogicTest for Python,
# and detects the platform and the version of the extension.
configure: venv platform extension_version ## Make the venv of Python that the tests or the examples need

# The tests in test/sql that tokenize text need a dictionary, which the extension does not embed.
# dictionary downloads IPADIC and the model of the dependency filter for it from the Lindera
# release, and writes three configuration files, which e2e and e2e-release name: without any filter
# in LINDERA_TEST_CONFIG_FILE, with the filter of the dependencies in
# LINDERA_TEST_DEPENDENCY_CONFIG_FILE, and that of examples/cli, with the path of the dictionary
# changed, in LINDERA_TEST_SHARED_CONFIG_FILE.
# The paths are relative to the repository, where the tests run: an absolute path of Git Bash
# (/d/a/...) is not a path that the extension can open on Windows. The example in examples/wasm
# downloads the dictionaries of the version in its package.json, which has to be the same.
LINDERA_VERSION ?= 7.5.0
LINDERA_DICTIONARY ?= ipadic
DICTIONARY_ZIP := .tmp/lindera-$(LINDERA_DICTIONARY)-$(LINDERA_VERSION).zip
MODEL_ZIP := .tmp/lindera-dependency-$(LINDERA_DICTIONARY)-$(LINDERA_VERSION).zip
DICTIONARY_DIR := .tmp/dictionaries/$(LINDERA_VERSION)
DICTIONARY_PATH := $(DICTIONARY_DIR)/lindera-$(LINDERA_DICTIONARY)
MODEL_PATH := $(DICTIONARY_DIR)/lindera-dependency-$(LINDERA_DICTIONARY)/dependency.model
TEST_CONFIG_FILE := .tmp/lindera-$(LINDERA_DICTIONARY)-$(LINDERA_VERSION).yml
TEST_DEPENDENCY_CONFIG_FILE := .tmp/lindera-dependency-$(LINDERA_DICTIONARY)-$(LINDERA_VERSION).yml
TEST_SHARED_CONFIG_FILE := .tmp/lindera-shared-$(LINDERA_DICTIONARY)-$(LINDERA_VERSION).yml
TEST_CONFIG_FILES = LINDERA_TEST_CONFIG_FILE="$(TEST_CONFIG_FILE)" LINDERA_TEST_DEPENDENCY_CONFIG_FILE="$(TEST_DEPENDENCY_CONFIG_FILE)" LINDERA_TEST_SHARED_CONFIG_FILE="$(TEST_SHARED_CONFIG_FILE)"

$(DICTIONARY_ZIP) $(MODEL_ZIP):
	mkdir -p .tmp
	curl -fsSL -o $@.part https://github.com/lindera/lindera/releases/download/v$(LINDERA_VERSION)/$(notdir $@)
	mv $@.part $@

# The Python of the venv that `make configure` makes unpacks the archives: the Git Bash of the
# Windows runners has no unzip.
$(DICTIONARY_PATH)/metadata.json: $(DICTIONARY_ZIP) | configure/venv
	mkdir -p $(DICTIONARY_DIR)
	$(PYTHON_VENV_BIN) -m zipfile -e $< $(DICTIONARY_DIR)
	touch $@

$(MODEL_PATH): $(MODEL_ZIP) | configure/venv
	mkdir -p $(DICTIONARY_DIR)
	$(PYTHON_VENV_BIN) -m zipfile -e $< $(DICTIONARY_DIR)
	touch $@

$(TEST_CONFIG_FILE): $(DICTIONARY_PATH)/metadata.json
	printf 'segmenter:\n  mode: "normal"\n  dictionary: "%s"\n' "$(DICTIONARY_PATH)" > $@

$(TEST_DEPENDENCY_CONFIG_FILE): $(DICTIONARY_PATH)/metadata.json $(MODEL_PATH)
	printf 'segmenter:\n  mode: "normal"\n  dictionary: "%s"\ntoken_filters:\n  - kind: "japanese_dependency"\n    args:\n      model: "%s"\n' "$(DICTIONARY_PATH)" "$(MODEL_PATH)" > $@

$(TEST_SHARED_CONFIG_FILE): examples/cli/lindera.yml $(DICTIONARY_PATH)/metadata.json
	sed 's|^  dictionary: .*|  dictionary: "$(DICTIONARY_PATH)"|' $< > $@

dictionary: $(TEST_CONFIG_FILE) $(TEST_DEPENDENCY_CONFIG_FILE) $(TEST_SHARED_CONFIG_FILE) ## Download the files that the tests or the examples need from the release of Lindera into .tmp, and write a configuration file for them

# build, e2e and e2e-release run each step in a make of its own, one after the other, so that
# make -j does not build the extension before configure: check_configure stops a build that comes
# first. build writes the extension to build/release/lindera.duckdb_extension, and
# make build FEATURES=embed-ipadic one with IPADIC inside.
build: ## Build the extension in release mode
	$(MAKE) configure
	$(MAKE) release

# debug and release build the extension with the features in FEATURES, into build/debug and into
# build/release. They need configure first, as check_configure of extension-ci-tools says.
#
# They build one crate type with cargo rustc, in place of the rules of the CI tools, which run cargo
# build: that makes the crate type in Cargo.toml, a library for Rust, and with a cdylib next to it
# there, cargo would leave LTO out of the extension, without a warning.
# The rule of the CI tools that adds the metadata also asks for their build, which -o takes as done.
debug: build_library_debug ## Build the extension in debug mode
	$(MAKE) -o build_extension_library_debug build_extension_with_metadata_debug
release: build_library_release ## Build the extension in release mode, the last step of build
	$(MAKE) -o build_extension_library_release build_extension_with_metadata_release

build_library_debug: PROFILE=debug
build_library_release: PROFILE=release
build_library_release: PROFILE_FLAG=--release
build_library_debug build_library_release: check_configure
	cargo rustc --lib --crate-type $(CRATE_TYPE) $(PROFILE_FLAG) $(TARGET_INFO)
	mkdir -p $(EXTENSION_BUILD_PATH)/$(PROFILE)/extension/$(EXTENSION_NAME)
	cp $(TARGET_PATH)/$(PROFILE)/$(CRATE_LIBNAME) $(EXTENSION_BUILD_PATH)/$(PROFILE)/$(EXTENSION_LIB_FILENAME)

test: ## Run the tests of the Rust code, other than the end-to-end tests
	cargo test --locked

# test-features runs the unit tests that need the features in TEST_FEATURES, and builds the
# extension with them, in debug mode. On that build, it runs the SQL tests in test/sql with the
# dictionary and the model that the extension embeds, which the files in test/config and
# resources/lindera.yml name.
test-features: ## Run the tests and the checks that need the features of the dictionaries and the dependency filter
	cargo test --locked --features=$(TEST_FEATURES)
	$(MAKE) configure
	$(MAKE) debug FEATURES=$(TEST_FEATURES)
	LINDERA_TEST_CONFIG_FILE=test/config/ipadic.yml LINDERA_TEST_DEPENDENCY_CONFIG_FILE=test/config/dependency-ipadic.yml LINDERA_TEST_SHARED_CONFIG_FILE=resources/lindera.yml $(MAKE) test_debug

# test_debug and test_release run the SQL tests in test/sql on build/debug and on build/release,
# with the test runner in the venv. The tests that tokenize text run only when
# LINDERA_TEST_CONFIG_FILE names a configuration file, those of the dependency filter only when
# LINDERA_TEST_DEPENDENCY_CONFIG_FILE names one with the filter, and those of the files in
# resources/shared only when LINDERA_TEST_SHARED_CONFIG_FILE names that of resources/lindera.yml.
test_debug: test_extension_debug ## Run the end-to-end tests on the extension in debug mode, without building it
test_release: test_extension_release ## Run the end-to-end tests on the extension in release mode, without building it

# e2e and e2e-release run the SQL tests in test/sql on build/debug and on build/release, with the
# dictionary and the model that dictionary downloads, which TEST_CONFIG_FILES names. They then run
# the tests of examples/rust, an application that has the extension in its binary.
e2e: ## Build the extension in debug mode, and run the end-to-end tests
	$(MAKE) configure
	$(MAKE) debug
	$(MAKE) dictionary
	$(TEST_CONFIG_FILES) $(MAKE) test_debug
	$(TEST_CONFIG_FILES) cargo test --manifest-path examples/rust/Cargo.toml --locked

e2e-release: ## Build the extension in release mode, and run the end-to-end tests on it
	$(MAKE) configure
	$(MAKE) release
	$(MAKE) dictionary
	$(TEST_CONFIG_FILES) $(MAKE) test_release
	$(TEST_CONFIG_FILES) cargo test --manifest-path examples/rust/Cargo.toml --locked

# wasm builds the extension with the features in FEATURES into
# build/wasm_eh/release/lindera.duckdb_extension.wasm. wasm_eh, which extension-ci-tools defines, is
# the name of the platform of DuckDB-Wasm. It needs emcc of Emscripten.
wasm: ## Build the extension for DuckDB-Wasm
	$(MAKE) wasm_eh

# test-wasm needs Node.js and Chrome too. The dictionary comes after the build, as it needs the venv
# of configure.
test-wasm: ## Build the extension for DuckDB-Wasm, and test it and its example in Chrome
	$(MAKE) wasm
	$(MAKE) $(DICTIONARY_PATH)/metadata.json
	npm ci --prefix examples/wasm
	LINDERA_TEST_ARCHIVE="$(DICTIONARY_ZIP)" LINDERA_TEST_DICTIONARY="$(DICTIONARY_PATH)" npm test --prefix examples/wasm

# bench compares tokenize of this crate with tokenize of Lindera, which it calls: the difference is
# the cost of the copies for DuckDB. It needs neither the extension nor the dictionary in .tmp.
bench: ## Run benchmarks
	cargo bench --locked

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
