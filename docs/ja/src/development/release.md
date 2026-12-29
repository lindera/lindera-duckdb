# リリース

lindera-duckdb のバージョンは、ビルドに使う Lindera のバージョンに揃えます。Lindera のリリースの後に、同じ番号でリリースします。

## 1. バージョンの変更

プルリクエストで、次の場所のバージョンをすべて変えます。

| ファイル | 内容 |
| --- | --- |
| `Cargo.toml`、`Cargo.lock` | クレートのバージョンと、`lindera` のバージョン（2 か所） |
| `Makefile` | テストがダウンロードする辞書のバージョンの `LINDERA_VERSION` |
| `src/lib.rs` | ドキュメントの中の `Cargo.toml` の例 |
| `examples/rust/Cargo.toml`、`examples/rust/Cargo.lock` | `lindera` のバージョン |
| `examples/wasm/package.json`、`examples/wasm/package-lock.json` | 例のバージョン。例がダウンロードする辞書のバージョンになる |
| `README.md`、`examples/cli/README.md` | ダウンロードするファイルの名前 |
| `docs/src`、`docs/ja/src` | ダウンロードするファイルの名前と、`Cargo.toml` の例 |

次のコマンドで、残っている古いバージョンを探せます。

```sh
git grep -nF 7.5.0
```

同じプルリクエストで、`Cargo.toml` の feature `embed-cjk` の辞書が、Lindera の `embed-cjk` の辞書と同じままかを確かめます。

## 2. リリースのワークフローの試行

`main` で、ワークフロー `release.yml` を手動で実行します。すべてのプラットフォームの zip ファイルをビルドしてテストしますが、何も公開しません。

## 3. タグ

```sh
make tag
```

`Cargo.toml` からバージョンを読み、checkout しているコミットに `v7.5.0` のようなタグを付けて push します。先に、`main` の merge のコミットを checkout しておきます。

タグを push すると `release.yml` が動き、次を順に行います。

1. 6 つのプラットフォームと DuckDB-Wasm の拡張をビルドしてテストする
2. それぞれの zip ファイルを付けて、GitHub でリリースを公開する
3. crates.io でクレートを公開する
4. DuckDB Community Extensions へのプルリクエストを促す Issue を、このリポジトリに作る

**crates.io のバージョンは、削除も差し替えもできません。** タグの後に誤りが見つかったら、新しいバージョンを出します。

## 4. DuckDB Community Extensions

拡張は [DuckDB Community Extensions](https://github.com/duckdb/community-extensions) に登録されています。登録先では、バージョンごとにプルリクエストが必要です。merge されるまで、`INSTALL lindera FROM community` では前のバージョンがインストールされます。プルリクエストでは、`extensions/lindera/description.yml` の次の値を変えます。

- `version`：新しいバージョン
- `ref`：タグのコミットの完全な SHA

ワークフローが作った Issue に、この 2 行の新しい値、GitHub でファイルを編集するページへのリンク、プルリクエストのタイトルと本文があります。Issue は、タグを push した人に割り当てられます。登録先に出さないバージョンでは、Issue を閉じてください。

プルリクエストは、リリースの直後に出します。merge されるまで、README と[クイックスタート](../guide/quickstart.md)の手順では、前のバージョンの拡張と新しいバージョンの辞書を使うことになります。この組み合わせは、2 つの辞書の `metadata.json` の `format_version` が同じときだけ動きます。変わったときは、プルリクエストが merge されるまで、これらのページの辞書を前のバージョンのままにします。

登録先のビルドは、DuckDB のバージョンに対応する `extension-ci-tools` のブランチの先頭を使います。このリポジトリの submodule のコミットではありません。Rust のバージョンも登録先で決まっています。

## DuckDB の新しいバージョンへの対応

拡張はビルドの対象にしたバージョンの DuckDB でしか読み込めないので、DuckDB の新しいバージョンには、拡張の新しいリリースが必要です。次をまとめて変えます。

- `Makefile` の `TARGET_DUCKDB_VERSION` と、`src/lib.rs` のエントリーポイントの `api_version`
- `Cargo.toml` の `duckdb-neo` と、`examples/rust/Cargo.toml` と [Rust のアプリケーション](../guide/rust.md)の `duckdb`
- submodule の `extension-ci-tools`。DuckDB のバージョンごとにブランチがあります
- `examples/wasm/package.json` の `@duckdb/duckdb-wasm` と、ワークフローの Emscripten
- このドキュメントのページにある DuckDB のバージョン

Community Extensions は、DuckDB の新しいバージョンに合わせて、すべての拡張をビルドし直します。DuckDB のリリースの当日から使えるようにするには、リリースの前に、`description.yml` に `ref_next` を足すプルリクエストを登録先に出します。値は、新しいバージョンで動くコミットの完全な SHA です。DuckDB がリリースされると、`ref` と入れ替わります。詳細は [Community Extension Development](https://duckdb.org/community_extensions/development) にあります。
