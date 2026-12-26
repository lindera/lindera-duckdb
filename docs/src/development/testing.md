# Testing

| Target | What it checks |
| --- | --- |
| `make test` | The unit tests of the Rust code. The tests embed IPADIC, which the extension does not |
| `make e2e` | The extension in DuckDB: builds it in debug mode, loads it, and runs every SQL test. Then the tests of `examples/rust`, which download the shared library of DuckDB |
| `make e2e-release` | The same with the release build. The CI runs this one on every platform |
| `make test-features` | The unit tests and the SQL tests with the features that embed IPADIC, UniDic, JUMAN, and the model for IPADIC |
| `make test-wasm` | The extension for DuckDB-Wasm, and its example, in Chrome. It needs what [the build for DuckDB-Wasm](build.md#build-for-duckdb-wasm) needs, and Chrome |

## The SQL tests

`make e2e` and `make e2e-release` test the file that users load, `lindera.duckdb_extension`, in the DuckDB v2.0.1 of the Python package `duckdb`. They download IPADIC and the model for it from the release of Lindera into `.tmp`, and write a configuration file for each of the two tests that need one:

| File | What it checks | Environment variable |
| --- | --- | --- |
| `test/sql/lindera.test` | The registration, the setting, and the errors, without a dictionary | None |
| `test/sql/lindera_dictionary.test` | The tokens, NULL and empty strings, inputs of many rows, and the search with `fts` | `LINDERA_TEST_CONFIG_FILE` |
| `test/sql/lindera_dependency.test` | The dependencies | `LINDERA_TEST_DEPENDENCY_CONFIG_FILE` |

A test whose variable is not set is **skipped**, and the run still succeeds. So `make test_release` alone, which builds nothing and sets no variable, runs only the first file.

After the first `make e2e-release`, run the tests again without a build:

```sh
LINDERA_TEST_CONFIG_FILE=.tmp/lindera-ipadic-7.4.3.yml \
LINDERA_TEST_DEPENDENCY_CONFIG_FILE=.tmp/lindera-dependency-ipadic-7.4.3.yml \
make test_release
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
