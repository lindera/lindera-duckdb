# アーキテクチャ

lindera-duckdb は、DuckDB のスカラー関数（拡張の C API）と、Lindera の `Tokenizer` をつなぎます。テキストを解析するコードは持ちません。

## 設計の原則

- **Lindera にない関数は足しません。** `lindera_tokenize` は Lindera の `tokenize` そのものです。トークンを空白でつなぐ処理のように、結果から SQL で作れるものは関数にしません
- **フィルターは設定ファイルに置きます。** 関数にオプションはありません。何を除き、何を変えるかは、Lindera のほかのバインディングと同じく `lindera.yml` で決めます
- **リリースに辞書を入れません。** 利用者が必要な辞書をダウンロードします。`embed-*` の feature は、自分でビルドする人のためのものです
- **[lindera-sqlite](https://github.com/lindera/lindera-sqlite) と同じ形にします。** リポジトリの構成、`Makefile` の target、ワークフロー、feature の名前を揃えています

## ソースの構成

| ファイル | 内容 |
| --- | --- |
| `src/lib.rs` | 設定と関数を登録するエントリーポイントと、Rust のアプリケーション向けの公開関数 |
| `src/config.rs` | 設定 `lindera_config_file` と、環境変数 `LINDERA_CONFIG_FILE` との優先順 |
| `src/bind.rs` | クエリが使うトークナイザーを持つ `TokenizerBind` |
| `src/cache.rs` | プロセス全体で共有する、設定ファイルごとのトークナイザー |
| `src/wasm.rs` | DuckDB-Wasm で `cache.rs` の代わりになるもの |
| `src/tokenize.rs` | `lindera_tokenize` の結果の型、実行、登録 |
| `benches/bench.rs` | [ベンチマーク](lint_and_benchmark.md#ベンチマーク) |
| `test/sql/` | [SQL テスト](testing.md#sql-テストの書き方) |
| `resources/` | 設定ファイルの例 |
| `examples/` | CLI、Rust、DuckDB-Wasm の例 |

## LOAD から結果までの流れ

1. **`LOAD`。** DuckDB が `src/lib.rs` のエントリーポイント `entrypoint` を呼び、設定と関数を登録します。辞書はまだ読みません
2. **bind。** DuckDB がクエリの計画を立てるときに、`TokenizerBind::new` がトークナイザーを選びます。設定が指すファイル、アプリケーションが登録したトークナイザー、`LINDERA_CONFIG_FILE` が指すファイルの順です。クエリは、選んだトークナイザーを最後まで使います
3. **cache。** `cache::tokenizer` が、そのファイルのトークナイザーを返します。なければ作ります。キーはファイルの正規化したパスです。ファイルの更新時刻が変わっていたら作り直します。辞書のファイルは見ません
4. **実行。** DuckDB が `Tokenize::exec` を、行のまとまり（chunk）ごとに複数のスレッドから呼びます。入れ子のリストは、書き込む前に各階層の大きさを決める必要があるので、先にすべての行を分かち書きし、その後で結果のベクトルに書きます

`Tokenizer::tokenize` は `&self` を取るので、スレッドは 1 つの `Arc<Tokenizer>` をロックなしで共有します。cache のロックを取るのは bind の間だけです。トークナイザーを作っている間もロックを保持し、2 つのクエリが同じ辞書を二重に読むのを防ぎます。

この関数は、「常に同じ結果を返す」ではなく「1 つのクエリの中では同じ結果を返す」関数として登録しています。設定はクエリの間で変わりうるので、DuckDB が前のクエリの結果を使い回さないようにするためです。

## エラー

利用者が起こしうるエラーのメッセージは `lindera:` で始まり、DuckDB は `Invalid Input Error` として表示します。説明は[トラブルシューティング](../guide/troubleshooting.md)にあります。エラーを増やしたら、そこにも足してください。

## feature

ビルドには、DuckDB の関数をどこから得るかを決める次の 2 つの feature のどちらかが必要です。

| feature | クレートの役割 | DuckDB の関数を提供するもの |
| --- | --- | --- |
| `extension`（既定で有効） | DuckDB がファイルから読み込む拡張 | 拡張を読み込んだプロセス |
| `static` | Rust のアプリケーション向けのライブラリ | アプリケーションの `duckdb` |

`dependency` も既定で有効で、トークンフィルター `japanese_dependency` を加えます。`embed-*` の feature は、[辞書とモデル](../guide/embedded_dictionaries.md)を組み込みます。

`Cargo.toml` の crate type は Rust 用のライブラリです。`Makefile` は同じソースから、`cargo rustc --crate-type cdylib` で拡張をビルドします。DuckDB-Wasm 用は `staticlib` としてビルドし、`emcc` でリンクします。

## DuckDB-Wasm

ブラウザでは、Rust の標準ライブラリからファイルが見えません。`src/wasm.rs` は、設定ファイル、辞書、ユーザー辞書を DuckDB のファイルシステムを通して読みます。`src/cache.rs` との違いは 2 つです。

- 更新時刻が得られないので、設定ファイルの内容が変わったときにトークナイザーを作り直します
- `japanese_dependency` のモデルのように、フィルターが指すファイルは読みません。組み込む必要があります
