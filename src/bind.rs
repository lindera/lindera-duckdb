//! The bind data of the function of the extension: the tokenizer of the query.

use std::path::PathBuf;
use std::sync::Arc;
#[cfg(feature = "static")]
use std::sync::{PoisonError, RwLock};

use duckdb_neo::{Error, Result, connection::Context};
use lindera::analysis::tokenizer::Tokenizer;

use crate::config;

/// The tokenizer that the application registered, if any.
#[cfg(feature = "static")]
static APPLICATION_TOKENIZER: RwLock<Option<Arc<Tokenizer>>> = RwLock::new(None);

/// Sets the tokenizer of the queries whose setting names no configuration file.
#[cfg(feature = "static")]
pub(crate) fn set_application_tokenizer(tokenizer: Option<Tokenizer>) {
    *APPLICATION_TOKENIZER
        .write()
        .unwrap_or_else(PoisonError::into_inner) = tokenizer.map(Arc::new);
}

/// The tokenizer a call site uses, chosen when the query is bound.
///
/// Reading the setting at bind time makes each query use the configuration that was active when
/// it was planned.
pub struct TokenizerBind {
    /// The configuration file, as the setting or `LINDERA_CONFIG_FILE` names it. None for the
    /// tokenizer that the application registered.
    pub config_file: Option<PathBuf>,
    /// The tokenizer built from `config_file`, shared through the cache, or the registered one.
    pub tokenizer: Arc<Tokenizer>,
}

impl TokenizerBind {
    /// Picks the configuration file of the query and takes its tokenizer from the cache.
    ///
    /// The file of the setting comes first, then the tokenizer that the application registered,
    /// then the file of `LINDERA_CONFIG_FILE`.
    ///
    /// # Errors
    ///
    /// Fails when no configuration file is set, or when it does not make a tokenizer.
    pub fn new(context: &Context) -> Result<Self> {
        let setting = config::setting(context)?;
        #[cfg(feature = "static")]
        if setting.is_none() {
            let registered = APPLICATION_TOKENIZER
                .read()
                .unwrap_or_else(PoisonError::into_inner);
            if let Some(tokenizer) = registered.as_ref() {
                return Ok(Self {
                    config_file: None,
                    tokenizer: Arc::clone(tokenizer),
                });
            }
        }
        let env = std::env::var_os(config::CONFIG_FILE_ENV);
        let config_file =
            config::resolve_config_file(setting.as_deref(), env).map_err(Error::invalid_input)?;
        #[cfg(not(target_os = "emscripten"))]
        let tokenizer = crate::cache::tokenizer(&config_file);
        #[cfg(target_os = "emscripten")]
        let tokenizer = crate::wasm::tokenizer(context, &config_file.to_string_lossy());
        let tokenizer = tokenizer.map_err(Error::invalid_input)?;
        Ok(Self {
            config_file: Some(config_file),
            tokenizer,
        })
    }
}

impl PartialEq for TokenizerBind {
    /// Two call sites are equal when they use the same tokenizer of the same file.
    fn eq(&self, other: &Self) -> bool {
        self.config_file == other.config_file && Arc::ptr_eq(&self.tokenizer, &other.tokenizer)
    }
}
