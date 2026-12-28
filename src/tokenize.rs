//! `lindera_tokenize(text)`: the tokens of `text` with their byte offsets, details, and
//! dependencies.
//!
//! The result is a `LIST` of `STRUCT(surface VARCHAR, byte_start UBIGINT, byte_end UBIGINT,
//! details VARCHAR[], dependency STRUCT(sentence UINTEGER, bunsetsu UINTEGER, head UINTEGER,
//! role VARCHAR, score DOUBLE))`, one element per token, which `unnest` turns into rows.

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
use lindera::token::TokenDependency;

use crate::CATEGORY;
use crate::bind::TokenizerBind;

/// The name of the function.
pub const NAME: &str = "lindera_tokenize";

/// The bunsetsu of a token and the bunsetsu it depends on, which the token filter
/// `japanese_dependency` writes.
#[derive(Debug, Clone, PartialEq, AsDuckDB)]
#[duckdb(reader, writer)]
pub struct LinderaDependency {
    /// The number of the sentence in the text, from 0.
    pub sentence: u32,
    /// The number of the bunsetsu of the token in its sentence, from 0.
    pub bunsetsu: u32,
    /// The number of the bunsetsu that it depends on, or `None` for the last one of a sentence.
    pub head: Option<u32>,
    /// What the token is in its bunsetsu: `head`, `function`, `head_function` or `other`.
    pub role: String,
    /// The score of the decision that attached the bunsetsu to its head; 0 where nothing was
    /// decided.
    pub score: f64,
}

