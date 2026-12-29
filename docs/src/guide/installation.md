# Installation

There are two ways to install the extension. Both need DuckDB v2.0.1.

- [From Community Extensions](#install-from-community-extensions): two lines of SQL, and the usual way
- [From a downloaded file](#install-from-a-downloaded-file): for a computer without access to the internet, or to stay on one version of the extension

## Check the version of DuckDB

```sh
duckdb --version
```

It has to print `v2.0.1`. The extension loads into no other version, newer ones included.

## Install from Community Extensions

The extension is in the [DuckDB Community Extensions](https://duckdb.org/community_extensions/). Run in DuckDB:

```sql
INSTALL lindera FROM community;
LOAD lindera;
```

`INSTALL` downloads the file for your platform into the directory of DuckDB for extensions, and is needed only once. `LOAD` is needed in every session.

A client library runs the same SQL. In Python:

```python
import duckdb

connection = duckdb.connect()
connection.execute("INSTALL lindera FROM community")
connection.execute("LOAD lindera")
```

If the extension was installed from a file before, `INSTALL` does nothing, and does not say so. Replace that extension with:

```sql
FORCE INSTALL lindera FROM community;
```

## Install from a downloaded file

The extension is one file, `lindera.duckdb_extension`. Download it from a release, and load it into DuckDB.

### Download the extension

Each [release](https://github.com/lindera/lindera-duckdb/releases) has one archive for each platform:

| Platform | Archive |
| --- | --- |
| Linux, x86_64 | `lindera-duckdb-x86_64-unknown-linux-gnu-v7.5.0.zip` |
| Linux, ARM64 | `lindera-duckdb-aarch64-unknown-linux-gnu-v7.5.0.zip` |
| macOS, Intel | `lindera-duckdb-x86_64-apple-darwin-v7.5.0.zip` |
| macOS, Apple silicon | `lindera-duckdb-aarch64-apple-darwin-v7.5.0.zip` |
| Windows, x86_64 | `lindera-duckdb-x86_64-pc-windows-msvc-v7.5.0.zip` |
| Windows, ARM64 | `lindera-duckdb-aarch64-pc-windows-msvc-v7.5.0.zip` |
| DuckDB-Wasm | `lindera-duckdb-wasm_eh-v7.5.0.zip`, see [DuckDB-Wasm](wasm.md) |

For Linux on x86_64:

```sh
curl -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.5.0/lindera-duckdb-x86_64-unknown-linux-gnu-v7.5.0.zip
unzip lindera-duckdb-x86_64-unknown-linux-gnu-v7.5.0.zip
```

In PowerShell on Windows, call `curl.exe`, as `curl` is another command in Windows PowerShell, and unpack the archive with `tar`, as Windows has no `unzip`:

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.5.0/lindera-duckdb-x86_64-pc-windows-msvc-v7.5.0.zip
tar -xf lindera-duckdb-x86_64-pc-windows-msvc-v7.5.0.zip
```

Do not rename `lindera.duckdb_extension`: DuckDB takes the name of the extension from the name of the file.

### Load the extension

The file has no signature of DuckDB, so DuckDB loads it only when unsigned extensions are allowed. That has to be set when DuckDB starts:

```sh
duckdb -unsigned
```

```sql
LOAD './lindera.duckdb_extension';
```

Write the path with a directory, `./` for the working directory: on Linux, DuckDB does not find the file by its name alone.

In a client library, unsigned extensions are an option of the connection. In Python:

```python
import duckdb

connection = duckdb.connect(config={"allow_unsigned_extensions": "true"})
connection.execute("LOAD './lindera.duckdb_extension'")
```

Every session has to load the extension. To load it by its name from any directory, install the file once:

```sql
INSTALL './lindera.duckdb_extension';
```

`INSTALL` copies the file into the directory of DuckDB for extensions. After that, `LOAD lindera;` is enough, still with unsigned extensions allowed. If the extension was installed from Community Extensions before, write `FORCE INSTALL` instead of `INSTALL` to replace it.

## Check the installation

```sql
SELECT extension_name, loaded, extension_version
FROM duckdb_extensions()
WHERE extension_name = 'lindera';
```

```text
┌────────────────┬─────────┬───────────────────┐
│ extension_name │ loaded  │ extension_version │
│    varchar     │ boolean │      varchar      │
├────────────────┼─────────┼───────────────────┤
│ lindera        │ true    │ v7.5.0            │
└────────────────┴─────────┴───────────────────┘
```

The function needs a dictionary before its first query: go on with [Quick Start](quickstart.md) or [Configuration](configuration.md).

## Update

An extension from Community Extensions is updated with:

```sql
UPDATE EXTENSIONS (lindera);
```

For an extension from a file, download the file of the new release, and replace the installed one with it. Unsigned extensions have to be allowed for this too:

```sql
FORCE INSTALL './lindera.duckdb_extension';
```

In both cases, restart DuckDB and run `LOAD lindera;` to use the new version. Then [get the dictionary](configuration.md#get-a-dictionary) of the same version as the extension.

### From 7.4.3 to 7.5.0

Tokenize your texts again, and make the index again, in these cases:

- You keep `byte_start` and `byte_end`, and your configuration file has `character_filters`. Up to 7.4.3, the offsets of a token near the end of the text could be wrong with two or more character filters. After characters that a filter deleted, such as the tags in `<b>東京</b>`, a token started before them, and now starts after them
- You use SudachiDict, which is a newer release, in which some of the words are different
- You use the token filter `lowercase` or `uppercase`, and your texts have letters such as `ǅ`, which are two letters in one character. The filters change them now
- You use a copy of `resources/lindera.yml`, and change to [the new one](configuration.md#ignore-case-and-symbols)

In the other cases, the tokens stay the same.

Make the index with the command in [Full-Text Search](full_text_search.md#build-the-index), and not with the one in the README of 7.4.3, which had neither `ignore` nor `strip_accents`. Without `ignore`, `fts` drops the digits that the new `resources/lindera.yml` writes: a search for all of the words of 三十五本 also finds 二本.

A mistake in the configuration file, which 7.4.3 ignored without a word, now gives [a warning](configuration.md#mistakes-in-the-file).

## Uninstall

DuckDB has no command to uninstall an extension: delete the installed files. This query shows where they are:

```sql
SELECT install_path
FROM duckdb_extensions()
WHERE extension_name = 'lindera';
```

Quit DuckDB, and delete that file and `lindera.duckdb_extension.info` in the same directory. On Linux on x86_64:

```sh
rm ~/.duckdb/extensions/v2.0.1/linux_amd64/lindera.duckdb_extension
rm ~/.duckdb/extensions/v2.0.1/linux_amd64/lindera.duckdb_extension.info
```

The dictionary and the configuration file are not in that directory. If you do not need them, delete them where you put them.

## Other ways

- [Build the extension from the source](../development/build.md), for example to [embed a dictionary](embedded_dictionaries.md)
- [Link the extension into a Rust application](rust.md)
