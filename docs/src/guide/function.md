# The Function lindera_tokenize

```sql
lindera_tokenize(text)
```

It takes a `VARCHAR`, and returns a list with one struct for each token:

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

| Field | Meaning |
| --- | --- |
| `surface` | The text of the token, after the filters of the configuration |
| `byte_start` | The offset in bytes of the start of the token in `text`, from 0 |
| `byte_end` | The offset in bytes of the end of the token in `text` |
| `details` | The fields of the entry of the dictionary, such as the part of speech |
| `dependency` | The dependency of the token, or NULL without the token filter `japanese_dependency`. See [Dependency Analysis](dependency.md) |

It returns NULL for NULL, and an empty list for an empty string. The function needs a [configuration file](configuration.md); the examples below use IPADIC, without filters.

The extension adds no other function: what Lindera does not have is built from the result in SQL, as below.

## One row for each token

`unnest` makes rows from the list:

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

The offsets count bytes of UTF-8, in which a kanji or a kana takes three, and not characters. They point to the original place in `text`, even when token filters drop or merge tokens.

When a character filter turns one character into several, an offset can be inside a character: `unicode_normalize` turns ㈱ into (株), and the offsets of the token 株 are inside the three bytes of ㈱.

## The tokens joined by spaces

This is the form that a [full-text search](full_text_search.md) needs:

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

## The details

What `details` holds depends on the dictionary. In IPADIC, the first four are the part of speech and its subcategories, then come the type and the form of the conjugation, the base form, the reading, and the pronunciation:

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

A list in DuckDB counts from 1: `details[1]` is the part of speech, and `details[7]` the base form.

Other dictionaries have other fields. In UniDic, JUMAN, ko-dic, and Jieba, `details[1]` is the part of speech too, with the tags of each dictionary. In SudachiDict, it is the headword, and the part of speech starts at `details[2]`. CC-CEDICT has no part of speech. The [documentation of Lindera](https://lindera.github.io/lindera/concepts/dictionaries.html) describes the fields.

## Count words

Count the nouns and the verbs of a table:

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
