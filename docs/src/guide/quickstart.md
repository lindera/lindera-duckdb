# Quick Start

This page goes from an empty directory to a full-text search of Japanese text, in the DuckDB CLI v2.0.1. The commands are for Linux on x86_64. For another platform, take its archive from the table in [Installation](installation.md#download-the-extension).

## 1. Download the extension and a dictionary

```sh
curl -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.4.3/lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip
unzip lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-ipadic-7.4.3.zip
unzip lindera-ipadic-7.4.3.zip
```

The directory now has the extension, `lindera.duckdb_extension`, and the dictionary, `lindera-ipadic`.

## 2. Write a configuration file

Write a file `lindera.yml` that names the directory of the dictionary:

```yaml
segmenter:
  mode: "normal"
  dictionary: "lindera-ipadic"
```

## 3. Tokenize a text

Start DuckDB in the same directory, with unsigned extensions allowed:

```sh
duckdb -unsigned
```

Load the extension, and point it at the configuration file:

```sql
LOAD './lindera.duckdb_extension';
SET lindera_config_file = 'lindera.yml';
```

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

## 4. Search

Make a table with the tokens of each text, joined by spaces, and index them with `fts`:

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

Tokenize the query the same way:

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

## Next

- [Configuration](configuration.md): other dictionaries, and filters that drop particles or normalize text
- [Full-Text Search](full_text_search.md): what each step does, and what to keep in mind
- [`examples/cli`](https://github.com/lindera/lindera-duckdb/tree/main/examples/cli) in the repository: such a search as a file to run, with an extension that you build, and with filters that convert numbers and ignore the case