impl From<&TokenDependency> for LinderaDependency {
    fn from(dependency: &TokenDependency) -> Self {
        Self {
            sentence: dependency.sentence,
            bunsetsu: dependency.bunsetsu,
            head: dependency.head,
            role: dependency.role.as_str().to_owned(),
            score: dependency.score,
        }
    }
}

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
    /// The dependency of the token, or `None` unless the configuration has the token filter
    /// `japanese_dependency`.
    pub dependency: Option<LinderaDependency>,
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
            dependency: token.dependency().map(LinderaDependency::from),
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
                        "Tokenizes text with Lindera and returns a list of structs with the surface, the byte offsets in the input, the details, such as the part of speech, and the dependency of each token. The dependency is NULL unless the configuration has the token filter japanese_dependency.",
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// Returns the tokens of `text` with the configuration file `path`, relative to the repository.
    fn tokens(path: &str, text: &str) -> Vec<LinderaToken> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        let tokenizer = crate::cache::tokenizer(&path).expect("tokenizer");
        tokenize(&tokenizer, text).expect("tokens")
    }

    fn surfaces(path: &str, text: &str) -> Vec<String> {
        tokens(path, text)
            .into_iter()
            .map(|token| token.surface)
            .collect()
    }

    #[test]
    fn it_removes_particles_and_brackets_with_the_ipadic_config() {
        // 「 is 記号,括弧開 and 」 is 記号,括弧閉; は, を and と are particles.
        assert_eq!(
            surfaces("resources/lindera.yml", "彼は「本を読んだ」と言った。"),
            ["彼", "本", "読ん", "言っ"]
        );
    }

    #[test]
    fn it_converts_the_numbers_with_the_ipadic_config() {
        // A number becomes Arabic numerals, apart from its counter, so that 35本 and 三十五本 have
        // the same tokens. A word that is not a number in IPADIC, such as 一つ and 十二月, stays.
        // The last five are the limits: 二三日 reads as 23, 万 alone as 10000, and 十分 alone as
        // a number of minutes, while the month 三月 stays a word of its own, apart from 3月.
        let cases: [(&str, &[&str]); 14] = [
            ("三本", &["3", "本"]),
            ("3本", &["3", "本"]),
            ("三十五本", &["35", "本"]),
            ("35本", &["35", "本"]),
            ("二千二十六年", &["2026", "年"]),
            ("一万円", &["10000", "円"]),
            ("百二十三", &["123"]),
            ("一つ", &["一つ"]),
            ("十二月", &["十二月"]),
            ("二三日", &["23", "日"]),
            ("万円", &["10000", "円"]),
            ("十分", &["10", "分"]),
            ("三月", &["三月"]),
            ("3月", &["3", "月"]),
        ];
        let mismatches: Vec<_> = cases
            .into_iter()
            .filter_map(|(text, expected)| {
                let actual = surfaces("resources/lindera.yml", text);
                (actual != expected).then(|| format!("{text}: {actual:?}, not {expected:?}"))
            })
            .collect();
        assert!(mismatches.is_empty(), "{mismatches:#?}");
    }

    #[test]
    fn it_lowers_the_case_and_drops_the_symbols_with_the_ipadic_config() {
        let cases: [(&str, &[&str]); 13] = [
            ("Linderaを使う", &["lindera", "使う"]),
            ("ＬＩＮＤＥＲＡを使う", &["lindera", "使う"]),
            // The NFKC normalization makes ASCII symbols of the full-width ， and ？.
            ("東京,大阪", &["東京", "大阪"]),
            ("東京，大阪", &["東京", "大阪"]),
            ("検索？", &["検索"]),
            // Symbols in a row are one token: !? and ++.
            ("本当！？", &["本当"]),
            ("C++を学ぶ", &["c", "学ぶ"]),
            // A symbol still keeps the numbers beside it apart.
            ("3.5本", &["3", "5", "本"]),
            ("1,200円", &["1", "200", "円"]),
            // An ASCII symbol and the 。 beside it are one token. NFKC makes ...... of ……。
            ("面白い（笑）。", &["面白い", "笑"]),
            ("そうか……。", &["そう"]),
            // A limit: IPADIC has Tシャツ, and not tシャツ, and the filter `lowercase` runs after the
            // text is split.
            ("Tシャツ", &["tシャツ"]),
            ("tシャツ", &["t", "シャツ"]),
        ];
        // Every ASCII symbol, and every other symbol that the stop tags drop when it is alone, but
        // that is one token with an ASCII one beside it, so that `mapping` misses none.
        let others = "£‐―‖‘’“”′※←↑→↓−■□▲△▼▽◆◇○◎●★☆、。〃〈〉《》「」『』【】〒〓〔〕〜";
        let symbols = ('!'..='~')
            .filter(char::is_ascii_punctuation)
            .map(|symbol| format!("東京{symbol}大阪"))
            .chain(
                others
                    .chars()
                    .flat_map(|other| [format!("東京!{other}大阪"), format!("東京{other}!大阪")]),
            )
            .map(|text| (text, ["東京", "大阪"].as_slice()));
        let mismatches: Vec<_> = cases
            .into_iter()
            .map(|(text, expected)| (text.to_owned(), expected))
            .chain(symbols)
            .filter_map(|(text, expected)| {
                let actual = surfaces("resources/lindera.yml", &text);
                (actual != expected).then(|| format!("{text}: {actual:?}, not {expected:?}"))
            })
            .collect();
        assert!(mismatches.is_empty(), "{mismatches:#?}");
    }

    #[test]
    fn a_token_has_no_dependency_without_the_filter() {
        let tokens = tokens("test/config/ipadic.yml", "彼は赤い花を見た。");
        assert_eq!(tokens.len(), 8);
        assert!(tokens.iter().all(|token| token.dependency.is_none()));
    }

    #[cfg(feature = "embed-unidic")]
    #[test]
    fn it_removes_particles_auxiliary_verbs_and_punctuation_with_the_unidic_config() {
        // は and も are 助詞,係助詞; です is 助動詞; 。 is 補助記号,句点.
        assert_eq!(
            surfaces(
                "resources/lindera-unidic.yml",
                "Ｌｉｎｄｅｒａは形態素解析ｴﾝｼﾞﾝです。ユーザー辞書も利用可能です。"
            ),
            [
                "Lindera",
                "形態",
                "素",
                "解析",
                "エンジン",
                "ユーザ",
                "辞書",
                "利用",
                "可能"
            ]
        );
    }

    #[cfg(feature = "embed-jumandic")]
    #[test]
    fn it_removes_particles_conjunctions_and_symbols_with_the_jumandic_config() {
        // しかし is 接続詞; 、, 「, 」 and 。 are 特殊; は and の are particles. です is 判定詞,
        // which conjugates and is not among the stop tags.
        assert_eq!(
            surfaces(
                "resources/lindera-jumandic.yml",
                "しかし、「東京」は日本の首都です。"
            ),
            ["東京", "日本", "首都", "です"]
        );
    }

    #[cfg(feature = "embed-dependency-ipadic")]
    #[test]
    fn a_token_has_the_dependency_that_the_filter_writes() {
        let dependencies: Vec<_> =
            tokens("test/config/dependency-ipadic.yml", "彼は赤い花を見た。")
                .into_iter()
                .map(|token| {
                    let dependency = token.dependency.expect("a dependency");
                    assert_eq!(dependency.sentence, 0);
                    (
                        token.surface,
                        dependency.bunsetsu,
                        dependency.head,
                        dependency.role,
                    )
                })
                .collect();
        let expected = [
            ("彼", 0, Some(3), "head"),
            ("は", 0, Some(3), "function"),
            ("赤い", 1, Some(2), "head_function"),
            ("花", 2, Some(3), "head"),
            ("を", 2, Some(3), "function"),
            ("見", 3, None, "head"),
            ("た", 3, None, "function"),
            ("。", 3, None, "other"),
        ]
        .map(|(surface, bunsetsu, head, role)| {
            (surface.to_owned(), bunsetsu, head, role.to_owned())
        });
        assert_eq!(dependencies, expected);
    }
}
