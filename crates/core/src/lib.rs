//! The SQL functions of the DuckDB extension `lindera`, which tokenizes text with
//! [Lindera](https://github.com/lindera/lindera).
//!
//! | Item | Kind | Result |
//! |---|---|---|
//! | [`split`] | scalar function `lindera_split(text, separator := ' ')` | the surfaces of the tokens joined by the separator |
//! | [`tokenize`] | scalar function `lindera_tokenize(text)` | a list of structs with the surface, the byte offsets, and the details of each token |
//! | [`config`] | setting `lindera_config_file` | the Lindera configuration file (`lindera.yml`) of both functions |
//!
//! The functions read the configuration file that the setting names, or, when it is empty, the
//! file that the environment variable `LINDERA_CONFIG_FILE` names. The extension embeds no
//! dictionary: the configuration file points at one on the filesystem.

use duckdb_neo::{Result, extension::Extension};

pub mod bind;
pub mod cache;
pub mod config;
pub mod split;
pub mod tokenize;

/// The category every function of this extension is documented under in `duckdb_functions()`.
pub const CATEGORY: &str = "lindera";

/// Registers the setting and the functions of the extension.
///
/// # Errors
///
/// Fails when DuckDB refuses a registration.
pub fn register(extension: &Extension) -> Result<()> {
    config::register(extension)?;
    split::register(extension)?;
    tokenize::register(extension)?;
    Ok(())
}
