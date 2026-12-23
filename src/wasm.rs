//! The tokenizers of a build for DuckDB-Wasm, whose files are read through DuckDB.
//!
//! The standard library sees none of the files of a browser, so this module takes the place of
//! `cache` there. It reads the configuration file, the dictionary and the user dictionary through
//! the file system of DuckDB, from the origin private file system of the browser (`opfs://`),
//! from an HTTP server (`https://`), or from a file that the page has registered.
//!
//! The files that the filters of a configuration name, such as the model of
//! `japanese_dependency`, are left to Lindera, which cannot read them in a browser.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use duckdb_neo::connection::Context;
use duckdb_neo::file::{FileBuilder, FileSystem};
use lindera::LinderaResult;
use lindera::analysis::tokenizer::{Tokenizer, TokenizerBuilder};
use lindera::dictionary::core::character_definition::CharacterDefinition;
use lindera::dictionary::core::connection_cost_matrix::ConnectionCostMatrix;
use lindera::dictionary::core::prefix_dictionary::PrefixDictionary;
use lindera::dictionary::core::unknown_dictionary::UnknownDictionary;
use lindera::dictionary::{
    Dictionary, DictionaryBuilder, Metadata, UserDictionary, load_dictionary,
};

/// A tokenizer and the content of the configuration file it was built from.
struct Entry {
    config: Vec<u8>,
    tokenizer: Arc<Tokenizer>,
}

static CACHE: LazyLock<Mutex<HashMap<String, Entry>>> = LazyLock::new(Default::default);

/// Returns the tokenizer of the configuration file `path`, building it on the first use and
/// whenever the content of the file has changed since.
///
/// A file of a browser has no modification time that DuckDB could tell, so the content of the
/// configuration file, which is small, is compared instead. Changes to the dictionary files
/// themselves are not detected.
///
/// # Errors
///
/// Returns a message for the user when a file cannot be read or the configuration does not make a
/// tokenizer.
pub fn tokenizer(context: &Context, path: &str) -> Result<Arc<Tokenizer>, String> {
    let files = FileSystem::new(context).map_err(|error| format!("lindera: {error}"))?;
    let config = read(&files, path)
        .map_err(|error| format!("lindera: cannot read the configuration file {error}"))?;

    let mut cache = CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(entry) = cache.get(path)
        && entry.config == config
    {
        return Ok(Arc::clone(&entry.tokenizer));
    }

    let tokenizer = build(&files, &config)
        .map_err(|error| format!("lindera: cannot make a tokenizer from {path}: {error}"))?;
    let tokenizer = Arc::new(tokenizer);
    cache.insert(
        path.to_owned(),
        Entry {
            config,
            tokenizer: Arc::clone(&tokenizer),
        },
    );
    Ok(tokenizer)
}

/// Builds a tokenizer from the content of a configuration file.
fn build(files: &FileSystem<'_>, config: &[u8]) -> Result<Tokenizer, String> {
    let config: serde_json::Value = serde_yaml_ng::from_slice(config).map_err(text)?;
    let segmenter = &config["segmenter"];

    // Without a dictionary in the configuration, Lindera reports what is missing.
    let dictionary = match segmenter["dictionary"].as_str() {
        Some(uri) if uri.starts_with("embedded://") => Some(load_dictionary(uri).map_err(text)?),
        Some(directory) => Some(read_dictionary(files, directory)?),
        None => None,
    };
    let user_dictionary = match (&dictionary, segmenter["user_dictionary"].as_str()) {
        (Some(dictionary), Some(path)) => Some(read_user_dictionary(files, path, dictionary)?),
        _ => None,
    };

    TokenizerBuilder::from_config(config)
        .and_then(|builder| builder.build_with_dictionaries(dictionary, user_dictionary))
        .map_err(text)
}

/// Reads the files of a dictionary, as `Dictionary::load_from_path` of Lindera does.
fn read_dictionary(files: &FileSystem<'_>, directory: &str) -> Result<Dictionary, String> {
    let directory = directory.trim_end_matches('/');
    let file = |name: &str| {
        read(files, &format!("{directory}/{name}"))
            .map_err(|error| format!("cannot read the dictionary file {error}"))
    };

    // The format is checked first: the other files have no header, so those of an old dictionary
    // would be read as garbage instead of failing.
    let metadata = Metadata::load(&file("metadata.json")?).map_err(text)?;
    metadata.validate_format_version().map_err(text)?;

    let prefix_dictionary = PrefixDictionary::load(
        file("dict.trie")?,
        file("dict.valsidx")?,
        file("dict.vals")?,
        file("dict.wordsidx")?,
        file("dict.words")?,
    );
    let connection_cost_matrix = ConnectionCostMatrix::load(file("matrix.mtx")?);
    let character_definition = CharacterDefinition::load(&file("char_def.bin")?);
    let unknown_dictionary = UnknownDictionary::load(&file("unk.bin")?);

    let dictionary = || -> LinderaResult<Dictionary> {
        Ok(Dictionary {
            prefix_dictionary: Arc::new(prefix_dictionary?),
            connection_cost_matrix: Arc::new(connection_cost_matrix?),
            character_definition: Arc::new(character_definition?),
            unknown_dictionary: Arc::new(unknown_dictionary?),
            metadata: Arc::new(metadata),
        })
    };
    dictionary().map_err(text)
}

/// Reads a user dictionary for `dictionary`: a `.csv` is built, and a `.bin` is one that Lindera has
/// built.
fn read_user_dictionary(
    files: &FileSystem<'_>,
    path: &str,
    dictionary: &Dictionary,
) -> Result<UserDictionary, String> {
    let content =
        read(files, path).map_err(|error| format!("cannot read the user dictionary {error}"))?;
    match path.rsplit_once('.') {
        Some((_, "csv")) => DictionaryBuilder::new((*dictionary.metadata).clone())
            .with_system_matrix(&dictionary.connection_cost_matrix)
            .build_user_dict_from_reader(content.as_slice())
            .map_err(text),
        Some((_, "bin")) => UserDictionary::load(&content).map_err(text),
        _ => Err(format!(
            "the user dictionary {path} is neither a .csv nor a .bin"
        )),
    }
}

/// Reads a whole file through DuckDB. The error starts with the path.
fn read(files: &FileSystem<'_>, path: &str) -> Result<Vec<u8>, String> {
    let read = || -> duckdb_neo::Result<Vec<u8>> {
        let file = FileBuilder::new(files, path)?.read().open()?;
        // A size that does not fit in the memory of 32 bits fails in the read.
        let mut content = vec![0; usize::try_from(file.size()?).unwrap_or(0)];
        file.read_exact_at(0, &mut content)?;
        file.close()?;
        Ok(content)
    };
    read().map_err(|error| format!("{path}: {error}"))
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}
