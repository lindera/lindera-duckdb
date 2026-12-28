# Release

The version of lindera-duckdb is that of the Lindera that it is built with. A release of Lindera is followed by one here, with the same number.

## 1. Change the version

In a pull request, change the version in all of these places:

| File | What |
| --- | --- |
| `Cargo.toml`, `Cargo.lock` | The version of the crate and of `lindera`, which is there twice |
| `Makefile` | `LINDERA_VERSION`, the version of the dictionaries that the tests download |
| `src/lib.rs` | The example of a `Cargo.toml` in the documentation |
| `examples/rust/Cargo.toml`, `examples/rust/Cargo.lock` | The version of `lindera` |
| `examples/wasm/package.json`, `examples/wasm/package-lock.json` | The version of the example, which is that of the dictionary it downloads |
| `README.md`, `examples/cli/README.md` | The names of the archives |
| `docs/src`, `docs/ja/src` | The names of the archives, and the example of a `Cargo.toml` |

This command lists what is left of an old version:

```sh
git grep -nF 7.4.3
```

In the same pull request, check that the feature `embed-cjk` in `Cargo.toml` still has the dictionaries of the `embed-cjk` of Lindera.

## 2. Try the release workflow

On `main`, start the workflow `release.yml` by hand. It builds and tests the archives for every platform, and publishes nothing.

## 3. Tag

```sh
make tag
```

It reads the version from `Cargo.toml`, makes the tag, such as `v7.4.3`, on the commit that is checked out, and pushes it. Check out the merge on `main` first.

The tag starts `release.yml`, which does this in order:

1. Builds and tests the extension for the six platforms and for DuckDB-Wasm
2. Publishes the release on GitHub, with an archive for each of them
3. Publishes the crate on crates.io
4. Opens an issue in this repository, which asks for the pull request to DuckDB Community Extensions

**A version on crates.io cannot be deleted or replaced.** An error that is found after the tag needs a new version.

## 4. DuckDB Community Extensions

The extension is in the [DuckDB Community Extensions](https://github.com/duckdb/community-extensions), where each version needs a pull request of its own. Until it is merged, `INSTALL lindera FROM community` gives the version before. The pull request changes `extensions/lindera/description.yml`:

- `version`: the new version
- `ref`: the full SHA of the commit of the tag

The issue that the workflow opened has these two lines with their new values, a link to edit the file on GitHub, and the title and the body of the pull request. It is assigned to the person who pushed the tag. Close it when a version is not to be submitted.

Open it right after the release. Until it is merged, the README and [Quick Start](../guide/quickstart.md) install the extension of the version before with the dictionary of the new one. That works only when `format_version` in the `metadata.json` of the two dictionaries is the same. When it changed, keep the old version of the dictionary in these pages until the pull request is merged.

The build there uses the head of `extension-ci-tools` for the version of DuckDB, and not the commit of the submodule here, and a version of Rust of its own.

## A new version of DuckDB

The extension loads only into the version of DuckDB that it is built for, so a new DuckDB needs a new release here. These have to change together:

- `TARGET_DUCKDB_VERSION` in the `Makefile`, and `api_version` of the entry point in `src/lib.rs`
- `duckdb-neo` in `Cargo.toml`, and `duckdb` in `examples/rust/Cargo.toml` and in [Rust Applications](../guide/rust.md)
- The submodule `extension-ci-tools`, which has a branch for each version of DuckDB
- `@duckdb/duckdb-wasm` in `examples/wasm/package.json`, and Emscripten in the workflows
- The version in the pages of this documentation

Community Extensions builds every extension again for a new version of DuckDB. To have this one ready on the day of the release, open a pull request there before it, which adds `ref_next` to `description.yml`: the full SHA of a commit that works with the new version. It takes the place of `ref` when DuckDB is released. [Community Extension Development](https://duckdb.org/community_extensions/development) has the details.
