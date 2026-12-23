//! Searches a few sentences in Japanese for the words of a query, with DuckDB, Lindera and a
//! dictionary in the binary of the application.
//!
//! ```sh
//! cargo run -- 東京の空港
//! ```

use duckdb::Connection;
use lindera::analysis::tokenizer::Tokenizer;
use lindera::dictionary::load_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let query = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "東京の空港".to_owned());

    // Every database that the application opens from here on has lindera_tokenize.
    let dictionary = load_dictionary("embedded://ipadic")?;
    let tokenizer = Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None));
    lindera_duckdb::register_extension_with_tokenizer(tokenizer)?;

    let connection = Connection::open_in_memory()?;
    connection.execute_batch(
        "CREATE TABLE docs AS
         SELECT id, body, [t.surface FOR t IN lindera_tokenize(body)] AS words
         FROM (VALUES
           (1, '関西国際空港限定トートバッグを買った。'),
           (2, '東京国際空港で限定のお土産を買った。'),
           (3, '関西の空港から東京へ飛んだ。'),
           (4, '大阪で全文検索の実験をした。')
         ) AS v(id, body);",
    )?;

    // The sentences with the most words of the query come first. Particles are not searched for.
    let mut statement = connection.prepare(
        "WITH query AS (
           SELECT [t.surface FOR t IN lindera_tokenize(?) IF t.details[1] <> '助詞'] AS words
         )
         SELECT id, body, len(list_intersect(docs.words, query.words)) AS found
         FROM docs, query
         WHERE found > 0
         ORDER BY found DESC, id",
    )?;
    let mut rows = statement.query([&query])?;
    while let Some(row) = rows.next()? {
        let (id, body, found): (i32, String, i64) = (row.get(0)?, row.get(1)?, row.get(2)?);
        println!("{id}\t{found}\t{body}");
    }
    Ok(())
}
