# リリース

lindera-duckdb の版は、ビルドに使う Lindera の版に揃えます。Lindera のリリースの後に、同じ番号でリリースします。

## 1. 版の変更

プルリクエストで、次の場所の版をすべて変えます。

| ファイル | 内容 |
| --- | --- |
| `Cargo.toml`、`Cargo.lock` | クレートの版と、`lindera` の版（2 か所） |
| `Makefile` | テストがダウンロードする辞書の版の `LINDERA_VERSION` |
| `src/lib.rs` | ドキュメントの中の `Cargo.toml` の例 |
| `examples/rust/Cargo.toml`、`examples/rust/Cargo.lock` | `lindera` の版 |
| `examples/wasm/package.json`、`examples/wasm/package-lock.json` | 例の版。例がダウンロードする辞書の版になる |
| `README.md`、`examples/cli/README.md` | ダウンロードするファイルの名前 |
| `docs/src`、`docs/ja/src` | ダウンロードするファイルの名前と、`Cargo.toml` の例 |

次のコマンドで、残っている古い版を探せます。

```sh
git grep -nF 7.4.3
```

同じプルリクエストで、`Cargo.toml` の feature `embed-cjk` の辞書が、Lindera の `embed-cjk` の辞書と同じままかを確かめます。

## 2. リリースのワークフローの試行

`main` で、ワークフロー `release.yml` を手動で実行します。すべてのプラットフォームの zip ファイルをビルドしてテストしますが、何も公開しません。

## 3. タグ

```sh
make tag
```

`Cargo.toml` から版を読み、checkout しているコミットに `v7.4.3` のようなタグを付けて push します。先に、`main` の merge のコミットを checkout しておきます。

タグを push すると `release.yml` が動き、次を順に行います。

1. 6 つのプラットフォームと DuckDB-Wasm の拡張をビルドしてテストする
2. それぞれの zip ファイルを付けて、GitHub でリリースを公開する
3. crates.io でクレートを公開する

**crates.io の版は、削除も差し替えもできません。** タグの後に誤りが見つかったら、新しい版を出します。

## 4. DuckDB Community Extensions

拡張は [DuckDB Community Extensions](https://github.com/duckdb/community-extensions) に申請しています。登録先では、版ごとにプルリクエストが必要です。`extensions/lindera/description.yml` の次の値を変えます。

- `version`：新しい版
- `ref`：タグのコミットの完全な SHA

登録先のビルドは、DuckDB の版に対応する `extension-ci-tools` のブランチの先頭を使います。このリポジトリの submodule のコミットではありません。Rust の版も登録先で決まっています。

## DuckDB の新しい版への対応

拡張はビルドの対象にした版の DuckDB でしか読み込めないので、DuckDB の新しい版には、拡張の新しいリリースが必要です。次をまとめて変えます。

- `Makefile` の `TARGET_DUCKDB_VERSION` と、`src/lib.rs` のエントリーポイントの `api_version`
- `Cargo.toml` の `duckdb-neo` と、`examples/rust/Cargo.toml` と [Rust のアプリケーション](../guide/rust.md)の `duckdb`
- submodule の `extension-ci-tools`。DuckDB の版ごとにブランチがあります
- `examples/wasm/package.json` の `@duckdb/duckdb-wasm` と、ワークフローの Emscripten
- このドキュメントのページにある DuckDB の版
