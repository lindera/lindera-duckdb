//! The setting `lindera_config_file`, and the resolution of the configuration file of a query.
//!
//! A query reads the configuration file that the setting names. When the setting is empty, it
//! reads the file that the environment variable `LINDERA_CONFIG_FILE` names, as lindera-sqlite
//! does.

use std::ffi::OsString;
use std::path::PathBuf;

use duckdb_neo::{
    DuckDBType, Error, FromValue, Result, ToValue,
    connection::{Context, SettingScope},
    custom_option::{CustomOptionBuilder, CustomOptionCallbacks},
    extension::Extension,
    value::Value,
};

/// The name of the setting, as used in `SET` and `current_setting`.
pub const CONFIG_FILE_SETTING: &str = "lindera_config_file";

/// The environment variable read when the setting is empty.
pub const CONFIG_FILE_ENV: &str = "LINDERA_CONFIG_FILE";

/// The message of the error of a query that finds no configuration file.
pub const NO_CONFIG_FILE_MESSAGE: &str = "lindera: no configuration file; run SET lindera_config_file = '<path>' or set LINDERA_CONFIG_FILE";

/// Picks the configuration file from the value of the setting and of the environment variable.
///
/// The setting wins when it is neither NULL nor empty. Otherwise the environment variable is used
/// when it is not empty.
///
/// # Errors
///
/// Returns [`NO_CONFIG_FILE_MESSAGE`] when neither names a file.
pub fn resolve_config_file(
    setting: Option<&str>,
    env: Option<OsString>,
) -> std::result::Result<PathBuf, String> {
    if let Some(setting) = setting.filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(setting));
    }
    match env {
        Some(env) if !env.is_empty() => Ok(PathBuf::from(env)),
        _ => Err(NO_CONFIG_FILE_MESSAGE.to_owned()),
    }
}

/// Reads the configuration file of the query that `context` binds.
///
/// # Errors
///
/// Fails when the setting cannot be read, or when neither the setting nor `LINDERA_CONFIG_FILE`
/// names a file.
pub fn config_file(context: &Context) -> Result<PathBuf> {
    let (value, _) = context.config()?.get_value(CONFIG_FILE_SETTING)?;
    let setting = String::from_value(&value)?;
    resolve_config_file(setting.as_deref(), std::env::var_os(CONFIG_FILE_ENV))
        .map_err(Error::invalid_input)
}

/// Keeps every value of the setting; NULL and the empty string both mean "not set".
struct ConfigFileOption;

impl CustomOptionCallbacks for ConfigFileOption {
    fn update(
        &self,
        context: &Context,
        value: Value,
        _scope: SettingScope,
        is_reset: bool,
    ) -> Result<Value> {
        if is_reset {
            return String::new().value(context);
        }
        Ok(value)
    }
}

/// Registers the setting `lindera_config_file`, empty by default.
pub(crate) fn register(extension: &Extension) -> Result<()> {
    CustomOptionBuilder::new(
        CONFIG_FILE_SETTING,
        "The Lindera configuration file (lindera.yml) of the functions of the extension lindera. When empty, LINDERA_CONFIG_FILE is used",
        String::logical_type(extension)?,
        ConfigFileOption,
    )
    .default_value(String::new().value(extension)?)
    .default_scope(SettingScope::Global)
    .register(extension)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_wins_over_the_environment() {
        let file = resolve_config_file(Some("setting.yml"), Some(OsString::from("env.yml")));
        assert_eq!(file, Ok(PathBuf::from("setting.yml")));
    }

    #[test]
    fn an_empty_setting_falls_back_to_the_environment() {
        for setting in [None, Some("")] {
            let file = resolve_config_file(setting, Some(OsString::from("env.yml")));
            assert_eq!(file, Ok(PathBuf::from("env.yml")));
        }
    }

    #[test]
    fn neither_is_an_error() {
        for env in [None, Some(OsString::new())] {
            let file = resolve_config_file(Some(""), env);
            assert_eq!(file, Err(NO_CONFIG_FILE_MESSAGE.to_owned()));
        }
    }
}
