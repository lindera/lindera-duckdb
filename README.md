# lindera-duckdb

A DuckDB extension that tokenizes text with [Lindera](https://github.com/lindera/lindera), a morphological analyzer for Japanese, Korean, and Chinese.

DuckDB's [`fts` extension](https://duckdb.org/docs/stable/core_extensions/full_text_search) ranks documents with BM25, but it accepts only its built-in tokenizers, which split text on whitespace and punctuation. Japanese, Korean, and Chinese text has no spaces between words, so the words that `lindera_tokenize` finds are joined by spaces before `fts` sees them:

1. Make a column of the surfaces of the tokens joined by spaces
2. Build an FTS index on that column
3. Tokenize the query the same way before passing it to `match_bm25()`

The extension embeds no dictionary. Download a dictionary from the [Lindera releases](https://github.com/lindera/lindera/releases) and point a Lindera configuration file (`lindera.yml`) at it.

## Build

The extension is built with the tooling of [extension-template-rs](https://github.com/duckdb/extension-template-rs), which needs Rust, Python 3 with `venv`, Make, and Git.

```sh
git clone --recurse-submodules https://github.com/lindera/lindera-duckdb.git
cd lindera-duckdb
make build
```

The Makefiles of the build are in the submodule `extension-ci-tools`. In a clone without `--recurse-submodules`, `make` checks out the submodule before it runs the target. `make` with no target lists the targets, all of which [lindera-sqlite](https://github.com/lindera/lindera-sqlite) has too, with the same names and descriptions.

The extension is written to `build/release/lindera.duckdb_extension`. It loads only into DuckDB v2.0.1, the version it is built for (`TARGET_DUCKDB_VERSION` in the `Makefile`). DuckDB loads a locally built extension only with unsigned extensions allowed:

```sh
duckdb -unsigned
```

```sql
LOAD 'build/release/lindera.duckdb_extension';
```

## Get a dictionary

Download a dictionary of the Lindera release whose version matches the extension, and unpack it. For IPADIC:

```sh
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.2/lindera-ipadic-7.4.2.zip
unzip lindera-ipadic-7.4.2.zip
```

The archive unpacks into the directory `lindera-ipadic`. The release also has `lindera-unidic`, `lindera-jumandic`, and `lindera-ipadic-neologd` for Japanese, `lindera-ko-dic` for Korean, and `lindera-cc-cedict` and `lindera-jieba` for Chinese.

## Configure

Write a Lindera configuration file that names the dictionary directory, for example `lindera.yml`:

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"
```

A relative path in the file is resolved against the working directory of the DuckDB process. The file can also hold character filters and token filters, for example to drop particles and symbols with `japanese_stop_tags`. See the [Lindera documentation](https://github.com/lindera/lindera) for its format.

Tell the extension where the file is with the setting `lindera_config_file`:

```sql
SET lindera_config_file = '/path/to/lindera.yml';
```

When the setting is empty, the extension reads the file that the environment variable `LINDERA_CONFIG_FILE` names, as [lindera-sqlite](https://github.com/lindera/lindera-sqlite) does. A query fails when neither names a file.

The extension builds a tokenizer from a configuration file once and shares it across queries. Editing the configuration file makes the next query build a new tokenizer. Changes to the dictionary files themselves are not detected: restart DuckDB after replacing a dictionary.

## Function

| Function | Result |
| --- | --- |
| `lindera_tokenize(text)` | `STRUCT(surface VARCHAR, byte_start UBIGINT, byte_end UBIGINT, details VARCHAR[])[]`: the surface, the byte offsets in `text`, and the details of each token |

It returns NULL for NULL. The extension adds no function that Lindera does not have; build anything else from the result in SQL. The examples below use the IPADIC dictionary with the configuration file above.

The surfaces joined by spaces, which the full-text search below indexes:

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

`details` holds the fields of the dictionary entry, such as the part of speech; their meaning depends on the dictionary.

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

## Full-text search

Store the surfaces of the tokens, joined by spaces, next to the original text:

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

Build the FTS index on that column. Turn off stemming and the English stopwords, which do not apply to the words Lindera makes:

```sql
PRAGMA create_fts_index('docs', 'id', 'body_tokens', stemmer = 'none', stopwords = 'none', lower = 0);
```

Tokenize the query the same way and rank the documents that contain any of its words:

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

With `conjunctive := 1`, only the documents that contain every word:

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

Keep in mind:

- Index and search with the same configuration file; a query tokenized differently from the index does not match
- The FTS index is not updated when the table changes; build it again after changing the indexed rows
- The default `ignore` pattern of `create_fts_index` removes ASCII digits and punctuation from the indexed words; pass `ignore` to keep them

## Test

Run the tests of the crate, and load the built extension into DuckDB to run the SQL tests in `test/sql`:

```sh
make test
make e2e
```

`make e2e` builds the extension in `build/debug`, downloads the IPADIC dictionary of the Lindera release into `.tmp`, writes a configuration file for it, and runs every SQL test. `make e2e-release` does the same with the release build in `build/release`, as the CI does. `make test_release` runs the SQL tests on the release build without the dictionary: the tests that tokenize text are skipped unless `LINDERA_TEST_CONFIG_FILE` names a configuration file.

## Lint

Format the code, then check the format, run clippy on all targets, and check the documentation of the public and the private items with rustdoc, the last two with warnings as errors, as the CI does:

```sh
make format
make check-format
make lint
make check-docs
```

## Benchmark

Compare the function that `lindera_tokenize` calls for each row with the tokenizer of Lindera alone, on 60 KB of Japanese text:

```sh
make bench
```

The difference is the cost of reading the details of the tokens and copying the tokens for DuckDB. The benchmark embeds IPADIC, so it needs no dictionary; the extension embeds none.

## License

MIT
