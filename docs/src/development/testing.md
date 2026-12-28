# Testing

| Target | What it checks |
| --- | --- |
| `make test` | The unit tests of the Rust code. The tests embed IPADIC, which the extension does not |
| `make e2e` | The extension in DuckDB: builds it in debug mode, loads it, and runs every SQL test. Then the tests of `examples/rust`, which download the shared library of DuckDB |
| `make e2e-release` | The same with the release build. The CI runs this one on every platform |
| `make test-features` | The unit tests and the SQL tests with the features that embed IPADIC, UniDic, JUMAN, and the model for IPADIC |
| `make test-wasm` | The extension for DuckDB-Wasm, and its example, in Chrome. It needs what [the build for DuckDB-Wasm](build.md#build-for-duckdb-wasm) needs, and Chrome |

## The SQL tests

`make e2e` and `make e2e-release` test the file that users load, `lindera.duckdb_extension`, in the DuckDB v2.0.1 of the Python package `duckdb`. They download IPADIC and the model for it from the release of Lindera into `.tmp`, and write a configuration file for each of the three tests that need one:

| File | What it checks | Environment variable |
| --- | --- | --- |
| `test/sql/lindera.test` | The registration, the setting, and the errors, without a dictionary | None |
| `test/sql/lindera_dictionary.test` | The tokens, NULL and empty strings, inputs of many rows, and the search with `fts` | `LINDERA_TEST_CONFIG_FILE` |
| `test/sql/lindera_dependency.test` | The dependencies | `LINDERA_TEST_DEPENDENCY_CONFIG_FILE` |
| `test/sql/lindera_shared.test` | The tokens and the search results of [the shared files](#the-files-shared-with-lindera-sqlite-and-lindera-tantivy) | `LINDERA_TEST_SHARED_CONFIG_FILE` |

A test whose variable is not set is **skipped**, and the run still succeeds. So `make test_release` alone, which builds nothing and sets no variable, runs only the first file.

After the first `make e2e-release`, run the tests again without a build:

```sh
LINDERA_TEST_CONFIG_FILE=.tmp/lindera-ipadic-7.4.3.yml \
LINDERA_TEST_DEPENDENCY_CONFIG_FILE=.tmp/lindera-dependency-ipadic-7.4.3.yml \
LINDERA_TEST_SHARED_CONFIG_FILE=.tmp/lindera-shared-ipadic-7.4.3.yml \
make test_release
```

## The files shared with lindera-sqlite and lindera-tantivy

lindera-duckdb, [lindera-sqlite](https://github.com/lindera/lindera-sqlite) and [lindera-tantivy](https://github.com/lindera/lindera-tantivy) have the same configuration for IPADIC, and test it with the same texts, documents and queries. A result that differs between two of them comes from the engines, or is a bug.

| File | Contents |
| --- | --- |
| `resources/lindera.yml` | The configuration |
| `resources/shared/tokens.tsv` | Texts, and the tokens of each |
| `resources/shared/documents.tsv` | Documents to search |
| `resources/shared/queries.tsv` | Queries, and the documents that have all of the words of each |

The unit test of `resources/lindera.yml` reads `tokens.tsv`, and `test/sql/lindera_shared.test` reads the three files in `resources/shared`. `make e2e` and `make e2e-release` run it with `examples/cli/lindera.yml`, whose dictionary is a directory, and `make test-features` with `resources/lindera.yml`. Change the filters in both.

Change these files in the three repositories, so that they stay the same, byte for byte. This compares one with that of lindera-sqlite, and prints nothing when they are the same:

```sh
curl -fsSL https://raw.githubusercontent.com/lindera/lindera-sqlite/main/resources/shared/tokens.tsv | cmp - resources/shared/tokens.tsv
```

## Write an SQL test

The files in `test/sql` are in the format of [SQLLogicTest](https://duckdb.org/docs/stable/dev/sqllogictest/intro). The runner takes every file `*.test` there:

```text
require lindera

require-env LINDERA_TEST_CONFIG_FILE

statement ok
SET lindera_config_file = '${LINDERA_TEST_CONFIG_FILE}';

query I
SELECT len(lindera_tokenize('東京に行く'));
----
3
```

- `require lindera` loads the extension
- A test that tokenizes needs `require-env`, as the CI of DuckDB Community Extensions runs the tests without a dictionary
- The columns of a result are separated by tabs
- Test an input of more than 2,048 rows, the size of a chunk, when the change is in how the vectors are read or written

Make sure that a new test fails without the change that it tests.

## The CI

| Workflow | When | What |
| --- | --- | --- |
| `regression.yml` | Every pull request, and every push to `main` | The [lint](lint_and_benchmark.md), and the tests: `make test` and `make e2e-release` on the six platforms, `make test-features` and `make test-wasm` on Linux |
| `periodic.yml` | Every Sunday | `make test` and `make e2e-release` with the stable and the beta toolchain of Rust, and with nightly on Linux |
| `release.yml` | A tag, or by hand | The tests on every platform, then the [release](release.md) |
| `deploy-docs.yml` | A change of `docs/` | The [documentation](documentation.md) |
