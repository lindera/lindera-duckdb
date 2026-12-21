//! `lindera_tokenize(text)`: the tokens of `text` with their byte offsets and details.
//!
//! The result is a `LIST` of `STRUCT(surface VARCHAR, byte_start UBIGINT, byte_end UBIGINT,
//! details VARCHAR[])`, one element per token, which `unnest` turns into rows.

use duckdb_neo::{
    AsDuckDB, DuckDBType, Result,
    bind_arguments::BindArguments,
    connection::Context,
    data_chunk::VectorCollection,
    enums::{FunctionProperty, FunctionPropertyStability},
    error::Error,
    extension::Extension,
    scalar::{ScalarBindCallbacks, ScalarCallbacks, ScalarFunctionBuilder},
    signature::{FunctionDocumentationBuilder, FunctionParameter, SignatureBuilder},
    types::List,
    vector::{Unknown, Vector},
};
use lindera::analysis::tokenizer::Tokenizer;

use crate::CATEGORY;
use crate::bind::TokenizerBind;

/// The name of the function.
pub const NAME: &str = "lindera_tokenize";

/// One token, an element of the list `lindera_tokenize` returns.
#[derive(Debug, Clone, PartialEq, AsDuckDB)]
#[duckdb(reader, writer)]
pub struct LinderaToken {
    /// The text of the token, after the character and token filters of the configuration.
    pub surface: String,
    /// The byte offset of the start of the token in the input.
    pub byte_start: u64,
    /// The byte offset of the end of the token in the input.
    pub byte_end: u64,
    /// The details of the token, such as its part of speech, as the dictionary gives them.
    pub details: List<String>,
}

struct Tokenize;

impl ScalarBindCallbacks for Tokenize {
    fn bind(&self, context: &Context, _arguments: BindArguments<'_>) -> Result<Self::BindData> {
        TokenizerBind::new(context)
    }
}

impl ScalarCallbacks for Tokenize {
    type BindData = TokenizerBind;
    type InitData = ();

    fn exec(
        &self,
        _context: &Context,
        bind_data: Option<&Self::BindData>,
        _init_data: Option<&mut Self::InitData>,
        vectors: &mut VectorCollection,
        output: Vector<'_, Unknown>,
    ) -> Result<()> {
        let bind =
            bind_data.ok_or_else(|| Error::internal("lindera_tokenize: bind data missing"))?;
        let rows = vectors.row_count()?;

        // Every level of a nested list is sized before it is written, so tokenize every row first.
        let mut lists: Vec<Option<Vec<LinderaToken>>> = Vec::with_capacity(rows);
        for text in vectors.get_vector_at::<String>(0)?.reader()?.iter() {
            lists.push(match text {
                Some(text) => Some(tokenize(&bind.tokenizer, text)?),
                None => None,
            });
        }
        let tokens: usize = lists.iter().flatten().map(Vec::len).sum();
        let details: usize = lists
            .iter()
            .flatten()
            .flatten()
            .map(|token| token.details.0.len())
            .sum();

        let mut output = output.cast::<List<LinderaToken>>()?;
        output.set_size(rows)?;
        output.set_child_size(tokens)?;
        output
            .children_mut()
            .ok_or_else(|| Error::internal("lindera_tokenize: the list has no child"))?
            .get_vector_at_mut::<LinderaToken>(0)?
            .children_mut()
            .ok_or_else(|| Error::internal("lindera_tokenize: the struct has no fields"))?
            .get_vector_at_mut::<List<String>>(3)?
            .set_child_size(details)?;

        let mut writer = output.list_writer()?;
        for (row, list) in lists.iter().enumerate() {
            match list {
                Some(list) => writer.set_elements(row, list.iter().map(Some))?,
                None => writer.set_null(row)?,
            }
        }
        Ok(())
    }
}

/// Returns the tokens of `text`.
///
/// # Errors
///
/// Fails when Lindera cannot tokenize `text`.
pub fn tokenize(tokenizer: &Tokenizer, text: &str) -> Result<Vec<LinderaToken>> {
    let mut tokens = tokenizer
        .tokenize(text)
        .map_err(|error| Error::invalid_input(format!("lindera: cannot tokenize: {error}")))?;
    Ok(tokens
        .iter_mut()
        .map(|token| LinderaToken {
            surface: token.surface.to_string(),
            byte_start: token.byte_start as u64,
            byte_end: token.byte_end as u64,
            details: List(
                token
                    .details()
                    .into_iter()
                    .map(|detail| Some(detail.to_owned()))
                    .collect(),
            ),
        })
        .collect())
}

/// Registers `lindera_tokenize`.
pub(crate) fn register(extension: &Extension) -> Result<()> {
    ScalarFunctionBuilder::new(
        NAME,
        SignatureBuilder::new()
            .param(FunctionParameter::new::<String>("text"))
            .return_type(List::<LinderaToken>::logical_type(extension)?)
            .documentation(
                FunctionDocumentationBuilder::new()
                    .description(
                        "Tokenizes text with Lindera and returns a list of structs with the surface, the byte offsets in the input, and the details, such as the part of speech, of each token.",
                    )
                    .add_example(
                        "One row per token",
                        "SELECT unnest(lindera_tokenize('東京に行く'), recursive := true)",
                    )
                    .add_category(CATEGORY),
            ),
        Tokenize,
    )
    .with_bind()
    // The result depends on the setting lindera_config_file, which can change between queries.
    .set_property(FunctionProperty::Stability(
        FunctionPropertyStability::ConsistentWithinQuery,
    ))
    .register(extension)
}
