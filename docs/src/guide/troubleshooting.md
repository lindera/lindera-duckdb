# Troubleshooting

Find the message, and read what causes it. The names of the files in the messages are examples.

## When the extension is loaded

### The signature is either missing or invalid

```text
IO Error: Extension "./lindera.duckdb_extension" could not be loaded because its signature is either missing or invalid and unsigned extensions are disabled by configuration.
Start the shell with the -unsigned parameter to allow this (e.g. duckdb -unsigned).
```

An extension from a downloaded file, or that you built yourself, has no signature, and DuckDB loads it only when unsigned extensions are allowed. Start the CLI with `duckdb -unsigned`, or set `allow_unsigned_extensions` in the configuration of the connection. It cannot be changed while the database is open. See [Load the extension](installation.md#load-the-extension).

The extension from [Community Extensions](installation.md#install-from-community-extensions) is signed. If `LOAD lindera;` gives this message, an extension that was installed from a file before is still there: replace it with `FORCE INSTALL lindera FROM community;`.

### Failed to download extension

```text
HTTP Error: Failed to download extension "lindera" at URL "http://community-extensions.duckdb.org/v1.5.6/linux_amd64/lindera.duckdb_extension.gz" (HTTP 404)
```

Community Extensions has no extension for that version of DuckDB, or for that platform. The URL names both, `v1.5.6` and `linux_amd64` here. The extension is there for DuckDB v2.0.1, on `linux_amd64`, `linux_arm64`, `osx_amd64`, `osx_arm64`, `windows_amd64`, `windows_arm64`, and `wasm_eh`. The DuckDB of Alpine Linux, `linux_amd64_musl` or `linux_arm64_musl`, is not among them.

If the host of the URL is `extensions.duckdb.org`, `FROM community` is missing: write `INSTALL lindera FROM community;`.

### The file was built specifically for DuckDB version 'v2.0.1'

```text
Invalid Input Error: Failed to load './lindera.duckdb_extension', The file was built specifically for DuckDB version 'v2.0.1' and can only be loaded with that version of DuckDB. (this version of DuckDB is 'v1.5.6')
```

Use DuckDB v2.0.1. The DuckDB inside a client library counts, not that of the CLI: `SELECT version();` shows it.

### The file was built for the platform

```text
Invalid Input Error: Failed to load './arm/lindera.duckdb_extension', The file was built for the platform 'linux_arm64', but we can only load extensions built for platform 'linux_amd64'.
```

The archive is that of another platform. Take the one of the platform that the end of the message names from the [table](installation.md#download-the-extension).

### Cannot open shared object file

```text
IO Error: Extension "lindera.duckdb_extension" could not be loaded: lindera.duckdb_extension: cannot open shared object file: No such file or directory
```

On Linux, a path without a directory is not looked up in the working directory. Write `LOAD './lindera.duckdb_extension';`.

### The file did not contain function

```text
IO Error: File "./renamed.duckdb_extension" did not contain function "renamed_init_c_api_v2".
```

The file was renamed. DuckDB takes the name of the extension from the name of the file, which has to be `lindera.duckdb_extension`.

## When a query runs

### The function lindera_tokenize does not exist

```text
Catalog Error: Scalar Function with name lindera_tokenize does not exist!
```

The extension is not loaded in this session. Run `LOAD` again after each start of DuckDB.

### No configuration file

```text
Invalid Input Error: lindera: no configuration file; run SET lindera_config_file = '<path>' or set LINDERA_CONFIG_FILE
```

Neither the setting nor the environment variable names a file. See [Name the configuration file](configuration.md#name-the-configuration-file).

### Cannot read the configuration file

```text
Invalid Input Error: lindera: cannot read the configuration file missing.yml: No such file or directory (os error 2)
```

There is no file at that path. A relative path is resolved against the working directory of the DuckDB process: write an absolute path.

### The dictionary path does not exist

```text
Invalid Input Error: lindera: cannot make a tokenizer from lindera.yml: LinderaError(kind=Parse, source=failed to build tokenizer: LinderaError(kind=Io, source=Dictionary path does not exist: nowhere/lindera-ipadic))
```

The line `dictionary:` of the configuration file names a directory that is not there. This path too is resolved against the working directory of the DuckDB process, and not against the directory of the configuration file.

### This build does not embed ipadic

```text
Invalid Input Error: lindera: cannot make a tokenizer from lindera.yml: LinderaError(kind=Parse, source=failed to build tokenizer: LinderaError(kind=Dictionary, source=embedded://ipadic: this build does not embed ipadic, which the feature embed-ipadic embeds, and this build embeds no dictionary; load a built dictionary from its directory instead, such as one of a release))
```

The configuration file names an embedded dictionary, as those in `resources/` do, and the extension has none. Change `dictionary:` to the directory of a [downloaded dictionary](configuration.md#get-a-dictionary), or [embed the dictionary](embedded_dictionaries.md).

The model of the dependency analysis has a message of its own, `the model for ipadic is not embedded in this build`: name the file of a [downloaded model](dependency.md#get-a-model).

### Failed to parse YAML config file

```text
Invalid Input Error: lindera: cannot make a tokenizer from lindera.yml: LinderaError(kind=Deserialize, source=Failed to parse YAML config file: /path/to/lindera.yml)
```

The file is not valid YAML. Check the quotes and the indentation.

### The model is for another dictionary

```text
Invalid Input Error: lindera: cannot tokenize: LinderaError(kind=Dictionary, source=the model is for the dictionary "ipadic", and the morphemes are of "unidic")
```

Take the [model that belongs to the dictionary](dependency.md#get-a-model).

## When the result is not what you expect

| What happens | Why, and what to do |
| --- | --- |
| A search does not find a document that has the word | The word is a part of a longer token, or has another form there. Look at the tokens of the text and of the query with `lindera_tokenize`, and see [Split compound words](configuration.md#split-compound-words) |
| A search finds nothing after a change of the configuration | The index has the tokens of the old configuration. Make the column and the index again |
| The words of the user dictionary are not used | `user_dictionary` has to be the path as a string. A mapping with `path` and `kind` is ignored without an error |
| A new version of a dictionary is not used | The process keeps the old one. [Restart DuckDB](configuration.md#when-a-change-takes-effect) |
| `RESET lindera_config_file` does not empty the setting | It was set with `SET SESSION`. Use `RESET SESSION lindera_config_file` |

## Report a problem

Open an [issue](https://github.com/lindera/lindera-duckdb/issues) with the version of DuckDB, the platform, the configuration file, the query, and the whole message.
