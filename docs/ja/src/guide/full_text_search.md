# 全文検索

DuckDB の [`fts` 拡張](https://duckdb.org/docs/stable/core_extensions/full_text_search)が受け付けるのは、組み込みの 2 つのトークナイザーだけです。空白と記号で区切るものと、漢字と仮名を 1 文字ずつに分けるもので、どちらも日本語の単語を見つけられません。そこで、`fts` に渡す前に分かち書きします。

1. 各テキストのトークンを空白でつないだ列を作る
2. その列に FTS の索引を張る
3. 検索語も同じ方法で分かち書きしてから `match_bm25` に渡す

例では、[フィルターなし](configuration.md#設定ファイルの作成)の IPADIC を使います。

## 列の作成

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
```

## 索引の作成

語幹の抽出、英語のストップワード、小文字への変換、アクセント記号の除去を切ります。どれも、Lindera が見つけた単語には向かない処理です。アクセント記号の除去は仮名の濁点と半濁点も取り除くので、切らないと「バス」の検索で「ハス」と「パス」も見つかります。

`ignore` は、`fts` が取り除いて単語の区切りにする文字のパターンです。既定のパターンは ASCII の記号と一緒に ASCII の数字も取り除くので、トークン「35」は索引に入らず、「35」で検索しても何も見つかりません。`'[\s[:punct:]]+'` は空白と ASCII の記号だけを取り除くので、数字が残ります。1,200 の `,` のような記号のトークンも単語にならず、記号を含む検索語とは一致しません。

```sql
PRAGMA create_fts_index('docs', 'id', 'body_tokens', stemmer = 'none', stopwords = 'none', lower = 0, strip_accents = 0, ignore = '[\s[:punct:]]+');
```

## いずれかの単語を含む文書の検索

検索語のいずれかの単語を含む文書を、順位の高い順に取り出します。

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

## すべての単語を含む文書の検索

`conjunctive := 1` を付けると、すべての単語を含む文書だけになります。

```sql
SELECT id, body, score
FROM (
  SELECT id, body, fts_main_docs.match_bm25(id, array_to_string([t.surface FOR t IN lindera_tokenize('東京 限定')], ' '), conjunctive := 1) AS score
  FROM docs
)
WHERE score IS NOT NULL
ORDER BY score DESC;
```

```text
┌───────┬──────────────────────────────────────┬────────────────────┐
│  id   │                 body                 │       score        │
│ int32 │               varchar                │       double       │
├───────┼──────────────────────────────────────┼────────────────────┤
│     2 │ 東京国際空港で限定のお土産を買った。 │ 0.5435444414148776 │
└───────┴──────────────────────────────────────┴────────────────────┘
```

## 単語の位置とフレーズ検索

`fts` に渡るのは、残ったトークンを空白でつないだ文字列だけです。[フィルター](configuration.md#トークンのフィルター)で除いたトークンの場所に空きは残らず、前後の単語が隣り合います。Lucene とは違います。Lucene のフィルターは、除いたトークンの分だけ[位置を空けておけます](https://lucene.apache.org/core/10_3_1/core/org/apache/lucene/analysis/tokenattributes/PositionIncrementAttribute.html)。

上の `match_bm25` の検索は位置を使わないので、この違いは影響しません。影響するのは、索引を `layered_search = 1` で作り、[`search_layered_bm25`](https://github.com/duckdb/duckdb-fts#layered-bm25-search) でフレーズを検索するときです。次の表は、「本を読んだ」のフレーズ検索で見つかる文書です。

| 助詞・助動詞・句読点 | 彼は本を読んだ。 | 本は読んだ。 | これは本です。読んだ人は多い。 |
| --- | --- | --- | --- |
| 除かない | 見つかる | 見つからない | 見つからない |
| `fts` の `stopwords` で除く | 見つかる | 見つかる | 見つからない |
| 設定ファイルのフィルターで除く | 見つかる | 見つかる | 見つかる |

語順どおりの厳密なフレーズ検索には、何も除かない索引を使います。助詞の違いを無視したいときは、フィルターではなく `stopwords` で除きます。除いた単語の数だけ位置が空くので、離れた単語は一致しません。`stopwords` には、除く単語の表の名前を渡します。表には、検索語に使う助詞も入れます。

`stopwords` は品詞を見ず、表記だけで比べます。助動詞の「ない」を表に入れると、「お金がない」の「ない」も除かれ、「お金がない」の検索で「お金がある」も見つかります。

```sql
CREATE TABLE sentences AS
SELECT id, body, array_to_string([t.surface FOR t IN lindera_tokenize(body)], ' ') AS body_tokens
FROM (VALUES
  (1, '彼は本を読んだ。'),
  (2, '本は読んだ。'),
  (3, 'これは本です。読んだ人は多い。')
) AS v(id, body);

CREATE TABLE particles AS
SELECT unnest(['は', 'が', 'を', 'に', 'へ', 'で', 'と', 'も', 'の', 'だ', 'た', 'です', 'ます', '、', '。']) AS word;

PRAGMA create_fts_index('sentences', 'id', 'body_tokens', stemmer = 'none', stopwords = 'particles', lower = 0, strip_accents = 0, ignore = '[\s[:punct:]]+', layered_search = 1);
```

```sql
SELECT s.id, s.body
FROM fts_main_sentences.search_layered_bm25(array_to_string([t.surface FOR t IN lindera_tokenize('本を読んだ')], ' '), query_mode := 'phrase') AS found
JOIN sentences AS s ON s.id = found.docname
ORDER BY found.rank;
```

```text
┌───────┬──────────────────┐
│  id   │       body       │
│ int32 │     varchar      │
├───────┼──────────────────┤
│     2 │ 本は読んだ。     │
│     1 │ 彼は本を読んだ。 │
└───────┴──────────────────┘
```

## 注意点

- **索引と検索では、同じ設定ファイルを使います。** 分かち書きの結果が索引と違う検索語は、一致しません
- **索引は表の変更に追従しません。** 行を変えたら、トークンの列を更新し、`overwrite = 1` を付けて `create_fts_index` を実行し直します
- **文書は、その文書が持つトークンで見つかります。** 文書 1 のトークンは「関西国際空港」なので、「空港」では見つかりません。複合語の一部や、動詞のどの活用形でも見つかるようにするには、[設定](configuration.md#複合語の分割)を変えます

リポジトリの [`examples/cli`](https://github.com/lindera/lindera-duckdb/tree/main/examples/cli) に、同じような検索の SQL ファイルがあります。[設定](configuration.md#トークンのフィルター)のフィルターを使い、数や英字の入った文書も検索します。
