# lindera-duckdb

[English](https://lindera.github.io/lindera-duckdb/)

lindera-duckdb は、日本語、韓国語、中国語の形態素解析器 [Lindera](https://github.com/lindera/lindera) でテキストを分かち書きする DuckDB の拡張です。拡張の名前は `lindera` で、SQL に関数 `lindera_tokenize` を 1 つ追加します。

```sql
SELECT t.surface, t.details[1] AS pos
FROM (SELECT unnest(lindera_tokenize('東京に行く')) AS t);
```

```text
┌─────────┬─────────┐
│ surface │   pos   │
│ varchar │ varchar │
├─────────┼─────────┤
│ 東京    │ 名詞    │
│ に      │ 助詞    │
│ 行く    │ 動詞    │
└─────────┴─────────┘
```

## 用途

DuckDB の [`fts` 拡張](https://duckdb.org/docs/stable/core_extensions/full_text_search)は、BM25 で文書に順位を付けます。ただし、使えるのは組み込みの 2 つのトークナイザーだけで、空白と記号で区切るか、漢字と仮名を 1 文字ずつに分けます。日本語と中国語は単語の間に空白がなく、韓国語は助詞が単語に付くため、`fts` だけでは単語を見つけられません。lindera-duckdb を使うと、Lindera が見つけたトークンを `fts` の索引に入れられます。手順は[全文検索](guide/full_text_search.md)にあります。

この関数は、トークンごとの品詞などの詳細と、日本語の文の[係り受け](guide/dependency.md)も返します。

## 動作環境

| | 対応するもの |
| --- | --- |
| DuckDB | v2.0.1 だけ。この種類の拡張は、ビルドの対象にしたバージョンでしか読み込めません |
| プラットフォーム | Linux、macOS、Windows（それぞれ x86_64 と ARM64）と、[DuckDB-Wasm](guide/wasm.md) |
| 辞書 | 日本語は IPADIC、IPADIC NEologd、UniDic、JUMAN、SudachiDict。韓国語は ko-dic。中国語は CC-CEDICT と Jieba |

配布している拡張には辞書が入っていません。必要な辞書を最初に 1 回ダウンロードします。

## 読むページ

| 目的 | ページ |
| --- | --- |
| 拡張を試す | [クイックスタート](guide/quickstart.md) |
| 拡張を入れる | [インストール](guide/installation.md) |
| 辞書を選ぶ、トークンを絞り込む | [設定](guide/configuration.md) |
| 関数が返す値を調べる | [関数 lindera_tokenize](guide/function.md) |
| テキストを検索する | [全文検索](guide/full_text_search.md) |
| 拡張の中に辞書を入れる | [辞書の組み込み](guide/embedded_dictionaries.md) |
| Rust のプログラムで使う | [Rust のアプリケーション](guide/rust.md) |
| ブラウザで使う | [DuckDB-Wasm](guide/wasm.md) |
| エラーの意味を調べる | [トラブルシューティング](guide/troubleshooting.md) |
| 拡張そのものを変更する | 開発者ガイドの最初のページの[ビルド](development/build.md) |

## ライセンス

lindera-duckdb は [MIT ライセンス](https://github.com/lindera/lindera-duckdb/blob/main/LICENSE)で公開しています。辞書のライセンスは辞書ごとに異なり、配布物の中の `NOTICE.txt` に書かれています。
