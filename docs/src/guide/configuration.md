# Configuration

`lindera_tokenize` needs two things: a dictionary, and a Lindera configuration file that names it.

## Get a dictionary

Download a dictionary from the [release of Lindera](https://github.com/lindera/lindera/releases) whose version matches the extension, and unpack it. For IPADIC:

```sh
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.5.0/lindera-ipadic-7.5.0.zip
unzip lindera-ipadic-7.5.0.zip
```

In PowerShell on Windows:

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera/releases/download/v7.5.0/lindera-ipadic-7.5.0.zip
tar -xf lindera-ipadic-7.5.0.zip
```

The archive unpacks into the directory `lindera-ipadic`. The release has these dictionaries, each in an archive `<name>-7.5.0.zip`:

| Name | Language | Dictionary | Archive | Unpacked |
| --- | --- | --- | --- | --- |
| `lindera-ipadic` | Japanese | IPADIC | 11 MB | 48 MB |
| `lindera-ipadic-neologd` | Japanese | IPADIC NEologd, with many new words and names | 142 MB | 737 MB |
| `lindera-unidic` | Japanese | UniDic | 46 MB | 199 MB |
| `lindera-unidic-cwj` | Japanese | UniDic for written Japanese | 744 MB | 1305 MB |
| `lindera-unidic-csj` | Japanese | UniDic for spoken Japanese | 758 MB | 1327 MB |
| `lindera-jumandic` | Japanese | JUMAN | 22 MB | 131 MB |
| `lindera-sudachidict` | Japanese | SudachiDict | 131 MB | 592 MB |
| `lindera-ko-dic` | Korean | ko-dic | 20 MB | 86 MB |
| `lindera-cc-cedict` | Chinese | CC-CEDICT | 7 MB | 23 MB |
| `lindera-jieba` | Chinese | Jieba | 15 MB | 51 MB |

The dictionaries split text into words of different lengths, and give different details for each word. The [documentation of Lindera](https://lindera.github.io/lindera/concepts/dictionaries.html) describes them.

## Write the configuration file

A configuration file is a YAML file, for example `lindera.yml`, that names the directory of the dictionary:

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"
```

A relative path in the file is resolved against the working directory of the DuckDB process, not against the directory of the file.

The [documentation of Lindera](https://lindera.github.io/lindera/lindera-analysis/configuration.html) lists every key of the file. The sections below show those that matter most for a search.

### Split compound words

With `mode: "decompose"`, long compound words are split into their parts, so that a search for 空港 finds 関西国際空港:

| `mode` | Tokens of 関西国際空港で買った |
| --- | --- |
| `"normal"` | 関西国際空港 で 買っ た |
| `"decompose"` | 関西 国際 空港 で 買っ た |

### Filter the tokens

Character filters change the text before it is split, and token filters change, merge, or drop the tokens. This file normalizes the characters, turns the words into their base forms, and drops particles, auxiliary verbs, and punctuation:

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"

character_filters:
  - kind: "unicode_normalize"
    args:
      kind: "nfkc"

token_filters:
  - kind: "japanese_base_form"
  - kind: "japanese_stop_tags"
    args:
      tags:
        - "助詞,格助詞,一般"
        - "助詞,格助詞,引用"
        - "助詞,格助詞,連語"
        - "助詞,係助詞"
        - "助詞,副助詞"
        - "助詞,並立助詞"
        - "助詞,接続助詞"
        - "助詞,終助詞"
        - "助詞,副助詞／並立助詞／終助詞"
        - "助詞,連体化"
        - "助詞,副詞化"
        - "助詞,特殊"
        - "助動詞"
        - "記号,一般"
        - "記号,読点"
        - "記号,句点"
        - "記号,空白"
        - "記号,括弧開"
        - "記号,括弧閉"
```

| Configuration | Tokens of 彼はｶﾒﾗを買った。 |
| --- | --- |
| Without the filters | 彼 は ｶﾒﾗ を 買っ た 。 |
| With the filters | 彼 カメラ 買う |

A tag has to name the part of speech with all of its subcategories: `助詞` alone drops no word of IPADIC.

A dropped token leaves no gap in the index of `fts`. Before you search for phrases, see [Word positions and phrase search](full_text_search.md#word-positions-and-phrase-search).

The filters run in the order of the file. The [list of the filters](https://lindera.github.io/lindera/lindera-analysis/filters.html) is in the documentation of Lindera.

[`resources/`](https://github.com/lindera/lindera-duckdb/tree/main/resources) in the repository has a longer example for each of several dictionaries. These files name dictionaries that are [embedded in the extension](embedded_dictionaries.md): with a downloaded one, change the line `dictionary:` to its directory.

### Convert numbers

`japanese_number` writes the numbers in kanji in Arabic numerals, so that a search for 35本 finds 三十五本, and the other way around. It converts a token only when all of it is a number, and IPADIC splits 三十五 into 三, 十, and 五. So join the characters of a number first, with `japanese_compound_word`:

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"

token_filters:
  - kind: "japanese_compound_word"
    args:
      tags:
        - "名詞,数"
      new_tag: "名詞,数"
  - kind: "japanese_number"
    args:
      tags:
        - "名詞,数"
```

Leave `名詞,接尾,助数詞`, the part of speech of the counters such as 本 and 年, out of the tags of `japanese_compound_word`: joined with its counter, 三十五本 is not all a number, and stays as it is. `resources/lindera.yml` converts the numbers this way.

| Text | Tokens |
| --- | --- |
| 三十五本 | 35 本 |
| 35本 | 35 本 |
| 二千二十六年 | 2026 年 |
| 一万円 | 10000 円 |
| 百二十三 | 123 |

The conversion changes the meaning of some words:

| Text | Tokens |
| --- | --- |
| 二三日 (two or three days) | 23 日 |
| 万円, without a number | 10000 円 |
| 十分 alone | 10 分 |

十分 in a sentence, such as 十分な説明, stays 十分, so a query of 十分 alone does not find it.

IPADIC has some words with a number in kanji that are not tagged as numbers, such as the months 三月 and 十二月, and 一つ. They stay as they are, while 3月, 12月, and 1つ become 3 月, 12 月, and 1 つ. So a search for 3月 does not find 三月, and the other way around.

`fts` keeps the digits in its index only with a pattern `ignore` that does not drop them, as [Full-Text Search](full_text_search.md#build-the-index) builds it.

### Ignore case and symbols

`resources/lindera.yml` also lowers the case of the letters, and drops the ASCII symbols and the punctuation beside them, so that `lindera` finds Lindera, and a document is not found by its punctuation alone:

| Text | Tokens |
| --- | --- |
| Linderaを使う | lindera 使う |
| 東京，大阪 | 東京 大阪 |
| 本当！？ | 本当 |
| 面白い（笑）。 | 面白い 笑 |
| 3.5本 | 3 5 本 |

IPADIC gives an ASCII symbol the part of speech of words such as 検索, so `japanese_stop_tags` cannot drop the symbols alone. The same goes for the full-width ones that `unicode_normalize` turns into ASCII, such as ， and ？. To do the same in a file of your own, copy the last three filters of [`resources/lindera.yml`](https://github.com/lindera/lindera-duckdb/blob/main/resources/lindera.yml): `lowercase`, `mapping`, which empties the tokens of the symbols, and `length`, which drops the empty tokens.

These filters have limits:

- Names that differ only in their symbols become the same: C++ and C# both become c. To tell them apart, take `+` and `#` out of `mapping`, add the names to a [user dictionary](#add-words-of-your-own), and build the index with `ignore = '\s+'`, which leaves the symbols in the tokens.
- A user dictionary is matched before these filters, so a name with a symbol needs an entry for each case that the texts have. With Node.js alone in the dictionary, Node.js becomes nodejs, and node.js becomes node js: neither finds the other. With both, both become nodejs. The same goes for C++ and c++.
- `lowercase` runs after the text is split, and IPADIC has Tシャツ but not tシャツ: Tシャツ becomes tシャツ, and tシャツ becomes t シャツ, so neither finds the other.
- Other symbols, such as € and ♪, stay tokens.

Up to 7.4.3, `resources/lindera.yml` kept the case, these symbols, and the numbers in kanji that have a counter. If you use a copy of it, make the column of the tokens and the index again after changing to the new one, with the command in [Full-Text Search](full_text_search.md#build-the-index). Once is enough for all of these changes.

### Add words of your own

`user_dictionary` names a CSV file with words that the dictionary does not have, one word to a line, with its part of speech and its reading:

```csv
東京スカイツリー,カスタム名詞,トウキョウスカイツリー
```

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"
  user_dictionary: "/path/to/user.csv"
```

| Configuration | Tokens of 東京スカイツリーへ行く |
| --- | --- |
| Without `user_dictionary` | 東京 スカイ ツリー へ 行く |
| With `user_dictionary` | 東京スカイツリー へ 行く |

The value is the path itself, as a string. See [User Dictionary](https://lindera.github.io/lindera/concepts/user_dictionary.html) in the documentation of Lindera for the format of the file.

## Name the configuration file

Tell the extension where the file is with the setting `lindera_config_file`, after `LOAD`:

```sql
SET lindera_config_file = '/path/to/lindera.yml';
```

Or name it in the environment variable `LINDERA_CONFIG_FILE` before DuckDB starts, as for [lindera-sqlite](https://github.com/lindera/lindera-sqlite):

```sh
export LINDERA_CONFIG_FILE=/path/to/lindera.yml
```

A query looks in this order:

1. The setting `lindera_config_file`, when it is not empty
2. The environment variable `LINDERA_CONFIG_FILE`, when it is not empty
3. Otherwise, the query fails

`SELECT current_setting('lindera_config_file');` shows the setting, and `RESET lindera_config_file;` empties it. A relative path is resolved against the working directory of the DuckDB process here too.

`SET` changes the setting for every connection to the database. To use different configurations at the same time, set it for one connection with `SET SESSION`, and undo that with `RESET SESSION`.

## When a change takes effect

The extension builds a tokenizer from a configuration file once, and shares it between the queries and the connections of the process:

- After an edit of the configuration file, the next query builds a new tokenizer
- A change of the files of a dictionary, of a user dictionary, or of a model is not noticed. Restart DuckDB after replacing one, or save the configuration file again

An index for a [full-text search](full_text_search.md) holds the tokens of the configuration that it was made with. Make the column and the index again after changing the configuration.

## Mistakes in the file

Lindera ignores a key that it does not know, and most values of the wrong type, and writes a warning to the standard error of the process. With `token_filter:` in place of `token_filters:`, the queries run without the filters, and the warning is:

```text
Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0
```

It comes with the first query that uses the file, and not with `SET`, and only once in a process. The DuckDB CLI shows it. In an application, look where its standard error goes.

Correct what a warning names: Lindera 8.0.0 will fail for it. The correction can change the tokens, so make the column of the tokens and the index again after it. The [list of the mistakes](https://lindera.github.io/lindera/lindera-analysis/configuration.html#mistakes-in-a-configuration) is in the documentation of Lindera.
