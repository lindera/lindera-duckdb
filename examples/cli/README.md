# Search with a downloaded dictionary

This example tokenizes text and searches it with DuckDB's `fts` extension in the DuckDB CLI, with IPADIC downloaded from the [Lindera releases](https://github.com/lindera/lindera/releases). It needs the DuckDB CLI v2.0.1 and an extension built with `make build`, as [Build](https://lindera.github.io/lindera-duckdb/development/build.html) says.

| File | Contents |
| --- | --- |
| [`lindera.yml`](lindera.yml) | The Lindera configuration file, which names the directory of the dictionary, with the filters of [`resources/lindera.yml`](../../resources/lindera.yml) |
| [`search.sql`](search.sql) | Loads the extension, points it at `lindera.yml`, tokenizes a text, and searches the documents of [`documents.tsv`](../../resources/shared/documents.tsv) |

## Run

From the root of the repository, download the dictionary into the directory of the example, and run `search.sql` there:

```sh
cd examples/cli
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.5.0/lindera-ipadic-7.5.0.zip
unzip lindera-ipadic-7.5.0.zip
duckdb -unsigned -f search.sql
```

In PowerShell on Windows, call `curl.exe` and unpack the archive with `tar`, as [Configuration](https://lindera.github.io/lindera-duckdb/guide/configuration.html#get-a-dictionary) says:

```powershell
cd examples/cli
curl.exe -fsSL -O https://github.com/lindera/lindera/releases/download/v7.5.0/lindera-ipadic-7.5.0.zip
tar -xf lindera-ipadic-7.5.0.zip
duckdb -unsigned -f search.sql
```

`-unsigned` lets DuckDB load an extension that is built locally. `INSTALL fts` downloads the extension `fts` the first time.

The first table has the tokens of `鉛筆を三十五本買った。`, and the second the documents that have any of the words of each of three queries, the best match first:

```text
┌─────────┬─────────┐
│ surface │   pos   │
│ varchar │ varchar │
├─────────┼─────────┤
│ 鉛筆    │ 名詞    │
│ 35      │ 名詞    │
│ 本      │ 名詞    │
│ 買っ    │ 動詞    │
└─────────┴─────────┘
┌───────────┬───────┬────────────────────────────────────────┬────────────────────┐
│   query   │  id   │                  text                  │       score        │
│  varchar  │ int32 │                varchar                 │       double       │
├───────────┼───────┼────────────────────────────────────────┼────────────────────┤
│ 東京 限定 │     2 │ 東京国際空港で限定のお土産を買った。   │ 1.0024136967582051 │
│ 東京 限定 │     1 │ 関西国際空港限定トートバッグを買った。 │ 0.6614419764400211 │
│ 東京 限定 │     3 │ 関西の空港から東京へ飛んだ。           │ 0.6614419764400211 │
│ 35本      │     5 │ 鉛筆を三十五本買った。                 │ 1.3228839528800422 │
│ 35本      │     6 │ 鉛筆を35本買った。                     │ 1.3228839528800422 │
│ lindera   │     7 │ Linderaを使う。                        │ 1.1143463314182396 │
└───────────┴───────┴────────────────────────────────────────┴────────────────────┘
```

The filters of `lindera.yml` write the numbers in Arabic numerals and lower the case, so `35本` finds `三十五本`, and `lindera` finds `Lindera`. [Configuration](https://lindera.github.io/lindera-duckdb/guide/configuration.html#filter-the-tokens) says what each filter does.

[lindera-sqlite](https://github.com/lindera/lindera-sqlite) and [lindera-tantivy](https://github.com/lindera/lindera-tantivy) test the same configuration with the same documents.

## Change it

- The extension is in another directory: change the path in `LOAD`. The file has to keep the name `lindera.duckdb_extension`, from which DuckDB takes the name of the extension
- Another dictionary: download it from the same release, and change `dictionary:` in `lindera.yml` to its directory. `details[1]` is the part of speech in IPADIC, and the fields differ in other dictionaries, so take the token filters from the configuration of that dictionary in [`resources/`](../../resources)
- Another working directory: write absolute paths in `LOAD`, in `SET lindera_config_file`, in `read_csv` and in `lindera.yml`. DuckDB and the extension resolve relative ones against the working directory
