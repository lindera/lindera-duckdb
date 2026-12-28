// The page of the example: it wires the form to database.js.
import * as database from './database.js';

/** The dictionaries of the Lindera release, with a text to try each of them. */
const DICTIONARIES = {
  ipadic: { label: 'Japanese (IPADIC)', text: 'すもももももももものうち' },
  unidic: { label: 'Japanese (UniDic)', text: 'すもももももももものうち' },
  'ko-dic': { label: 'Korean (ko-dic)', text: '한국어의형태소분석을실시할수있습니다' },
  'cc-cedict': { label: 'Chinese (CC-CEDICT)', text: '可以进行中文形态学分析' },
  jieba: { label: 'Chinese (Jieba)', text: '可以进行中文形态学分析' },
};

const EXAMPLES = {
  tokens: (text) => `SELECT t.surface, t.byte_start, t.byte_end, t.details
FROM (SELECT unnest(lindera_tokenize('${text}')) AS t);`,

  search: () => `INSTALL fts;
LOAD fts;

CREATE OR REPLACE TABLE docs AS
SELECT id, body, array_to_string([t.surface FOR t IN lindera_tokenize(body)], ' ') AS body_tokens
FROM (VALUES
  (1, '関西国際空港限定トートバッグを買った。'),
  (2, '東京国際空港で限定のお土産を買った。'),
  (3, '関西の空港から東京へ飛んだ。'),
  (4, '大阪で全文検索の実験をした。')
) AS v(id, body);

PRAGMA create_fts_index('docs', 'id', 'body_tokens', stemmer = 'none', stopwords = 'none', lower = 0, strip_accents = 0, ignore = '[\\s[:punct:]]+', overwrite = 1);

SELECT id, body, score
FROM (
  SELECT id, body, fts_main_docs.match_bm25(id, array_to_string([t.surface FOR t IN lindera_tokenize('東京 限定')], ' ')) AS score
  FROM docs
)
WHERE score IS NOT NULL
ORDER BY score DESC;`,
};

const element = (id) => document.getElementById(id);
const megabytes = (bytes) => (bytes / 1e6).toFixed(1);

function status(text, state = 'ready') {
  element('status').textContent = text;
  element('status').dataset.state = state;
}

/** Runs a task with the form disabled, and shows its error. */
async function busy(task) {
  element('form').disabled = true;
  try {
    await task();
  } catch (error) {
    console.error(error);
    status(error.message, 'error');
  } finally {
    element('form').disabled = false;
  }
}

/** Uses the selected dictionary, which is downloaded on the first use. */
async function selectDictionary() {
  const name = element('dictionary').value;
  if (!(await database.hasDictionary(name))) {
    status('Downloading the dictionary…', 'busy');
    await database.downloadDictionary(name, `/dictionaries/${name}.zip`, (loaded, total) => {
      const of = total ? ` of ${megabytes(total)}` : '';
      status(`Downloading the dictionary: ${megabytes(loaded)}${of} MB`, 'busy');
    });
  }
  await database.useDictionary(name);
  status(`${DICTIONARIES[name].label} is ready`);
}

function showExample() {
  const { text } = DICTIONARIES[element('dictionary').value];
  element('sql').value = EXAMPLES[element('example').value](text);
}

async function run() {
  status('Running…', 'busy');
  const start = performance.now();
  const { columns, rows } = await database.query(element('sql').value);
  const time = Math.round(performance.now() - start);

  const table = document.createElement('table');
  const header = table.createTHead().insertRow();
  for (const column of columns) {
    const cell = document.createElement('th');
    cell.textContent = column;
    header.append(cell);
  }
  const body = table.createTBody();
  for (const row of rows) {
    const line = body.insertRow();
    for (const column of columns) {
      const value = row[column];
      line.insertCell().textContent =
        value !== null && typeof value === 'object' ? JSON.stringify(value) : String(value);
    }
  }
  element('result').replaceChildren(table);
  status(`${rows.length} rows in ${time} ms`);
}

for (const [name, { label }] of Object.entries(DICTIONARIES)) {
  element('dictionary').append(new Option(label, name));
}
element('dictionary').addEventListener('change', () => {
  showExample();
  busy(selectDictionary);
});
element('example').addEventListener('change', showExample);
element('run').addEventListener('click', () => busy(run));
element('remove').addEventListener('click', () =>
  busy(async () => {
    await database.removeDictionary(element('dictionary').value);
    status('Removed the dictionary. Select one to download it again');
    element('dictionary').selectedIndex = -1;
  }),
);

showExample();
await busy(async () => {
  status('Loading DuckDB and the extension…', 'busy');
  await database.open();
  await selectDictionary();
});
