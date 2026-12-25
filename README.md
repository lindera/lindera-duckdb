# lindera-duckdb

A DuckDB extension that tokenizes text with [Lindera](https://github.com/lindera/lindera), a morphological analyzer for Japanese, Korean, and Chinese.

DuckDB's [`fts` extension](https://duckdb.org/docs/stable/core_extensions/full_text_search) ranks documents with BM25, but it accepts only its built-in tokenizers, which split text on whitespace and punctuation. Japanese, Korean, and Chinese text has no spaces between words, so the words that `lindera_tokenize` finds are joined by spaces before `fts` sees them:

1. Make a column of the surfaces of the tokens joined by spaces
2. Build an FTS index on that column
3. Tokenize the query the same way before passing it to `match_bm25()`

The extension embeds no dictionary. Download a dictionary from the [Lindera releases](https://github.com/lindera/lindera/releases) and point a Lindera configuration file (`lindera.yml`) at it, as [`examples/cli`](examples/cli) does, or [build an extension that embeds one](#embed-a-dictionary). An application in Rust can also [link it into its own binary](#link-into-a-rust-application), with DuckDB and a dictionary.

## Build

The extension is built with the tooling of [extension-template-rs](https://github.com/duckdb/extension-template-rs), which needs Rust, Python 3 with `venv`, Make, and Git.

```sh
git clone --recurse-submodules https://github.com/lindera/lindera-duckdb.git
cd lindera-duckdb
make build
```

The Makefiles of the build are in the submodule `extension-ci-tools`. In a clone without `--recurse-submodules`, `make` checks out the submodule before it runs the target. `make` with no target lists the targets. [lindera-sqlite](https://github.com/lindera/lindera-sqlite) has all of them too, with the same names and descriptions.

On Windows, run `make` in Git Bash, the shell of Git for Windows: the recipes run in its `sh`, with its commands such as `awk`. Git Bash has no `make` of its own: install GNU Make apart, for example with `winget install ezwinports.make`. The Makefiles run Python as `python3`, and on Windows, `python3` and `python` can be aliases that open the Microsoft Store in place of Python. Name in `PYTHON_BIN` a command that runs your Python, one whose `--version` prints a version of Python, as the CI does. For the Python of `uv python install 3.12`:

```sh
python3.12 --version
export PYTHON_BIN=python3.12
make build
```

The extension is written to `build/release/lindera.duckdb_extension`. It loads only into DuckDB v2.0.1, the version it is built for (`TARGET_DUCKDB_VERSION` in the `Makefile`). DuckDB loads a locally built extension only with unsigned extensions allowed:

```sh
duckdb -unsigned
```

```sql
LOAD 'build/release/lindera.duckdb_extension';
```

### Embed a dictionary

`FEATURES` builds the extension with dictionaries inside, which need no download:

```sh
make build FEATURES=embed-ipadic
```

| Feature | Embedded dictionaries | Configuration |
| --- | --- | --- |
| `embed-ipadic` | Japanese (IPADIC) | `resources/lindera.yml` |
| `embed-ipadic-neologd` | Japanese (IPADIC NEologd) | None in `resources/` |
| `embed-unidic` | Japanese (UniDic) | `resources/lindera-unidic.yml` |
| `embed-jumandic` | Japanese (JUMAN) | `resources/lindera-jumandic.yml` |
| `embed-ko-dic` | Korean (ko-dic) | `resources/lindera-ko-dic.yml` |
| `embed-cc-cedict` | Chinese (CC-CEDICT) | `resources/lindera-cc-cedict.yml` |
| `embed-jieba` | Chinese (Jieba) | `resources/lindera-jieba.yml` |
| `embed-cjk` | Japanese (IPADIC) + Korean (ko-dic) + Chinese (Jieba) | `resources/lindera.yml` for IPADIC |

A configuration file names an embedded dictionary with `embedded://`, such as `dictionary: "embedded://ipadic"`, in place of its directory. An extension without the feature fails to load such a file. `make debug` and `make release` take `FEATURES` too, and commas separate several features.

## Get a dictionary

Download a dictionary of the Lindera release whose version matches the extension, and unpack it. For IPADIC:

```sh
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-ipadic-7.4.3.zip
unzip lindera-ipadic-7.4.3.zip
```

In PowerShell on Windows, call `curl.exe`, as `curl` is another command in Windows PowerShell, and unpack the archive with `tar`, as Windows has no `unzip`:

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-ipadic-7.4.3.zip
tar -xf lindera-ipadic-7.4.3.zip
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

[`resources/`](resources) has a configuration file with such filters for each dictionary. They name the embedded dictionaries: with a downloaded one, change the line `dictionary:` to its directory.

Tell the extension where the file is with the setting `lindera_config_file`:

```sql
SET lindera_config_file = '/path/to/lindera.yml';
```

When the setting is empty, the extension reads the file that the environment variable `LINDERA_CONFIG_FILE` names, as [lindera-sqlite](https://github.com/lindera/lindera-sqlite) does. A query fails when neither names a file.

The extension builds a tokenizer from a configuration file once and shares it across queries. Editing the configuration file makes the next query build a new tokenizer. Changes to the dictionary files themselves are not detected: restart DuckDB after replacing a dictionary.

## Function

| Function | Result |
| --- | --- |
| `lindera_tokenize(text)` | `STRUCT(surface VARCHAR, byte_start UBIGINT, byte_end UBIGINT, details VARCHAR[], dependency STRUCT(sentence UINTEGER, bunsetsu UINTEGER, head UINTEGER, role VARCHAR, score DOUBLE))[]`: the surface, the byte offsets in `text`, the details, and the dependency of each token |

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

`dependency` is NULL unless the configuration has the token filter `japanese_dependency`, which groups the tokens of a sentence into bunsetsu and finds the bunsetsu each of them depends on. The filter reads a model, which is made for one dictionary. For IPADIC:

```sh
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-dependency-ipadic-7.4.3.zip
unzip lindera-dependency-ipadic-7.4.3.zip
```

In PowerShell on Windows:

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-dependency-ipadic-7.4.3.zip
tar -xf lindera-dependency-ipadic-7.4.3.zip
```

The filter has to come first among the token filters of the configuration file:

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"
token_filters:
  - kind: "japanese_dependency"
    args:
      model: "/path/to/lindera-dependency-ipadic/dependency.model"
```

```sql
SELECT t.surface, t.dependency.bunsetsu, t.dependency.head, t.dependency.role
FROM (SELECT unnest(lindera_tokenize('彼は赤い花を見た。')) AS t);
```

```text
┌─────────┬──────────┬────────┬───────────────┐
│ surface │ bunsetsu │  head  │     role      │
│ varchar │  uint32  │ uint32 │    varchar    │
├─────────┼──────────┼────────┼───────────────┤
│ 彼      │        0 │      3 │ head          │
│ は      │        0 │      3 │ function      │
│ 赤い    │        1 │      2 │ head_function │
│ 花      │        2 │      3 │ head          │
│ を      │        2 │      3 │ function      │
│ 見      │        3 │   NULL │ head          │
│ た      │        3 │   NULL │ function      │
│ 。      │        3 │   NULL │ other         │
└─────────┴──────────┴────────┴───────────────┘
```

| Field | Meaning |
| --- | --- |
| `sentence` | The number of the sentence in the text, from 0 |
| `bunsetsu` | The number of the bunsetsu of the token in its sentence, from 0 |
| `head` | The number of the bunsetsu that it depends on; NULL for the last bunsetsu of a sentence |
| `role` | What the token is in its bunsetsu: `head`, `function`, `head_function` (both) or `other` |
| `score` | The score of the decision that attached the bunsetsu to its head; 0 where nothing was decided |

The release also has models for UniDic: `lindera-dependency-unidic`, `lindera-dependency-unidic-cwj`, and `lindera-dependency-unidic-csj`. The features `embed-dependency-ipadic`, `embed-dependency-unidic`, `embed-dependency-unidic-cwj`, and `embed-dependency-unidic-csj` embed a model in the extension, which `model: "embedded://ipadic"` names.

## Full-text search

[`examples/cli`](examples/cli) has the first search of this section as a SQL file, with a configuration file for a downloaded dictionary, to run in the DuckDB CLI.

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

## Link into a Rust application

An application in Rust can link lindera-duckdb into its own binary, in place of loading the extension from a file. It turns off the default features of lindera-duckdb, which make the loadable extension, and turns on `static`:

```toml
[dependencies]
duckdb = { version = "=1.20001.0", features = ["bundled"] }
lindera = "7.4"
lindera-duckdb = { version = "7.4.3", default-features = false, features = ["static", "embed-ipadic"] }
```

`register_extension_with_tokenizer` registers the extension with a tokenizer of Lindera that the application makes in code, with no configuration file. Every database that the process opens after the call has `lindera_tokenize`, without a `LOAD`:

```rust
use duckdb::Connection;
use lindera::analysis::tokenizer::Tokenizer;
use lindera::dictionary::load_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dictionary = load_dictionary("embedded://ipadic")?;
    let tokenizer = Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None));
    lindera_duckdb::register_extension_with_tokenizer(tokenizer)?;

    let connection = Connection::open_in_memory()?;
    let words: String = connection.query_row(
        "SELECT array_to_string([t.surface FOR t IN lindera_tokenize('日本語の全文検索')], ' ')",
        [],
        |row| row.get(0),
    )?;
    println!("{words}");
    Ok(())
}
```

It prints `日本語 の 全文 検索`, and the binary needs no shared library of DuckDB or of lindera-duckdb, and no file of a dictionary.

`register_extension` registers the extension as DuckDB loads it from a file: `lindera_tokenize` takes the [configuration file](#configure) that `lindera_config_file` or `LINDERA_CONFIG_FILE` names.

[`examples/rust`](examples/rust) is an application that searches a table for the words of a query:

```sh
cargo run --manifest-path examples/rust/Cargo.toml -- 東京の空港
```

Keep in mind:

- The application needs the `duckdb` of the DuckDB that lindera-duckdb is built for, v2.0.1, which is `=1.20001.0`: Cargo links one libduckdb-sys into a build, and fails to resolve the dependencies of an application with another. [`duckdb-neo`](https://crates.io/crates/duckdb-neo) `=0.20001.0` works as well
- The feature `bundled` of `duckdb` compiles DuckDB into the binary, which takes minutes. Without it, the build downloads the shared library of DuckDB: `cargo run` and `cargo test` find it, but the binary on its own needs it where the loader of the system looks, such as in a directory of `LD_LIBRARY_PATH` on Linux
- A database that was open before the first call does not have the function
- `SET lindera_config_file` still takes the configuration of a file in place of the registered tokenizer, which does not read `LINDERA_CONFIG_FILE`
- A second call takes the place of the tokenizer for every database of the process. Tokenize the queries as the indexed text was, as with a configuration file
- The tokenizer can have the character filters and token filters of a configuration: the `TokenizerBuilder` of Lindera makes one
- The application uses the same Lindera 7 as lindera-duckdb, so that the `Tokenizer` it makes is the type that the function takes

## DuckDB-Wasm

The extension also runs in a browser, in [DuckDB-Wasm](https://github.com/duckdb/duckdb-wasm). It needs a DuckDB-Wasm of DuckDB v2.0.1, which is `@duckdb/duckdb-wasm@1.33.1-dev136.0` on npm. The version that npm installs by default is of an older DuckDB, and does not load the extension.

### Run the example

[`examples/wasm`](examples/wasm) is a page that tokenizes text and searches it with `fts`, in the browser alone. Besides what `make build` needs, it needs [Emscripten](https://emscripten.org/docs/getting_started/downloads.html) 6.0.9, with `emcc` on the `PATH`, and Node.js 22.12 or later:

```sh
rustup target add wasm32-unknown-emscripten
make wasm
npm ci --prefix examples/wasm
npm start --prefix examples/wasm
```

Open <http://localhost:8080>. The page downloads IPADIC from the Lindera release once, and keeps it in the browser.

`make wasm` writes the extension to `build/wasm_eh/release/lindera.duckdb_extension.wasm`, and takes `FEATURES` as `make build` does. To run the example with an extension that is built already, name the file in `LINDERA_EXTENSION`.

### Use it in an application

Serve the extension from your site, and load it by its URL into a database that accepts unsigned extensions:

```js
await db.open({ allowUnsignedExtensions: true });
const connection = await db.connect();
await connection.query(`LOAD '${location.origin}/lindera.duckdb_extension.wasm'`);
```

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

[`examples/wasm/src/database.js`](examples/wasm/src/database.js) has the whole of it: downloading and unpacking a dictionary, and writing, registering and removing its files.

A web server of another origin has to allow the page to read its files (CORS). The releases on GitHub do not, so host the dictionary yourself.

Keep in mind:

- The user dictionary of a configuration file is read from the same places
- DuckDB-Wasm keeps a file of a web server as it was when it was first read. Call `db.dropFiles()` to have the next query read a changed configuration file; it lets go of the registered files too, and logs a harmless `NoModificationAllowedError` for each of those of OPFS
- The model of `japanese_dependency` cannot be read from a file. Build the extension with a feature that embeds it, such as `embed-dependency-ipadic`
- The extension is built for the platform `wasm_eh`, and tested in Chrome only

## Test

Run the tests of the crate, and load the built extension into DuckDB to run the SQL tests in `test/sql`:

```sh
make test
make e2e
make test-features
make test-wasm
```

`make e2e` builds the extension in `build/debug`, downloads the IPADIC dictionary of the Lindera release and the model of the dependency filter for it into `.tmp`, writes configuration files for them, and runs every SQL test. It then runs the tests of [`examples/rust`](#link-into-a-rust-application), an application with the extension in its binary, which download the shared library of DuckDB. `make e2e-release` does the same with the release build in `build/release`, as the CI does. `make test_release` runs the SQL tests on the release build without the dictionary: the tests that tokenize text are skipped unless `LINDERA_TEST_CONFIG_FILE` names a configuration file, and `LINDERA_TEST_DEPENDENCY_CONFIG_FILE` one with the dependency filter. `make test-features` runs the unit tests and the SQL tests with the features that embed IPADIC, UniDic, JUMAN, and the model for IPADIC. `make test-wasm` builds the extension for DuckDB-Wasm and tests it and [its example](#run-the-example) in Chrome, which has to be installed.

## Lint

Format the code, then check the format, run clippy on all targets, as the extension, as the library of an application with its example, and with the features of `make test-features`, and check the documentation of the public and the private items with rustdoc, clippy and rustdoc with warnings as errors, as the CI does:

```sh
make format
make check-format
make lint
make lint-features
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
