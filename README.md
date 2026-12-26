# lindera-duckdb

A DuckDB extension that tokenizes text with [Lindera](https://github.com/lindera/lindera), a morphological analyzer for Japanese, Korean, and Chinese.

DuckDB's [`fts` extension](https://duckdb.org/docs/stable/core_extensions/full_text_search) ranks documents with BM25, but it accepts only its built-in tokenizers, which split text on whitespace and punctuation. With lindera-duckdb, `fts` indexes the words that Lindera finds.

## Documentation

- [English Documentation](https://lindera.github.io/lindera-duckdb/)
- [Japanese Documentation (日本語ドキュメント)](https://lindera.github.io/lindera-duckdb/ja/)

| For users | For developers |
| --- | --- |
| [Installation](https://lindera.github.io/lindera-duckdb/guide/installation.html) | [Build](https://lindera.github.io/lindera-duckdb/development/build.html) |
| [Quick Start](https://lindera.github.io/lindera-duckdb/guide/quickstart.html) | [Architecture](https://lindera.github.io/lindera-duckdb/development/architecture.html) |
| [Configuration](https://lindera.github.io/lindera-duckdb/guide/configuration.html) | [Testing](https://lindera.github.io/lindera-duckdb/development/testing.html) |
| [The Function lindera_tokenize](https://lindera.github.io/lindera-duckdb/guide/function.html) | [Lint and Benchmark](https://lindera.github.io/lindera-duckdb/development/lint_and_benchmark.html) |
| [Full-Text Search](https://lindera.github.io/lindera-duckdb/guide/full_text_search.html) | [Documentation](https://lindera.github.io/lindera-duckdb/development/documentation.html) |
| [Dependency Analysis](https://lindera.github.io/lindera-duckdb/guide/dependency.html) | [Release](https://lindera.github.io/lindera-duckdb/development/release.html) |
| [Troubleshooting](https://lindera.github.io/lindera-duckdb/guide/troubleshooting.html) | |

## Example

The extension needs DuckDB v2.0.1, and a dictionary. On Linux on x86_64, download the extension, and IPADIC for Japanese:

```sh
curl -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.4.3/lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip
unzip lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-ipadic-7.4.3.zip
unzip lindera-ipadic-7.4.3.zip
```

[Installation](https://lindera.github.io/lindera-duckdb/guide/installation.html) has the archives for the other platforms. Name the dictionary in a file `lindera.yml`:

```yaml
segmenter:
  mode: "normal"
  dictionary: "lindera-ipadic"
```

Start DuckDB in the same directory with `duckdb -unsigned`, and tokenize a text:

```sql
LOAD './lindera.duckdb_extension';
SET lindera_config_file = 'lindera.yml';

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

[Full-Text Search](https://lindera.github.io/lindera-duckdb/guide/full_text_search.html) goes on from here to a search with `fts`. [`examples/cli`](examples/cli) has such a search as a file to run.

## Build

```sh
git clone --recurse-submodules https://github.com/lindera/lindera-duckdb.git
cd lindera-duckdb
make build
```

It needs Rust, Python 3 with `venv`, Make, and Git, and writes the extension to `build/release/lindera.duckdb_extension`. [Build](https://lindera.github.io/lindera-duckdb/development/build.html) has the details, and those of Windows. [Embedded Dictionaries](https://lindera.github.io/lindera-duckdb/guide/embedded_dictionaries.html) shows how to put a dictionary inside the extension.

## Rust applications

An application in Rust can link lindera-duckdb into its own binary, with DuckDB and a dictionary: see [Rust Applications](https://lindera.github.io/lindera-duckdb/guide/rust.html), and [`examples/rust`](examples/rust).

## DuckDB-Wasm

The extension also runs in a browser. The dictionary comes from the origin private file system (OPFS) of the browser, or from a web server: see [DuckDB-Wasm](https://lindera.github.io/lindera-duckdb/guide/wasm.html), and [`examples/wasm`](examples/wasm).

## License

MIT
