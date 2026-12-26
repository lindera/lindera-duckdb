# Installation

The extension is one file, `lindera.duckdb_extension`. Download it from a release, and load it into DuckDB v2.0.1.

## Check the version of DuckDB

```sh
duckdb --version
```

It has to print `v2.0.1`. The extension loads into no other version, newer ones included.

## Download the extension

Each [release](https://github.com/lindera/lindera-duckdb/releases) has one archive for each platform:

| Platform | Archive |
| --- | --- |
| Linux, x86_64 | `lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip` |
| Linux, ARM64 | `lindera-duckdb-aarch64-unknown-linux-gnu-v7.4.3.zip` |
| macOS, Intel | `lindera-duckdb-x86_64-apple-darwin-v7.4.3.zip` |
| macOS, Apple silicon | `lindera-duckdb-aarch64-apple-darwin-v7.4.3.zip` |
| Windows, x86_64 | `lindera-duckdb-x86_64-pc-windows-msvc-v7.4.3.zip` |
| Windows, ARM64 | `lindera-duckdb-aarch64-pc-windows-msvc-v7.4.3.zip` |
| DuckDB-Wasm | `lindera-duckdb-wasm_eh-v7.4.3.zip`, see [DuckDB-Wasm](wasm.md) |

For Linux on x86_64:

```sh
curl -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.4.3/lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip
unzip lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip
```

In PowerShell on Windows, call `curl.exe`, as `curl` is another command in Windows PowerShell, and unpack the archive with `tar`, as Windows has no `unzip`:

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.4.3/lindera-duckdb-x86_64-pc-windows-msvc-v7.4.3.zip
tar -xf lindera-duckdb-x86_64-pc-windows-msvc-v7.4.3.zip
```

Do not rename `lindera.duckdb_extension`: DuckDB takes the name of the extension from the name of the file.

## Load the extension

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

`INSTALL` copies the file into the directory of DuckDB for extensions. After that, `LOAD lindera;` is enough, still with unsigned extensions allowed.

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
│ lindera        │ true    │ v7.4.3            │
└────────────────┴─────────┴───────────────────┘
```

The function needs a dictionary before its first query: go on with [Quick Start](quickstart.md) or [Configuration](configuration.md).

## Other ways

- [Build the extension from the source](../development/build.md), for example to [embed a dictionary](embedded_dictionaries.md)
- [Link the extension into a Rust application](rust.md)
