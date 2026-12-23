//! The SQL function of the DuckDB extension `lindera`, which tokenizes text with
//! [Lindera](https://github.com/lindera/lindera).
//!
//! | Item | Kind | Result |
//! |---|---|---|
//! | [`tokenize`] | scalar function `lindera_tokenize(text)` | a list of structs with the surface, the byte offsets, the details, and the dependency of each token |
//! | [`config`] | setting `lindera_config_file` | the Lindera configuration file (`lindera.yml`) of the function |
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

use duckdb_neo::{Result, duckdb_entrypoint_c_api_v2, extension::Extension};

pub mod bind;
#[cfg(not(target_os = "emscripten"))]
pub mod cache;
pub mod config;
pub mod tokenize;
#[cfg(target_os = "emscripten")]
pub mod wasm;

/// The category every function of this extension is documented under in `duckdb_functions()`.
pub const CATEGORY: &str = "lindera";

/// Registers the setting and the function of the extension when DuckDB loads it.
///
/// # Errors
///
/// Fails when DuckDB refuses a registration.
#[duckdb_entrypoint_c_api_v2(extension_name = "lindera", api_version = "2.0.1")]
pub fn entrypoint(extension: &Extension) -> Result<()> {
    config::register(extension)?;
    tokenize::register(extension)?;
    Ok(())
}
