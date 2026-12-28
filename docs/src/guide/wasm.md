# DuckDB-Wasm

The extension also runs in a browser, in [DuckDB-Wasm](https://github.com/duckdb/duckdb-wasm). It needs a DuckDB-Wasm of DuckDB v2.0.1, which is `@duckdb/duckdb-wasm@1.33.1-dev136.0` on npm. The version that npm installs by default is of an older DuckDB, and does not load the extension.

## Load the extension

Install the extension from the [DuckDB Community Extensions](https://duckdb.org/community_extensions/):

```js
await db.open({});
const connection = await db.connect();
await connection.query('INSTALL lindera FROM community');
await connection.query('LOAD lindera');
```

Or serve the extension from your own site. The archive `lindera-duckdb-wasm_eh-v7.4.3.zip` of a [release](https://github.com/lindera/lindera-duckdb/releases) has the file, `lindera.duckdb_extension.wasm`. It has no signature, so load it by its URL into a database that accepts unsigned extensions:

```js
await db.open({ allowUnsignedExtensions: true });
const connection = await db.connect();
await connection.query(`LOAD '${location.origin}/lindera.duckdb_extension.wasm'`);
```

## Give it a dictionary

A page has no directories of the computer, so the configuration file and the dictionary come from one of these places:

| Place | `dictionary:` in the configuration file | Before the first query |
| --- | --- | --- |
| The [origin private file system](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system) (OPFS) of the browser | `"opfs://lindera/ipadic"` | Write the files into the directory `duckdb/fs/lindera/ipadic` of OPFS, and register them |
| A web server | `"https://example.com/lindera-ipadic"` | Nothing |

With OPFS, the dictionary is downloaded once, and stays in the browser. Register the files with DuckDB-Wasm each time the page opens the database, then name the configuration file:

```js
await db.registerOPFSFileName('opfs://lindera/ipadic/*', 'read');
await connection.query("SET lindera_config_file = 'opfs://lindera/ipadic/lindera.yml'");
```

[`examples/wasm/src/database.js`](https://github.com/lindera/lindera-duckdb/blob/main/examples/wasm/src/database.js) has the whole of it: downloading and unpacking a dictionary, and writing, registering, and removing its files.

A web server of another origin has to allow the page to read its files (CORS). The releases on GitHub do not, so host the dictionary yourself.

## Run the example

[`examples/wasm`](https://github.com/lindera/lindera-duckdb/tree/main/examples/wasm) in the repository is a page that tokenizes text and searches it with `fts`, in the browser alone. It needs Node.js 22.12 or later. To run it with the extension of a release, unpack the archive in the root of the repository, and name the file in `LINDERA_EXTENSION`:

```sh
curl -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.4.3/lindera-duckdb-wasm_eh-v7.4.3.zip
unzip lindera-duckdb-wasm_eh-v7.4.3.zip
npm ci --prefix examples/wasm
LINDERA_EXTENSION=lindera.duckdb_extension.wasm npm start --prefix examples/wasm
```

Open <http://localhost:8080>. The page downloads IPADIC from the release of Lindera once, and keeps it in the browser.

[Build](../development/build.md#build-for-duckdb-wasm) has the build of the extension for DuckDB-Wasm.

## Keep in mind

- The user dictionary of a configuration file is read from the same places
- DuckDB-Wasm keeps a file of a web server as it was when it was first read. Call `db.dropFiles()` to have the next query read a changed configuration file. It lets go of the registered files too, and logs a harmless `NoModificationAllowedError` for each of those of OPFS
- The model of `japanese_dependency` cannot be read from a file. [Build the extension with a feature that embeds it](embedded_dictionaries.md#embed-a-model), such as `embed-dependency-ipadic`
- The extension is built for the platform `wasm_eh`, and tested in Chrome only
