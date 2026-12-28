-- Tokenizes text and searches it with fts, with a dictionary that is downloaded. Run it in this
-- directory, as README.md says: the paths below and the one in lindera.yml are relative to the
-- working directory.

LOAD '../../build/release/lindera.duckdb_extension';
SET lindera_config_file = 'lindera.yml';

-- The tokens of a text, with their parts of speech
SELECT t.surface, t.details[1] AS pos
FROM (SELECT unnest(lindera_tokenize('東京に行く')) AS t);

INSTALL fts;
LOAD fts;

-- The surfaces of the tokens joined by spaces, next to the text
CREATE TABLE docs AS
SELECT id, body, array_to_string([t.surface FOR t IN lindera_tokenize(body)], ' ') AS body_tokens
FROM (VALUES
  (1, '関西国際空港限定トートバッグを買った。'),
  (2, '東京国際空港で限定のお土産を買った。'),
  (3, '関西の空港から東京へ飛んだ。'),
  (4, '大阪で全文検索の実験をした。')
) AS v(id, body);

-- Without strip_accents = 0, fts takes the voicing marks of kana away, and a search for バス finds ハス.
-- The default of ignore drops ASCII digits along with the punctuation, and a search for 35 finds nothing
PRAGMA create_fts_index('docs', 'id', 'body_tokens', stemmer = 'none', stopwords = 'none', lower = 0, strip_accents = 0, ignore = '[\s[:punct:]]+');

-- The documents that have any of the words of the query, which is tokenized the same way
SELECT id, body, score
FROM (
  SELECT id, body, fts_main_docs.match_bm25(id, array_to_string([t.surface FOR t IN lindera_tokenize('東京 限定')], ' ')) AS score
  FROM docs
)
WHERE score IS NOT NULL
ORDER BY score DESC;
