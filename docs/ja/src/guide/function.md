# 関数 lindera_tokenize

```sql
lindera_tokenize(text)
```

`VARCHAR` を受け取り、トークンごとに 1 つの構造体を並べたリストを返します。

```sql
STRUCT(
  surface VARCHAR,
  byte_start UBIGINT,
  byte_end UBIGINT,
  details VARCHAR[],
  dependency STRUCT(
    sentence UINTEGER,
    bunsetsu UINTEGER,
    head UINTEGER,
    "role" VARCHAR,
    score DOUBLE
  )
)[]
```

| フィールド | 意味 |
| --- | --- |
| `surface` | トークンの文字列。設定のフィルターを通した後のもの |
| `byte_start` | `text` の中でのトークンの開始位置。0 から数えたバイト数 |
| `byte_end` | `text` の中でのトークンの終了位置。バイト数 |
| `details` | 品詞など、辞書の見出し語の項目 |
| `dependency` | トークンの係り受け。トークンフィルター `japanese_dependency` がなければ NULL。[係り受け解析](dependency.md)を参照 |

NULL を渡すと NULL を、空文字列を渡すと空のリストを返します。この関数には[設定ファイル](configuration.md)が必要です。以下の例では、フィルターなしの IPADIC を使います。

拡張が追加する関数はこれだけです。Lindera にない機能は、以下のように、結果から SQL で組み立てます。

## トークンごとに 1 行にする

`unnest` でリストを行に展開します。

```sql
SELECT t.surface, t.byte_start, t.byte_end, t.details[1] AS pos
FROM (SELECT unnest(lindera_tokenize('東京に行く')) AS t);
```

```text
┌─────────┬────────────┬──────────┬─────────┐
│ surface │ byte_start │ byte_end │   pos   │
│ varchar │   uint64   │  uint64  │ varchar │
├─────────┼────────────┼──────────┼─────────┤
│ 東京    │          0 │        6 │ 名詞    │
│ に      │          6 │        9 │ 助詞    │
│ 行く    │          9 │       15 │ 動詞    │
└─────────┴────────────┴──────────┴─────────┘
```

位置は文字数ではなく UTF-8 のバイト数です。漢字と仮名は 1 文字が 3 バイトになります。トークンフィルターがトークンを除いたりまとめたりしても、位置は `text` の中の元の場所を指します。

文字フィルターが 1 文字を複数の文字に変えると、位置が文字の途中になることがあります。`unicode_normalize` は「㈱」を「(株)」に変えるので、トークン「株」の位置は「㈱」の 3 バイトの途中です。

## トークンを空白でつなぐ

[全文検索](full_text_search.md)では、この形を使います。

```sql
SELECT array_to_string([t.surface FOR t IN lindera_tokenize('関西国際空港限定トートバッグ')], ' ') AS tokens;
```

```text
┌────────────────────────────────┐
│             tokens             │
│            varchar             │
├────────────────────────────────┤
│ 関西国際空港 限定 トートバッグ │
└────────────────────────────────┘
```

## 詳細

`details` の内容は辞書によって違います。IPADIC では、最初の 4 つが品詞とその細分類で、活用型、活用形、基本形、読み、発音が続きます。

```sql
SELECT t.surface, t.details
FROM (SELECT unnest(lindera_tokenize('東京に行く')) AS t);
```

```text
┌─────────┬──────────────────────────────────────────────────────────────────┐
│ surface │                             details                              │
│ varchar │                            varchar[]                             │
├─────────┼──────────────────────────────────────────────────────────────────┤
│ 東京    │ [名詞, 固有名詞, 地域, 一般, *, *, 東京, トウキョウ, トーキョー] │
│ に      │ [助詞, 格助詞, 一般, *, *, *, に, ニ, ニ]                        │
│ 行く    │ [動詞, 自立, *, *, 五段・カ行促音便, 基本形, 行く, イク, イク]   │
└─────────┴──────────────────────────────────────────────────────────────────┘
```

DuckDB のリストは 1 から数えます。`details[1]` が品詞、`details[7]` が基本形です。

ほかの辞書では項目が違います。UniDic、JUMAN、ko-dic、Jieba でも `details[1]` は品詞ですが、品詞の体系は辞書ごとに異なります。SudachiDict の `details[1]` は見出し表記で、品詞は `details[2]` から始まります。CC-CEDICT には品詞がありません。項目の説明は [Lindera のドキュメント](https://lindera.github.io/lindera/ja/concepts/dictionaries.html)にあります。

## 単語を数える

表の中の名詞と動詞を数えます。

```sql
SELECT t.surface AS word, count(*) AS n
FROM (
  SELECT unnest(lindera_tokenize(body)) AS t
  FROM (VALUES ('東京に行く'), ('東京で買う'), ('大阪に行く')) AS v(body)
)
WHERE t.details[1] IN ('名詞', '動詞')
GROUP BY word
ORDER BY n DESC, word;
```

```text
┌─────────┬───────┐
│  word   │   n   │
│ varchar │ int64 │
├─────────┼───────┤
│ 東京    │     2 │
│ 行く    │     2 │
│ 大阪    │     1 │
│ 買う    │     1 │
└─────────┴───────┘
```
