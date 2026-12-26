# Rust Applications

An application in Rust can link lindera-duckdb into its own binary, in place of loading the extension from a file. With an embedded dictionary, the application is one file.

## Add the dependencies

The application turns off the default features of lindera-duckdb, which make the loadable extension, and turns on `static`:

```toml
[dependencies]
duckdb = { version = "=1.20001.0", features = ["bundled"] }
lindera = "7.4"
lindera-duckdb = { version = "7.4.3", default-features = false, features = ["static", "embed-ipadic"] }
```

The features that embed a dictionary are those of [Embedded Dictionaries](embedded_dictionaries.md).

## Register a tokenizer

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

It prints `日本語 の 全文 検索`. The binary needs no shared library of DuckDB or of lindera-duckdb, and no file of a dictionary.

## Use a configuration file

`register_extension` registers the extension as DuckDB loads it from a file: `lindera_tokenize` takes the [configuration file](configuration.md) that `lindera_config_file` or `LINDERA_CONFIG_FILE` names.

## Run the example

[`examples/rust`](https://github.com/lindera/lindera-duckdb/tree/main/examples/rust) in the repository is an application that searches a table for the words of a query:

```sh
cargo run --manifest-path examples/rust/Cargo.toml -- 東京の空港
```

## Keep in mind

- The application needs the `duckdb` of the DuckDB that lindera-duckdb is built for, v2.0.1, which is `=1.20001.0`: Cargo links one libduckdb-sys into a build, and fails to resolve the dependencies of an application with another. [`duckdb-neo`](https://crates.io/crates/duckdb-neo) `=0.20001.0` works as well
- The feature `bundled` of `duckdb` compiles DuckDB into the binary, which takes minutes. Without it, the build downloads the shared library of DuckDB: `cargo run` and `cargo test` find it, but the binary on its own needs it where the loader of the system looks, such as in a directory of `LD_LIBRARY_PATH` on Linux
- A database that was open before the first call does not have the function
- `SET lindera_config_file` still takes the configuration of a file in place of the registered tokenizer. The environment variable `LINDERA_CONFIG_FILE` is not read when a tokenizer is registered
- A second call takes the place of the tokenizer for every database of the process. Tokenize the queries as the indexed text was, as with a configuration file
- The tokenizer can have the character filters and token filters of a configuration: the `TokenizerBuilder` of Lindera makes one
- The application uses the same Lindera 7 as lindera-duckdb, so that the `Tokenizer` it makes is the type that the function takes

The [documentation of the crate](https://docs.rs/lindera-duckdb) has the two functions.
