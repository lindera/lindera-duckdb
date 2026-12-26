# Build

This guide is for those who change the extension, or build it themselves. The extension is written in Rust, with [duckdb-neo](https://crates.io/crates/duckdb-neo), and built with the tooling of [extension-template-rs](https://github.com/duckdb/extension-template-rs).

## What the build needs

| Tool | For |
| --- | --- |
| Rust, the stable toolchain | The extension |
| Python 3 with `venv` | The scripts of the build, and the runner of the SQL tests |
| GNU Make | The targets below |
| Git | The submodule |

## Build the extension

```sh
git clone --recurse-submodules https://github.com/lindera/lindera-duckdb.git
cd lindera-duckdb
make build
```

The extension is written to `build/release/lindera.duckdb_extension`. It loads only into DuckDB v2.0.1, the version it is built for (`TARGET_DUCKDB_VERSION` in the `Makefile`). DuckDB loads it only with unsigned extensions allowed:

```sh
duckdb -unsigned
```

```sql
LOAD 'build/release/lindera.duckdb_extension';
```

`make` with no target lists the targets. [lindera-sqlite](https://github.com/lindera/lindera-sqlite) has all of them too, with the same names and descriptions, so a target that is added here belongs there as well.

| Target | What it does |
| --- | --- |
| `make configure` | Makes the venv of Python in `configure`, and detects the platform and the version of the extension |
| `make debug` | Builds the extension without optimization, into `build/debug`. It needs `make configure` first |
| `make release` | Builds the extension with optimization, into `build/release`. It needs `make configure` first |
| `make build` | Runs `make configure`, then `make release` |
| `make clean` | Removes the outputs of the build |
| `make clean-all` | Removes them, the venv, and the downloaded dictionaries too |

`make debug`, `make release`, and `make build` take `FEATURES`, for example to [embed a dictionary](../guide/embedded_dictionaries.md).

## The submodule

The Makefiles of the build are in the submodule `extension-ci-tools`. In a clone without `--recurse-submodules`, `make` checks out the submodule before it runs the target.

## The files of a build

On Linux, `make release` makes these files, in this order:

| File | What it is |
| --- | --- |
| `target/release/liblindera_duckdb.so` | The library that Cargo builds |
| `build/release/liblindera.so` | A copy of it, with the name that the scripts of `extension-ci-tools` expect |
| `build/release/lindera.duckdb_extension` | The library with metadata at its end: the platform, the version of DuckDB, and the version of the extension. DuckDB loads this file, and a release has it |

On macOS, the names of the libraries end with `.dylib`. On Windows, they are `lindera_duckdb.dll` and `lindera.dll`.

## Build on Windows

Run `make` in Git Bash, the shell of Git for Windows: the recipes run in its `sh`, with its commands such as `awk`. Git Bash has no `make` of its own: install GNU Make apart, for example with `winget install ezwinports.make`.

The Makefiles run Python as `python3`, and on Windows, `python3` and `python` can be aliases that open the Microsoft Store in place of Python. Name in `PYTHON_BIN` a command that runs your Python, one whose `--version` prints a version of Python, as the CI does. For the Python of `uv python install 3.12`:

```sh
python3.12 --version
export PYTHON_BIN=python3.12
make build
```

## Build for DuckDB-Wasm

This build also needs [Emscripten](https://emscripten.org/docs/getting_started/downloads.html) 6.0.9, the version that DuckDB-Wasm is built with, with `emcc` on the `PATH`:

```sh
rustup target add wasm32-unknown-emscripten
make wasm
```

The extension is written to `build/wasm_eh/release/lindera.duckdb_extension.wasm`. `make wasm` takes `FEATURES` too. With Node.js 22.12 or later, the [example](../guide/wasm.md#run-the-example) runs with this extension when `LINDERA_EXTENSION` is not set:

```sh
npm ci --prefix examples/wasm
npm start --prefix examples/wasm
```
