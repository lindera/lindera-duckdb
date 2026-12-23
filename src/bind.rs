//! The bind data of the function of the extension: the tokenizer of the query.

use std::path::PathBuf;
use std::sync::Arc;

use duckdb_neo::{Error, Result, connection::Context};
use lindera::analysis::tokenizer::Tokenizer;

use crate::config;

/// The tokenizer a call site uses, chosen when the query is bound.
///
/// Reading the setting at bind time makes each query use the configuration that was active when
/// it was planned.
pub struct TokenizerBind {
    /// The configuration file, as the setting or `LINDERA_CONFIG_FILE` names it.
    pub config_file: PathBuf,
    /// The tokenizer built from `config_file`, shared through the cache.
    pub tokenizer: Arc<Tokenizer>,
}

impl TokenizerBind {
    /// Picks the configuration file of the query and takes its tokenizer from the cache.
    ///
    /// # Errors
    ///
    /// Fails when no configuration file is set, or when it does not make a tokenizer.
    pub fn new(context: &Context) -> Result<Self> {
        let config_file = config::config_file(context)?;
        #[cfg(not(target_os = "emscripten"))]
        let tokenizer = crate::cache::tokenizer(&config_file);
        #[cfg(target_os = "emscripten")]
        let tokenizer = crate::wasm::tokenizer(context, &config_file.to_string_lossy());
        let tokenizer = tokenizer.map_err(Error::invalid_input)?;
        Ok(Self {
            config_file,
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
