//! The extension in the process of an application, with a configuration file, as DuckDB loads it.
//!
//! `make e2e` downloads the dictionary, and names a configuration file for it in
//! `LINDERA_TEST_CONFIG_FILE`.

use std::error::Error;
use std::path::Path;

use duckdb::Connection;

fn surfaces(connection: &Connection) -> duckdb::Result<String> {
    connection.query_row(
        "SELECT array_to_string([t.surface FOR t IN lindera_tokenize('東京都に住む')], '/')",
        [],
        |row| row.get(0),
    )
}

#[test]
fn an_application_registers_the_extension() -> Result<(), Box<dyn Error>> {
    // The paths of the configuration file are relative to the repository.
    std::env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let config = std::env::var("LINDERA_TEST_CONFIG_FILE")
        .expect("LINDERA_TEST_CONFIG_FILE names a configuration file, as make e2e sets it");
    // SAFETY: this is the only test of the process, and no other thread runs yet.
    unsafe { std::env::remove_var("LINDERA_CONFIG_FILE") };

    lindera_duckdb::register_extension()?;
    let connection = Connection::open_in_memory()?;
    let error = surfaces(&connection).expect_err("no file is named");
    assert!(
        error.to_string().contains("lindera: no configuration file"),
        "{error}"
    );

    connection.execute_batch(&format!("SET lindera_config_file = '{config}'"))?;
    assert_eq!(surfaces(&connection)?, "東京/都/に/住む");
    Ok(())
}
