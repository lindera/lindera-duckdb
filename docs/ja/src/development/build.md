# ビルド

このガイドは、拡張を変更する人と、自分でビルドする人のためのものです。拡張は [duckdb-neo](https://crates.io/crates/duckdb-neo) を使って Rust で書かれ、[extension-template-rs](https://github.com/duckdb/extension-template-rs) の仕組みでビルドします。

## 必要なツール

| ツール | 用途 |
| --- | --- |
| Rust の stable のツールチェーン | 拡張のビルド |
| `venv` の使える Python 3 | ビルドのスクリプトと、SQL テストの実行 |
| GNU Make | 以下の target |
| Git | submodule |

## 拡張のビルド

```sh
git clone --recurse-submodules https://github.com/lindera/lindera-duckdb.git
cd lindera-duckdb
make build
```

拡張は `build/release/lindera.duckdb_extension` にできます。読み込めるのは、ビルドの対象の DuckDB v2.0.1 だけです（`Makefile` の `TARGET_DUCKDB_VERSION`）。DuckDB は、署名のない拡張を許可したときだけ、この拡張を読み込みます。

```sh
duckdb -unsigned
```

```sql
LOAD 'build/release/lindera.duckdb_extension';
```

`make` を target なしで実行すると、target の一覧が出ます。[lindera-sqlite](https://github.com/lindera/lindera-sqlite) にも、同じ名前と説明の target がすべてあります。ここに target を足すときは、lindera-sqlite にも足します。

| target | すること |
| --- | --- |
| `make configure` | `configure` に Python の venv を作り、プラットフォームと拡張のバージョンを調べる |
| `make debug` | 最適化なしでビルドし、`build/debug` に出力する。先に `make configure` が必要 |
| `make release` | 最適化ありでビルドし、`build/release` に出力する。先に `make configure` が必要 |
| `make build` | `make configure` と `make release` を順に実行する |
| `make clean` | ビルドの出力を消す |
| `make clean-all` | ビルドの出力に加えて、venv とダウンロードした辞書も消す |

`make debug`、`make release`、`make build` には `FEATURES` を渡せます。[辞書を組み込む](../guide/embedded_dictionaries.md)ときなどに使います。

## submodule

ビルドの Makefile は、submodule の `extension-ci-tools` にあります。`--recurse-submodules` を付けずに clone した場合は、`make` が target の前に submodule を checkout します。

## ビルドでできるファイル

Linux の `make release` は、次のファイルをこの順に作ります。

| ファイル | 内容 |
| --- | --- |
| `target/release/liblindera_duckdb.so` | Cargo がビルドしたライブラリ |
| `build/release/liblindera.so` | そのコピー。`extension-ci-tools` のスクリプトが求める名前にしたもの |
| `build/release/lindera.duckdb_extension` | ライブラリの末尾にメタデータ（プラットフォーム、DuckDB のバージョン、拡張のバージョン）を付けたもの。DuckDB が読み込み、リリースで配布するのはこのファイル |

macOS では、ライブラリの拡張子が `.dylib` になります。Windows では、`lindera_duckdb.dll` と `lindera.dll` になります。

## Windows でのビルド

`make` は、Git for Windows のシェルの Git Bash で実行します。レシピが Git Bash の `sh` と、`awk` などのコマンドを使うためです。Git Bash には `make` が入っていないので、`winget install ezwinports.make` などで GNU Make を別に入れます。

Makefile は Python を `python3` という名前で呼びます。Windows の `python3` と `python` は、Python ではなく Microsoft Store を開くエイリアスになっていることがあります。`--version` で Python のバージョンが表示されるコマンドを選び、CI と同じように `PYTHON_BIN` で指定してください。`uv python install 3.12` で入れた Python の例を示します。

```sh
python3.12 --version
export PYTHON_BIN=python3.12
make build
```

## DuckDB-Wasm 用のビルド

[Emscripten](https://emscripten.org/docs/getting_started/downloads.html) 6.0.9 も必要です。DuckDB-Wasm のビルドに使われているバージョンで、`emcc` に `PATH` を通しておきます。

```sh
rustup target add wasm32-unknown-emscripten
make wasm
```

拡張は `build/wasm_eh/release/lindera.duckdb_extension.wasm` にできます。`make wasm` にも `FEATURES` を渡せます。Node.js 22.12 以降があれば、[例](../guide/wasm.md#例の実行)をこの拡張で動かせます。そのときは `LINDERA_EXTENSION` を設定しません。

```sh
npm ci --prefix examples/wasm
npm start --prefix examples/wasm
```
