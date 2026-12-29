# クイックスタート

空のディレクトリから始めて、日本語のテキストを全文検索するまでの手順です。DuckDB CLI v2.0.1 を使います。コマンドは Linux と macOS 用です。Windows の PowerShell では、辞書を[設定](configuration.md#辞書のダウンロード)のページのコマンドでダウンロードしてください。

## 1. 辞書のダウンロード

```sh
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.5.0/lindera-ipadic-7.5.0.zip
unzip lindera-ipadic-7.5.0.zip
```

辞書のディレクトリ `lindera-ipadic` ができます。

## 2. 設定ファイルの作成

辞書のディレクトリを指定したファイル `lindera.yml` を作ります。

```yaml
segmenter:
  mode: "normal"
  dictionary: "lindera-ipadic"
```

## 3. 拡張のインストール

同じディレクトリで DuckDB を起動します。

```sh
duckdb
```

拡張をインストールして読み込み、設定ファイルを指定します。

```sql
INSTALL lindera FROM community;
LOAD lindera;
SET lindera_config_file = 'lindera.yml';
```

`INSTALL` を実行するのは最初の 1 回だけです。拡張は、[ダウンロードしたファイルからインストール](installation.md#ダウンロードしたファイルからのインストール)することもできます。

## 4. 分かち書き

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

## 5. 検索

各テキストのトークンを空白でつないだ列を持つ表を作り、その列に `fts` の索引を張ります。

```sql
INSTALL fts;
LOAD fts;

CREATE TABLE docs AS
SELECT id, body, array_to_string([t.surface FOR t IN lindera_tokenize(body)], ' ') AS body_tokens
FROM (VALUES
  (1, '関西国際空港限定トートバッグを買った。'),
  (2, '東京国際空港で限定のお土産を買った。'),
  (3, '関西の空港から東京へ飛んだ。'),
  (4, '大阪で全文検索の実験をした。')
) AS v(id, body);

PRAGMA create_fts_index('docs', 'id', 'body_tokens', stemmer = 'none', stopwords = 'none', lower = 0, strip_accents = 0, ignore = '[\s[:punct:]]+');
```

検索語も同じ方法で分かち書きします。

```sql
SELECT id, body, score
FROM (
  SELECT id, body, fts_main_docs.match_bm25(id, array_to_string([t.surface FOR t IN lindera_tokenize('東京 限定')], ' ')) AS score
  FROM docs
)
WHERE score IS NOT NULL
ORDER BY score DESC;
```

```text
┌───────┬────────────────────────────────────────┬────────────────────┐
│  id   │                  body                  │       score        │
│ int32 │                varchar                 │       double       │
├───────┼────────────────────────────────────────┼────────────────────┤
│     2 │ 東京国際空港で限定のお土産を買った。   │ 0.5435444414148776 │
│     1 │ 関西国際空港限定トートバッグを買った。 │ 0.3373472873660701 │
│     3 │ 関西の空港から東京へ飛んだ。           │ 0.3076541275979074 │
└───────┴────────────────────────────────────────┴────────────────────┘
```

## 次に読むページ

- [設定](configuration.md)：ほかの辞書と、助詞を除いたり文字を正規化したりするフィルター
- [全文検索](full_text_search.md)：各手順の意味と注意点
- リポジトリの [`examples/cli`](https://github.com/lindera/lindera-duckdb/tree/main/examples/cli)：同じような検索を、自分でビルドした拡張で実行するファイル。数を変換し、大文字と小文字を区別しないフィルターを使う
