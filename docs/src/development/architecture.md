# Architecture

lindera-duckdb connects two things: the scalar functions of DuckDB, through the C API of extensions, and the `Tokenizer` of Lindera. It holds no code for the analysis of text.

## Principles

- **No function that Lindera does not have.** `lindera_tokenize` is the `tokenize` of Lindera. What SQL can make from its result, such as the tokens joined by spaces, is not a function of the extension
- **Filters belong to the configuration file.** The function has no options: what is dropped or changed is in `lindera.yml`, as for the other bindings of Lindera
- **No dictionary in a release.** The user downloads the one they need, and the features `embed-*` are for builds of one's own
- **The same shape as [lindera-sqlite](https://github.com/lindera/lindera-sqlite)**: the layout of the repository, the targets of the `Makefile`, the workflows, and the names of the features

## The source

| File | Contents |
| --- | --- |
| `src/lib.rs` | The entry point, which registers the setting and the function, and the public functions for an application in Rust |
| `src/config.rs` | The setting `lindera_config_file`, and the choice between the setting and `LINDERA_CONFIG_FILE` |
| `src/bind.rs` | `TokenizerBind`, the tokenizer of a query |
| `src/cache.rs` | The tokenizers of the process, one for each configuration file |
| `src/wasm.rs` | What takes the place of `cache.rs` in DuckDB-Wasm |
| `src/tokenize.rs` | `lindera_tokenize`: the types of its result, its execution, and its registration |
| `benches/bench.rs` | The [benchmark](lint_and_benchmark.md#benchmark) |
| `test/sql/` | The [SQL tests](testing.md#write-an-sql-test) |
| `resources/` | The examples of configuration files |
| `examples/` | The examples for the CLI, for Rust, and for DuckDB-Wasm |

## From LOAD to a result

1. **`LOAD`.** DuckDB calls the entry point `entrypoint` in `src/lib.rs`, which registers the setting and the function. No dictionary is read yet
2. **Bind.** When DuckDB plans a query, `TokenizerBind::new` picks the tokenizer: that of the file in the setting, then, in an application that registered one, the registered tokenizer, then that of the file in `LINDERA_CONFIG_FILE`. The query keeps this tokenizer to its end
3. **Cache.** `cache::tokenizer` returns the tokenizer of the file, or builds it. The key is the canonical path of the file. An entry is built again when the modification time of the file has changed. The files of the dictionary are not looked at
4. **Execution.** DuckDB calls `Tokenize::exec` with a chunk of rows, from several threads. All the rows are tokenized first, as DuckDB needs the size of each level of a nested list before it is written. Then the lists are written into the vector of the result

`Tokenizer::tokenize` takes `&self`, so the threads share one `Arc<Tokenizer>` without a lock. The lock of the cache is held only during the bind. It is held while a tokenizer is built, so that two queries do not load the same dictionary twice.

The function is registered as consistent within a query, and not as always consistent: the setting can change between two queries, so DuckDB must not keep a result from one for the other.

## Errors

The message of an error that a user can cause starts with `lindera:`, and DuckDB shows it as an `Invalid Input Error`. [Troubleshooting](../guide/troubleshooting.md) explains them; a new one belongs there too.

## The features

A build has one of two features, which decide where the functions of DuckDB come from:

| Feature | The crate is | DuckDB comes from |
| --- | --- | --- |
| `extension`, on by default | The extension that DuckDB loads from a file | The process that loads the extension |
| `static` | A library for an application in Rust | The `duckdb` of the application |

`dependency`, on by default too, adds the token filter `japanese_dependency`. The features `embed-*` embed [dictionaries and models](../guide/embedded_dictionaries.md).

The crate type in `Cargo.toml` is that of a library for Rust. The `Makefile` builds the extension from the same source, with `cargo rustc --crate-type cdylib`, and that for DuckDB-Wasm as a `staticlib`, which `emcc` links.

## DuckDB-Wasm

In a browser, the standard library of Rust sees no files. `src/wasm.rs` reads the configuration file, the dictionary, and the user dictionary through the file system of DuckDB. It differs from `src/cache.rs` in two ways:

- An entry of the cache is built again when the content of the configuration file has changed, as there is no modification time
- The files that a filter names, such as the model of `japanese_dependency`, are not read. They have to be embedded
