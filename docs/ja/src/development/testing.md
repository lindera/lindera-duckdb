# テスト

| target | 確かめること |
| --- | --- |
| `make test` | Rust のコードの単体テスト。テストには IPADIC を組み込むが、拡張には組み込まない |
| `make e2e` | DuckDB での拡張の動作。debug でビルドして読み込み、すべての SQL テストを実行する。続けて `examples/rust` のテストを実行し、そのときに DuckDB の共有ライブラリをダウンロードする |
| `make e2e-release` | 同じことを release のビルドで行う。CI は、すべてのプラットフォームでこれを実行する |
| `make test-features` | IPADIC、UniDic、JUMAN と、IPADIC 用のモデルを組み込む feature を付けた単体テストと SQL テスト |
| `make test-wasm` | Chrome での、DuckDB-Wasm 用の拡張とその例の動作。[DuckDB-Wasm 用のビルド](build.md#duckdb-wasm-用のビルド)に必要なツールと Chrome を使う |

## SQL テスト

`make e2e` と `make e2e-release` は、利用者が読み込むのと同じ形のファイル `lindera.duckdb_extension` を、Python のパッケージ `duckdb` に入っている DuckDB v2.0.1 でテストします。IPADIC とそのモデルを Lindera のリリースから `.tmp` にダウンロードし、設定ファイルを必要とする 3 つのテストのために 1 つずつ設定ファイルを書きます。

| ファイル | 確かめること | 環境変数 |
| --- | --- | --- |
| `test/sql/lindera.test` | 辞書なしでの、登録、設定、エラー | なし |
| `test/sql/lindera_dictionary.test` | トークン、NULL と空文字列、行数の多い入力、`fts` での検索 | `LINDERA_TEST_CONFIG_FILE` |
| `test/sql/lindera_dependency.test` | 係り受け | `LINDERA_TEST_DEPENDENCY_CONFIG_FILE` |
| `test/sql/lindera_shared.test` | [共通のファイル](#lindera-sqlite-と-lindera-tantivy-との共通のファイル)のトークンと検索の結果 | `LINDERA_TEST_SHARED_CONFIG_FILE` |

環境変数が設定されていないテストは**スキップ**され、全体は成功として終わります。`make test_release` は、ビルドも環境変数の設定も行わないので、単独で実行すると最初のファイルしか動きません。

`make e2e-release` を 1 回実行した後は、ビルドなしでテストを実行し直せます。

```sh
LINDERA_TEST_CONFIG_FILE=.tmp/lindera-ipadic-7.5.0.yml \
LINDERA_TEST_DEPENDENCY_CONFIG_FILE=.tmp/lindera-dependency-ipadic-7.5.0.yml \
LINDERA_TEST_SHARED_CONFIG_FILE=.tmp/lindera-shared-ipadic-7.5.0.yml \
make test_release
```

## lindera-sqlite と lindera-tantivy との共通のファイル

lindera-duckdb、[lindera-sqlite](https://github.com/lindera/lindera-sqlite)、[lindera-tantivy](https://github.com/lindera/lindera-tantivy) は、IPADIC 用の同じ設定を持ち、同じ文、文書、クエリでテストします。結果が違えば、エンジンの違いか不具合です。

| ファイル | 内容 |
| --- | --- |
| `resources/lindera.yml` | 設定 |
| `resources/shared/tokens.tsv` | 文と、そのトークン |
| `resources/shared/documents.tsv` | 検索する文書 |
| `resources/shared/queries.tsv` | クエリと、そのすべての語を含む文書 |

`resources/lindera.yml` の単体テストは `tokens.tsv` を読み、`test/sql/lindera_shared.test` は `resources/shared` の 3 つのファイルを読みます。このテストが使う設定は、`make e2e` と `make e2e-release` では辞書をディレクトリで指定する `examples/cli/lindera.yml`、`make test-features` では `resources/lindera.yml` です。フィルターを変えるときは、両方を変えます。

これらのファイルは、1 バイトも違わないように、3 つのリポジトリで一緒に変えます。次のコマンドは lindera-sqlite のファイルと比べ、同じなら何も表示しません。

```sh
curl -fsSL https://raw.githubusercontent.com/lindera/lindera-sqlite/main/resources/shared/tokens.tsv | cmp - resources/shared/tokens.tsv
```

## SQL テストの書き方

`test/sql` のファイルは [SQLLogicTest](https://duckdb.org/docs/stable/dev/sqllogictest/intro) の形式です。このディレクトリの `*.test` がすべて実行されます。

```text
require lindera

require-env LINDERA_TEST_CONFIG_FILE

statement ok
SET lindera_config_file = '${LINDERA_TEST_CONFIG_FILE}';

query I
SELECT len(lindera_tokenize('東京に行く'));
----
3
```

- `require lindera` が拡張を読み込みます
- 分かち書きをするテストには `require-env` を書きます。DuckDB Community Extensions の CI は、辞書なしでテストを実行するためです
- 結果の列はタブで区切ります
- ベクトルの読み書きを変えたときは、chunk の大きさの 2,048 行を超える入力でもテストします

新しいテストは、対象の変更を外すと失敗することを確かめてください。

## CI

| ワークフロー | 動くとき | 内容 |
| --- | --- | --- |
| `regression.yml` | すべてのプルリクエストと、`main` への push | [lint](lint_and_benchmark.md) とテスト。`make test` と `make e2e-release` は 6 つのプラットフォームで、`make test-features` と `make test-wasm` は Linux で実行する |
| `periodic.yml` | 毎週日曜日 | `make test` と `make e2e-release`。Rust の stable と beta で実行し、Linux では nightly でも実行する |
| `release.yml` | タグの push か、手動での実行 | すべてのプラットフォームでのテストと、[リリース](release.md) |
| `deploy-docs.yml` | `docs/` の変更 | [ドキュメント](documentation.md)のビルドと公開 |
