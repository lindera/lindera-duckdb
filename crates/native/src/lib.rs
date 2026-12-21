//! The entrypoint of the DuckDB extension `lindera`.
//!
//! The function and the setting themselves live in [`lindera_duckdb_core`].

use duckdb_neo::{Result, duckdb_entrypoint_c_api_v2, extension::Extension};

/// Registers the function and the setting of the extension when DuckDB loads it.
#[duckdb_entrypoint_c_api_v2(extension_name = "lindera", api_version = "2.0.1")]
pub fn entrypoint(extension: &Extension) -> Result<()> {
    lindera_duckdb_core::register(extension)
}
