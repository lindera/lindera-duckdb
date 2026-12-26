//! The SQL function `lindera_tokenize` for DuckDB, which tokenizes text with
//! [Lindera](https://github.com/lindera/lindera).
//!
//! The crate is one of two things, which its features choose:
//!
//! | Feature | What the crate is |
//! |---|---|
//! | `extension`, on by default | the extension `lindera`, which DuckDB loads from a file with `LOAD` |
//! | `static` | a library that an application in Rust links, with the extension in its own binary |
//!
//! The [documentation](https://lindera.github.io/lindera-duckdb/) has a guide for the users of the
//! extension, and one for its developers.
//!
//! # Linking into a Rust application
//!
//! The application turns off the default features, and turns on `static`. The `duckdb` of the
//! application has the version of the DuckDB that this crate is for:
//!
//! ```toml
//! [dependencies]
//! duckdb = { version = "=1.20001.0", features = ["bundled"] }
//! lindera = "7.4"
//! lindera-duckdb = { version = "7.4.3", default-features = false, features = ["static", "embed-ipadic"] }
//! ```
//!
//! `register_extension_with_tokenizer` registers the extension with a tokenizer that the
//! application makes in code, and `register_extension` with the configuration file that a user of
//! the extension names. Every database that the process opens afterwards has `lindera_tokenize`:
//!
//! ```ignore
//! let dictionary = load_dictionary("embedded://ipadic")?;
//! let tokenizer = Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None));
//! lindera_duckdb::register_extension_with_tokenizer(tokenizer)?;
//!
//! let connection = Connection::open_in_memory()?;
//! ```
//!
//! # SQL
//!
//! | Item | Kind | Result |
//! |---|---|---|
//! | `lindera_tokenize(text)` | scalar function | a list of structs with the surface, the byte offsets, the details, and the dependency of each token |
//! | `lindera_config_file` | setting | the Lindera configuration file (`lindera.yml`) of the function |
//!
//! The extension adds no function that Lindera does not have: `lindera_tokenize` exposes the
//! `tokenize` of a Lindera tokenizer, and SQL builds anything else from its result. For DuckDB's
//! `fts` extension, which splits text on whitespace, the surfaces joined by spaces make the
//! indexed column and the query:
//!
//! ```sql
//! SELECT array_to_string([t.surface FOR t IN lindera_tokenize(body)], ' ') FROM docs;
//! ```
//!
//! The function reads the configuration file that the setting names, or, when it is empty, the
//! file that the environment variable `LINDERA_CONFIG_FILE` names. The extension embeds no
//! dictionary by default: the configuration file points at one on the filesystem. A build with an
//! `embed-*` feature embeds one, which the configuration file names as `embedded://ipadic`.
//!
//! A build for DuckDB-Wasm reads the same files through DuckDB, from the origin private file system
//! of the browser or over HTTP, in a module `wasm` that takes the place of `cache`.

#[cfg(not(any(feature = "extension", feature = "static")))]
compile_error!(
    "lindera-duckdb needs one of its features: `extension`, on by default, for the extension that DuckDB loads, or `static` for an application that links it"
);

use duckdb_neo::{Result, duckdb_entrypoint_c_api_v2, extension::Extension};
#[cfg(feature = "static")]
use lindera::analysis::tokenizer::Tokenizer;

mod bind;
#[cfg(not(target_os = "emscripten"))]
mod cache;
mod config;
mod tokenize;
#[cfg(target_os = "emscripten")]
mod wasm;

/// The category every function of this extension is documented under in `duckdb_functions()`.
const CATEGORY: &str = "lindera";

/// Registers the setting and the function of the extension when DuckDB loads it.
///
/// # Errors
///
/// Fails when DuckDB refuses a registration.
#[duckdb_entrypoint_c_api_v2(extension_name = "lindera", api_version = "2.0.1")]
fn entrypoint(extension: &Extension) -> Result<()> {
    config::register(extension)?;
    tokenize::register(extension)?;
    Ok(())
}

/// Registers the extension for every database that this process opens afterwards, without a `LOAD`.
///
/// `lindera_tokenize` works as in the extension that DuckDB loads from a file: it takes the
/// configuration file that the setting `lindera_config_file` or the environment variable
/// `LINDERA_CONFIG_FILE` names.
///
/// A database that is open already does not get the function. When
/// [`register_extension_with_tokenizer`] was called before, its tokenizer is no longer used.
///
/// # Errors
///
/// Fails when DuckDB refuses the registration.
#[cfg(feature = "static")]
pub fn register_extension() -> Result<()> {
    register_static(None)
}

/// Registers the extension for every database that this process opens afterwards, without a `LOAD`,
/// with a tokenizer that the application made.
///
/// `lindera_tokenize` uses `tokenizer`, and needs no configuration file: it does not read the
/// environment variable `LINDERA_CONFIG_FILE`. A file that the setting `lindera_config_file` names
/// still wins.
///
/// A database that is open already does not get the function. A second call takes the place of the
/// tokenizer, for all the databases of the process.
///
/// # Errors
///
/// Fails when DuckDB refuses the registration.
#[cfg(feature = "static")]
pub fn register_extension_with_tokenizer(tokenizer: Tokenizer) -> Result<()> {
    register_static(Some(tokenizer))
}

/// Registers the entrypoint in DuckDB, which keeps one registration of it, then sets the tokenizer.
#[cfg(feature = "static")]
fn register_static(tokenizer: Option<Tokenizer>) -> Result<()> {
    // SAFETY: the macro of the entrypoint makes this function, for this version of the C API.
    unsafe {
        duckdb_neo::extension::register_static_extension(duckdb_extension_lindera_describe)?;
    }
    bind::set_application_tokenizer(tokenizer);
    Ok(())
}
