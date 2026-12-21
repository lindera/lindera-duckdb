//! A process-wide cache of tokenizers, keyed by their configuration file.
//!
//! Building a tokenizer reads the configuration file and loads its dictionary, so the functions of
//! the extension share one tokenizer per file across queries, connections, and threads. An entry
//! is rebuilt when the modification time of its configuration file changes. Changes to the
//! dictionary files themselves are not detected.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

use lindera::analysis::tokenizer::{Tokenizer, TokenizerBuilder};

/// A tokenizer and the modification time of the configuration file it was built from.
struct Entry {
    modified: SystemTime,
    tokenizer: Arc<Tokenizer>,
}

static CACHE: LazyLock<Mutex<HashMap<PathBuf, Entry>>> = LazyLock::new(Default::default);

/// Returns the tokenizer of the configuration file `path`, building it on the first use and
/// whenever the file has been modified since.
///
/// A relative `path` is resolved against the working directory of the process.
///
/// # Errors
///
/// Returns a message for the user when the file cannot be read or does not make a tokenizer.
pub fn tokenizer(path: &Path) -> Result<Arc<Tokenizer>, String> {
    let absolute = std::fs::canonicalize(path).map_err(|error| {
        format!(
            "lindera: cannot read the configuration file {}: {error}",
            path.display()
        )
    })?;
    let modified = std::fs::metadata(&absolute)
        .and_then(|metadata| metadata.modified())
        .map_err(|error| {
            format!(
                "lindera: cannot read the configuration file {}: {error}",
                path.display()
            )
        })?;

    // A poisoned lock only means that another thread panicked while holding it; the map itself
    // stays consistent, because every update is a single insert.
    let mut cache = CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(entry) = cache.get(&absolute)
        && entry.modified == modified
    {
        return Ok(Arc::clone(&entry.tokenizer));
    }

    let tokenizer = build(&absolute).map_err(|error| {
        format!(
            "lindera: cannot make a tokenizer from {}: {error}",
            path.display()
        )
    })?;
    let tokenizer = Arc::new(tokenizer);
    cache.insert(
        absolute,
        Entry {
            modified,
            tokenizer: Arc::clone(&tokenizer),
        },
    );
    Ok(tokenizer)
}

fn build(path: &Path) -> lindera::LinderaResult<Tokenizer> {
    TokenizerBuilder::from_file(path)?.build()
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::Write as _;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use super::*;

    const CONFIG: &str = "segmenter:\n  mode: \"normal\"\n  dictionary: \"embedded://ipadic\"\n";

    /// Writes `contents` to a new file in the temporary directory and returns its path.
    fn config_file(contents: &str) -> PathBuf {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "lindera-duckdb-cache-{}-{}.yml",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        File::create(&path)
            .and_then(|mut file| file.write_all(contents.as_bytes()))
            .expect("write the configuration file");
        path
    }

    #[test]
    fn the_same_file_shares_one_tokenizer() {
        let path = config_file(CONFIG);
        let first = tokenizer(&path).expect("tokenizer");
        let second = tokenizer(&path).expect("tokenizer");
        assert!(Arc::ptr_eq(&first, &second));
        std::fs::remove_file(path).expect("remove the configuration file");
    }

    #[test]
    fn a_modified_file_makes_a_new_tokenizer() {
        let path = config_file(CONFIG);
        let first = tokenizer(&path).expect("tokenizer");

        let modified = std::fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .expect("modification time");
        File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(modified + Duration::from_secs(10)))
            .expect("set the modification time");

        let second = tokenizer(&path).expect("tokenizer");
        assert!(!Arc::ptr_eq(&first, &second));
        std::fs::remove_file(path).expect("remove the configuration file");
    }

    #[test]
    fn a_missing_file_is_an_error() {
        let path = std::env::temp_dir().join("lindera-duckdb-cache-missing.yml");
        let error = tokenizer(&path).err().expect("a missing file");
        assert!(
            error.starts_with("lindera: cannot read the configuration file"),
            "{error}"
        );
    }

    #[test]
    fn a_configuration_without_a_dictionary_is_an_error() {
        let path = config_file(
            "segmenter:\n  mode: \"normal\"\n  dictionary: \"/nonexistent/dictionary\"\n",
        );
        let error = tokenizer(&path).err().expect("a missing dictionary");
        assert!(
            error.starts_with("lindera: cannot make a tokenizer from"),
            "{error}"
        );
        std::fs::remove_file(path).expect("remove the configuration file");
    }
}
