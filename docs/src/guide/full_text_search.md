# Full-Text Search

DuckDB's [`fts` extension](https://duckdb.org/docs/stable/core_extensions/full_text_search) splits text on whitespace and punctuation, and takes no other tokenizer. So the text is tokenized before `fts` sees it:

1. Make a column of the tokens of each text, joined by spaces
2. Build an FTS index on that column
3. Tokenize the query the same way before passing it to `match_bm25`

The examples use IPADIC, [without filters](configuration.md#write-the-configuration-file).

## Make the column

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

## Build the index

Turn off the stemming, the English stopwords, the conversion to lowercase, and the removal of accents, which are not for the words that Lindera finds. The removal of accents takes the voicing marks of kana away too: with it, a search for バス also finds ハス and パス.

`ignore` is the pattern of the characters that `fts` drops, and that separate its words. Its default drops ASCII digits along with ASCII punctuation: a token 35 is not indexed, and a search for 35 finds nothing. `'[\s[:punct:]]+'` drops whitespace and ASCII punctuation only, so that the digits stay. A token of punctuation, such as the `,` of 1,200, is then not a word either, and does not match a query that has it.

```sql
PRAGMA create_fts_index('docs', 'id', 'body_tokens', stemmer = 'none', stopwords = 'none', lower = 0, strip_accents = 0, ignore = '[\s[:punct:]]+');
```

## Search for any of the words

The documents that contain any word of the query, the best match first:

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

## Search for all of the words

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

## Keep in mind

- **Index and search with the same configuration file.** A query that is tokenized differently from the index does not match
- **The index does not follow the table.** After changing the rows, update the column of the tokens, and run `create_fts_index` again with `overwrite = 1`
- **A document is found by the tokens it has.** 空港 does not find the document 1, whose token is 関西国際空港. To find the parts of compound words, or a verb in any of its forms, change the [configuration](configuration.md#split-compound-words)

[`examples/cli`](https://github.com/lindera/lindera-duckdb/tree/main/examples/cli) in the repository has such a search as a SQL file, with the filters of [Configuration](configuration.md#filter-the-tokens), and with numbers and letters in the documents.
