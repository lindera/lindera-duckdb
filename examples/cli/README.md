# Search with a downloaded dictionary

This example tokenizes text and searches it with DuckDB's `fts` extension in the DuckDB CLI, with IPADIC downloaded from the [Lindera releases](https://github.com/lindera/lindera/releases). It needs the DuckDB CLI v2.0.1 and an extension built with `make build`, as [Build](https://lindera.github.io/lindera-duckdb/development/build.html) says.

| File | Contents |
| --- | --- |
| [`lindera.yml`](lindera.yml) | The Lindera configuration file, which names the directory of the dictionary |
| [`search.sql`](search.sql) | Loads the extension, points it at `lindera.yml`, tokenizes a text, and searches four documents |

## Run

From the root of the repository, download the dictionary into the directory of the example, and run `search.sql` there:

```sh
cd examples/cli
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-ipadic-7.4.3.zip
unzip lindera-ipadic-7.4.3.zip
duckdb -unsigned -f search.sql
```

In PowerShell on Windows, call `curl.exe` and unpack the archive with `tar`, as [Configuration](https://lindera.github.io/lindera-duckdb/guide/configuration.html#get-a-dictionary) says:

```powershell
cd examples/cli
curl.exe -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-ipadic-7.4.3.zip
tar -xf lindera-ipadic-7.4.3.zip
duckdb -unsigned -f search.sql
```

`-unsigned` lets DuckDB load an extension that is built locally. `INSTALL fts` downloads the extension `fts` the first time.

The first table has the tokens of `東京に行く`, and the second the documents that have any of the words of the query `東京 限定`, the best match first:

```text
┌─────────┬─────────┐
│ surface │   pos   │
│ varchar │ varchar │
├─────────┼─────────┤
│ 東京    │ 名詞    │
│ に      │ 助詞    │
│ 行く    │ 動詞    │
└─────────┴─────────┘
┌───────┬────────────────────────────────────────┬────────────────────┐
│  id   │                  body                  │       score        │
│ int32 │                varchar                 │       double       │
├───────┼────────────────────────────────────────┼────────────────────┤
│     2 │ 東京国際空港で限定のお土産を買った。   │ 0.5435444414148776 │
│     1 │ 関西国際空港限定トートバッグを買った。 │ 0.3373472873660701 │
│     3 │ 関西の空港から東京へ飛んだ。           │ 0.3076541275979074 │
└───────┴────────────────────────────────────────┴────────────────────┘
```

## Change it

- The extension is in another directory: change the path in `LOAD`. The file has to keep the name `lindera.duckdb_extension`, from which DuckDB takes the name of the extension
- Another dictionary: download it from the same release, and change `dictionary:` in `lindera.yml` to its directory. `details[1]` is the part of speech in IPADIC, and the fields differ in other dictionaries
- Another working directory: write absolute paths in `LOAD`, in `SET lindera_config_file` and in `lindera.yml`. DuckDB and the extension resolve relative ones against the working directory
