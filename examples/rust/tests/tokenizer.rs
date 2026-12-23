//! The extension in the process of an application, with a tokenizer that the application makes.
//!
//! A registration is one of the whole process, so each file of tests, which is a process of its
//! own, makes one kind of registration, in one test.

use std::error::Error;
use std::path::PathBuf;

use duckdb::Connection;
use lindera::analysis::tokenizer::Tokenizer;
use lindera::dictionary::load_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

fn tokenizer(mode: Mode) -> Result<Tokenizer, Box<dyn Error>> {
    let dictionary = load_dictionary("embedded://ipadic")?;
    Ok(Tokenizer::new(Segmenter::new(mode, dictionary, None)))
}

fn surfaces(connection: &Connection) -> duckdb::Result<String> {
    connection.query_row(
        "SELECT array_to_string([t.surface FOR t IN lindera_tokenize('関西国際空港')], '/')",
        [],
        |row| row.get(0),
    )
}

#[test]
fn an_application_registers_its_tokenizer() -> Result<(), Box<dyn Error>> {
    // The tokenizer of the application is used without a look at this variable, which names no file.
    // SAFETY: this is the only test of the process, and no other thread runs yet.
    unsafe { std::env::set_var("LINDERA_CONFIG_FILE", "/no/such/lindera.yml") };

    let before = Connection::open_in_memory()?;
    lindera_duckdb::register_extension_with_tokenizer(tokenizer(Mode::Normal)?)?;

    let connection = Connection::open_in_memory()?;
    assert_eq!(surfaces(&connection)?, "関西国際空港");
    let error = surfaces(&before).expect_err("a database opened before has no function");
    assert!(
        error
            .to_string()
            .contains("lindera_tokenize does not exist"),
        "{error}"
    );

    // The extension is in the binary, so LOAD looks for no file.
    connection.execute_batch("LOAD lindera")?;

    // The setting wins over the tokenizer of the application, until it is empty again.
    let config = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("decompose.yml");
    std::fs::write(
        &config,
        "segmenter:
  mode:
    decompose:
      kanji_penalty_length_threshold: 2
      kanji_penalty_length_penalty: 3000
      other_penalty_length_threshold: 7
      other_penalty_length_penalty: 1700
  dictionary: \"embedded://ipadic\"
",
    )?;
    let path = config.display().to_string().replace('\'', "''");
    connection.execute_batch(&format!("SET lindera_config_file = '{path}'"))?;
    assert_eq!(surfaces(&connection)?, "関西/国際/空港");
    connection.execute_batch("RESET lindera_config_file")?;
    assert_eq!(surfaces(&connection)?, "関西国際空港");

    // A second call takes the place of the tokenizer.
    let decompose = Mode::Decompose(Default::default());
    lindera_duckdb::register_extension_with_tokenizer(tokenizer(decompose)?)?;
    assert_eq!(surfaces(&connection)?, "関西/国際/空港");

    // Without a tokenizer of the application, the variable names the configuration file again.
    lindera_duckdb::register_extension()?;
    let error = surfaces(&connection).expect_err("the variable names no file");
    assert!(
        error.to_string().contains("/no/such/lindera.yml"),
        "{error}"
    );
    Ok(())
}
