// Tests of the extension lindera in DuckDB-Wasm, and of this example, in the Chrome that is
// installed. `make test-wasm` builds the extension and downloads the archive of IPADIC, which
// LINDERA_TEST_DICTIONARY names, and the directory of the same dictionary, next to the archive.
import assert from 'node:assert/strict';
import { join, resolve } from 'node:path';
import { after, before, test } from 'node:test';
import puppeteer from 'puppeteer-core';
import { bundle, serve } from '../server.js';

const repository = resolve(import.meta.dirname, '../../..');
const archive = resolve(repository, process.env.LINDERA_TEST_ARCHIVE);
const dictionary = resolve(repository, process.env.LINDERA_TEST_DICTIONARY);

let browser;
let server;
let origin;
let page;
/** The files that a test adds to the server, by path. */
const texts = new Map();

before(async () => {
  // The page of the tests has the functions of database.js only.
  texts.set('/test.html', '<!doctype html><script type="module" src="/test.js"></script>');
  texts.set(
    '/test.js',
    await bundle({
      stdin: {
        contents: "import * as database from './database.js'; window.database = database;",
        resolveDir: join(import.meta.dirname, '../src'),
      },
    }),
  );
  server = await serve({
    route: (path) => {
      if (texts.has(path)) return { text: texts.get(path) };
      if (path === '/dictionaries/ipadic.zip') return { file: archive };
      if (path.startsWith('/ipadic/')) return { file: join(dictionary, path.split('/').pop()) };
      return undefined;
    },
  });
  origin = `http://127.0.0.1:${server.address().port}`;

  browser = await puppeteer.launch({ channel: 'chrome' });
  page = await browser.newPage();
  await page.goto(`${origin}/test.html`);
  await page.waitForFunction(() => window.database);
  await call('open');
  await call('downloadDictionary', 'ipadic', '/dictionaries/ipadic.zip');
});

after(async () => {
  await browser?.close();
  server?.close();
});

/** Calls a function of database.js in the page. */
async function call(name, ...args) {
  return await page.evaluate((name, args) => window.database[name](...args), name, args);
}

/** Uses a configuration file from now on. */
async function configure(path) {
  await call('query', `SET lindera_config_file = '${path}'`);
}

async function tokenize(text) {
  const { rows } = await call('query', `SELECT lindera_tokenize('${text}') AS tokens`);
  return rows[0].tokens;
}

async function surfaces(text) {
  return (await tokenize(text)).map((token) => token.surface);
}

function config(dictionary, { mode = '"normal"', more = '' } = {}) {
  return `segmenter:\n  mode: ${mode}\n  dictionary: "${dictionary}"\n${more}`;
}

test('reads a dictionary from the origin private file system', async () => {
  await call('useDictionary', 'ipadic');
  assert.deepEqual(await tokenize('すもも'), [
    {
      surface: 'すもも',
      byte_start: 0,
      byte_end: 9,
      details: ['名詞', '一般', '*', '*', '*', '*', 'すもも', 'スモモ', 'スモモ'],
      dependency: null,
    },
  ]);
  assert.deepEqual(await surfaces('東京都に住む'), ['東京', '都', 'に', '住む']);
});

test('reads a dictionary over HTTP', async () => {
  await call('release');
  texts.set('/http.yml', config(`${origin}/ipadic`));
  await configure(`${origin}/http.yml`);
  assert.deepEqual(await surfaces('東京都に住む'), ['東京', '都', 'に', '住む']);
});

test('reads a user dictionary', async () => {
  const text = '東京スカイツリーに行く';
  await call('useDictionary', 'ipadic');
  assert.notEqual((await surfaces(text))[0], '東京スカイツリー');

  const more = '  user_dictionary: "opfs://user/words.csv"\n';
  await call('store', 'user/words.csv', '東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n');
  await call('store', 'user/lindera.yml', config('opfs://lindera/ipadic', { more }));
  await call('register', 'user/*');
  await configure('opfs://user/lindera.yml');
  assert.deepEqual(await surfaces(text), ['東京スカイツリー', 'に', '行く']);
});

test('builds the tokenizer again when the configuration file changes', async () => {
  const path = `${origin}/change.yml`;
  texts.set('/change.yml', config(`${origin}/ipadic`));
  await configure(path);
  assert.deepEqual(await surfaces('関西国際空港'), ['関西国際空港']);

  const mode =
    '{decompose: {kanji_penalty_length_threshold: 2, kanji_penalty_length_penalty: 3000, ' +
    'other_penalty_length_threshold: 7, other_penalty_length_penalty: 1700}}';
  texts.set('/change.yml', config(`${origin}/ipadic`, { mode }));
  // DuckDB-Wasm keeps a file of an HTTP server as it was until the file is dropped.
  await call('release');
  assert.deepEqual(await surfaces('関西国際空港'), ['関西', '国際', '空港']);
});

test('names the file that it cannot read', async () => {
  await configure(`${origin}/missing.yml`);
  await assert.rejects(tokenize('東京都'), /the configuration file http\S*\/missing\.yml/);

  texts.set('/broken.yml', config(`${origin}/none`));
  await configure(`${origin}/broken.yml`);
  await assert.rejects(tokenize('東京都'), /broken\.yml: .*the dictionary file http\S*\/none\/metadata\.json/);
});

test('the example downloads a dictionary once, and runs its queries', async () => {
  const context = await browser.createBrowserContext();
  const app = await context.newPage();
  const requests = [];
  app.on('request', (request) => requests.push(new URL(request.url()).pathname));
  const status = (pattern) =>
    app.waitForFunction(
      (source) => {
        const { dataset, textContent } = document.getElementById('status');
        if (dataset.state === 'error') throw new Error(textContent);
        return new RegExp(source).test(textContent);
      },
      {},
      pattern.source,
    );
  const cells = () =>
    app.$$eval('#result tbody tr', (rows) => rows.map((row) => [...row.cells].map((cell) => cell.textContent)));

  await app.goto(origin);
  await status(/is ready/);
  await app.click('#run');
  await status(/rows in/);
  assert.deepEqual((await cells()).map(([surface]) => surface), [
    'すもも', 'も', 'もも', 'も', 'もも', 'の', 'うち',
  ]);

  // The order of the documents is the one that README.md shows for the same query.
  await app.select('#example', 'search');
  await app.click('#run');
  await status(/^3 rows in/);
  assert.deepEqual((await cells()).map(([id]) => id), ['2', '1', '3']);

  await app.reload();
  await status(/is ready/);
  assert.equal(requests.filter((path) => path.startsWith('/dictionaries/')).length, 1);
  await context.close();
});
