//! `lindera_split(text, separator := ' ')`: the surfaces of the tokens of `text`, joined by
//! `separator`.
//!
//! DuckDB's `fts` extension has no tokenizer hook, so this function makes the text that an FTS
//! index is built on, and the query passed to `match_bm25()`. The default `regex` tokenizer of
//! `fts` splits on whitespace, which keeps the tokens of Lindera as they are.

use duckdb_neo::{
    DuckDBType, Result,
    bind_arguments::BindArguments,
    connection::Context,
    data_chunk::VectorCollection,
    enums::{FunctionProperty, FunctionPropertyStability},
    error::Error,
    extension::Extension,
    scalar::{ScalarBindCallbacks, ScalarCallbacks, ScalarFunctionBuilder},
    signature::{FunctionDocumentationBuilder, FunctionParameter, SignatureBuilder},
    vector::{Unknown, Vector},
};
use lindera::analysis::tokenizer::Tokenizer;

use crate::CATEGORY;
use crate::bind::TokenizerBind;

/// The name of the function.
pub const NAME: &str = "lindera_split";

/// The separator when the call gives none.
pub const DEFAULT_SEPARATOR: &str = " ";

struct Split;

impl ScalarBindCallbacks for Split {
    fn bind(&self, context: &Context, _arguments: BindArguments<'_>) -> Result<Self::BindData> {
        TokenizerBind::new(context)
    }
}

impl ScalarCallbacks for Split {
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
        let bind = bind_data.ok_or_else(|| Error::internal("lindera_split: bind data missing"))?;
        let mut output = output.cast::<String>()?;
        output.set_size(vectors.row_count()?)?;

        let texts = vectors.get_vector_at::<String>(0)?.reader()?;
        let separators = vectors.get_vector_at::<String>(1)?.reader()?;
        let mut writer = output.writer()?;

        for (row, (text, separator)) in texts.iter().zip(separators.iter()).enumerate() {
            match (text, separator) {
                (Some(text), Some(separator)) => {
                    let joined = split(&bind.tokenizer, text, separator)?;
                    writer.set(row, &joined)?;
                }
                _ => writer.set_null(row)?,
            }
        }
        Ok(())
    }
}

/// Joins the surfaces of the tokens of `text` with `separator`.
///
/// # Errors
///
/// Fails when Lindera cannot tokenize `text`.
pub fn split(tokenizer: &Tokenizer, text: &str, separator: &str) -> Result<String> {
    let tokens = tokenizer
        .tokenize(text)
        .map_err(|error| Error::invalid_input(format!("lindera: cannot tokenize: {error}")))?;
    let mut joined = String::with_capacity(text.len() + tokens.len() * separator.len());
    for (index, token) in tokens.iter().enumerate() {
        if index > 0 {
            joined.push_str(separator);
        }
        joined.push_str(&token.surface);
    }
    Ok(joined)
}

/// Registers `lindera_split`.
pub(crate) fn register(extension: &Extension) -> Result<()> {
    ScalarFunctionBuilder::new(
        NAME,
        SignatureBuilder::new()
            .param(FunctionParameter::new::<String>("text"))
            .param(FunctionParameter::with_default(
                "separator",
                DEFAULT_SEPARATOR.to_owned(),
            ))
            .return_type(String::logical_type(extension)?)
            .documentation(
                FunctionDocumentationBuilder::new()
                    .description(
                        "Tokenizes text with Lindera and joins the surfaces of the tokens with the separator, a space by default. Use it to make the column of an FTS index and the query of match_bm25().",
                    )
                    .add_example("Split into words", "SELECT lindera_split('関西国際空港限定トートバッグ')")
                    .add_example(
                        "Split with a separator",
                        "SELECT lindera_split('関西国際空港限定トートバッグ', '/')",
                    )
                    .add_category(CATEGORY),
            ),
        Split,
    )
    .with_bind()
    // The result depends on the setting lindera_config_file, which can change between queries.
    .set_property(FunctionProperty::Stability(
        FunctionPropertyStability::ConsistentWithinQuery,
    ))
    .register(extension)
}
