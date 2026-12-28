# lindera-duckdb

[日本語](https://lindera.github.io/lindera-duckdb/ja/)

lindera-duckdb is a DuckDB extension that tokenizes text with [Lindera](https://github.com/lindera/lindera), a morphological analyzer for Japanese, Korean, and Chinese. The extension is named `lindera`, and adds one function to SQL, `lindera_tokenize`:

```sql
SELECT t.surface, t.details[1] AS pos
FROM (SELECT unnest(lindera_tokenize('東京に行く')) AS t);
```

```text
┌─────────┬─────────┐
│ surface │   pos   │
│ varchar │ varchar │
├─────────┼─────────┤
│ 東京    │ 名詞    │
│ に      │ 助詞    │
│ 行く    │ 動詞    │
└─────────┴─────────┘
```

## What it is for

DuckDB's [`fts` extension](https://duckdb.org/docs/stable/core_extensions/full_text_search) ranks documents with BM25, but it accepts only its two built-in tokenizers, which split text on whitespace and punctuation, or split kanji and kana into single characters. Japanese and Chinese text has no spaces between words, and Korean text joins particles to words, so `fts` alone does not find their words. With lindera-duckdb, `fts` indexes the tokens that Lindera finds. See [Full-Text Search](guide/full_text_search.md).

The function also gives the part of speech and the other details of each token, and the [dependencies](guide/dependency.md) between the phrases of a Japanese sentence.

## What it runs on

| | Supported |
| --- | --- |
| DuckDB | v2.0.1 only. An extension of this kind loads only into the version that it is built for |
| Platforms | Linux, macOS, and Windows, each on x86_64 and on ARM64, and [DuckDB-Wasm](guide/wasm.md) |
| Dictionaries | IPADIC, IPADIC NEologd, UniDic, JUMAN, and SudachiDict for Japanese, ko-dic for Korean, CC-CEDICT and Jieba for Chinese |

The extension is distributed without a dictionary: you download the one you need, once.

## Where to go

| You want to | Read |
| --- | --- |
| Try the extension | [Quick Start](guide/quickstart.md) |
| Install the extension | [Installation](guide/installation.md) |
| Choose a dictionary, or filter the tokens | [Configuration](guide/configuration.md) |
| Know what the function returns | [The Function lindera_tokenize](guide/function.md) |
| Search text | [Full-Text Search](guide/full_text_search.md) |
| Have a dictionary inside the extension | [Embedded Dictionaries](guide/embedded_dictionaries.md) |
| Use the extension in a program in Rust | [Rust Applications](guide/rust.md) |
| Use the extension in a browser | [DuckDB-Wasm](guide/wasm.md) |
| Know what an error means | [Troubleshooting](guide/troubleshooting.md) |
| Change the extension itself | [Build](development/build.md), the first page of the developer guide |

## License

lindera-duckdb is released under the [MIT License](https://github.com/lindera/lindera-duckdb/blob/main/LICENSE). Each dictionary has a license of its own, which the file `NOTICE.txt` in its archive names.
