-- Tokenizes text and searches it with fts, with a dictionary that is downloaded. Run it in this
-- directory, as README.md says: the paths below and the one in lindera.yml are relative to the
-- working directory.

LOAD '../../build/release/lindera.duckdb_extension';
SET lindera_config_file = 'lindera.yml';

-- The tokens of a text, with their parts of speech. The filters of lindera.yml drop the particle
-- を, the auxiliary verb た and the 。, and make 35 of 三十五
SELECT t.surface, t.details[1] AS pos
FROM (SELECT unnest(lindera_tokenize('鉛筆を三十五本買った。')) AS t);

INSTALL fts;
LOAD fts;

-- The surfaces of the tokens joined by spaces, next to the text. quote = '' reads a quotation mark
-- in a text as it is
CREATE TABLE docs AS
SELECT id, text, array_to_string([t.surface FOR t IN lindera_tokenize(text)], ' ') AS tokens
FROM read_csv('../../resources/shared/documents.tsv', delim = '\t', quote = '', escape = '', header = true, columns = {'id': 'INTEGER', 'text': 'VARCHAR'});

-- Without strip_accents = 0, fts takes the voicing marks of kana away, and a search for バス finds ハス.
-- The default of ignore drops ASCII digits along with the punctuation, and a search for 35 finds nothing
PRAGMA create_fts_index('docs', 'id', 'tokens', stemmer = 'none', stopwords = 'none', lower = 0, strip_accents = 0, ignore = '[\s[:punct:]]+');

-- The documents that have any of the words of each query, which is tokenized the same way
SELECT query, id, text, score
FROM (
  SELECT n, query, id, text, fts_main_docs.match_bm25(id, array_to_string([t.surface FOR t IN lindera_tokenize(query)], ' ')) AS score
  FROM docs, (VALUES (1, '東京 限定'), (2, '35本'), (3, 'lindera')) AS queries(n, query)
)
WHERE score IS NOT NULL
ORDER BY n, score DESC, id;
