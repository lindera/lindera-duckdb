// DuckDB-Wasm with the extension lindera, and dictionaries in the origin private file system
// (OPFS) of the browser. This file is what an application of your own needs.
import * as duckdb from '@duckdb/duckdb-wasm';
import { unzipSync } from 'fflate';

let db;
let connection;

/**
 * Opens a database in a worker, and loads the extension into it.
 *
 * The extension is not signed, which DuckDB has to be told to accept.
 */
export async function open() {
  const worker = new Worker('/duckdb/duckdb-browser-base.worker.js');
  db = new duckdb.AsyncDuckDB(new duckdb.VoidLogger(), worker);
  await db.instantiate(`${location.origin}/duckdb/duckdb-base.wasm`);
  await db.open({ allowUnsignedExtensions: true });
  connection = await db.connect();
  await query(`LOAD '${location.origin}/lindera.duckdb_extension.wasm'`);
}

/** Runs SQL, and returns the names of the columns and the rows of the result. */
export async function query(sql) {
  const table = await connection.query(sql);
  const columns = table.schema.fields.map((field) => field.name);
  // Arrow has rows, lists and big integers of its own: JSON makes plain values of them.
  const plain = (_, value) => (typeof value === 'bigint' ? Number(value) : value);
  return { columns, rows: JSON.parse(JSON.stringify(table.toArray(), plain)) };
}

/**
 * Opens the directory of OPFS that DuckDB-Wasm calls `opfs://<path>`, which is
 * `/duckdb/fs/<path>`.
 */
async function directory(path, options) {
  let handle = await navigator.storage.getDirectory();
  for (const name of ['duckdb', 'fs', ...path.split('/').filter(Boolean)]) {
    handle = await handle.getDirectoryHandle(name, options);
  }
  return handle;
}

/** Writes the file `opfs://<path>`. DuckDB must not have it registered. */
export async function store(path, content) {
  const slash = path.lastIndexOf('/');
  const parent = await directory(path.slice(0, Math.max(slash, 0)), { create: true });
  const file = await parent.getFileHandle(path.slice(slash + 1), { create: true });
  const writable = await file.createWritable();
  await writable.write(content);
  await writable.close();
}

/**
 * Lets DuckDB read the files `opfs://<pattern>`.
 *
 * DuckDB-Wasm cannot open a file of OPFS in the middle of a query, so the configuration file and
 * the files of the dictionary have to be registered before the first query that needs them.
 */
export async function register(pattern) {
  return await db.registerOPFSFileName(`opfs://${pattern}`, 'read');
}

/**
 * Lets go of all registered files, which can be written and removed then.
 *
 * DuckDB-Wasm 1.33.1-dev136.0 logs a NoModificationAllowedError to the console for each file that was
 * registered for reading, as it flushes them. The files are let go all the same.
 */
export async function release() {
  await db.dropFiles();
}

/** Tells whether OPFS has the dictionary `name`. */
export async function hasDictionary(name) {
  try {
    await (await directory(`lindera/${name}`)).getFileHandle('lindera.yml');
    return true;
  } catch (error) {
    if (error.name === 'NotFoundError') return false;
    throw error;
  }
}

/** Downloads the archive of a dictionary, and unpacks it into `opfs://lindera/<name>`. */
export async function downloadDictionary(name, url, onProgress = () => {}) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot download ${url}: ${response.status}`);
  const total = Number(response.headers.get('Content-Length'));
  const chunks = [];
  let loaded = 0;
  for await (const chunk of chunksOf(response.body)) {
    chunks.push(chunk);
    loaded += chunk.length;
    onProgress(loaded, total);
  }
  const archive = new Uint8Array(await new Blob(chunks).arrayBuffer());

  await release();
  for (const [path, content] of Object.entries(unzipSync(archive))) {
    if (!path.endsWith('/')) await store(`lindera/${name}/${path.split('/').pop()}`, content);
  }
  // The configuration file comes last: hasDictionary takes it for the sign of a whole dictionary.
  await store(
    `lindera/${name}/lindera.yml`,
    `segmenter:\n  mode: "normal"\n  dictionary: "opfs://lindera/${name}"\n`,
  );
}

/** Makes `lindera_tokenize` use the dictionary `name` of OPFS. */
export async function useDictionary(name) {
  await release();
  await register(`lindera/${name}/*`);
  await query(`SET lindera_config_file = 'opfs://lindera/${name}/lindera.yml'`);
}

/** Removes the dictionary `name` from OPFS, which fails while another tab uses it. */
export async function removeDictionary(name) {
  await release();
  await (await directory('lindera')).removeEntry(name, { recursive: true });
}

/** The chunks of a stream. Not every browser can iterate over a stream itself. */
async function* chunksOf(stream) {
  const reader = stream.getReader();
  for (;;) {
    const { done, value } = await reader.read();
    if (done) return;
    yield value;
  }
}
