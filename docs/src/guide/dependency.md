# Dependency Analysis

The token filter `japanese_dependency` groups the tokens of a Japanese sentence into phrases, the bunsetsu, and finds the bunsetsu that each of them depends on. `lindera_tokenize` returns the result in the field `dependency` of each token.

## Get a model

The filter reads a model, which is made for one dictionary. For IPADIC:

```sh
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-dependency-ipadic-7.4.3.zip
unzip lindera-dependency-ipadic-7.4.3.zip
```

In PowerShell on Windows:

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-dependency-ipadic-7.4.3.zip
tar -xf lindera-dependency-ipadic-7.4.3.zip
```

| Dictionary | Model |
| --- | --- |
| `lindera-ipadic` | `lindera-dependency-ipadic` |
| `lindera-unidic` | `lindera-dependency-unidic` |
| `lindera-unidic-cwj` | `lindera-dependency-unidic-cwj` |
| `lindera-unidic-csj` | `lindera-dependency-unidic-csj` |

The other dictionaries have no model.

## Add the filter

Put the filter first among the token filters, so that it gets the tokens as the dictionary splits them:

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"

token_filters:
  - kind: "japanese_dependency"
    args:
      model: "/path/to/lindera-dependency-ipadic/dependency.model"
```

## Read the result

```sql
SELECT t.surface, t.dependency.bunsetsu, t.dependency.head, t.dependency.role
FROM (SELECT unnest(lindera_tokenize('彼は赤い花を見た。')) AS t);
```

```text
┌─────────┬──────────┬────────┬───────────────┐
│ surface │ bunsetsu │  head  │     role      │
│ varchar │  uint32  │ uint32 │    varchar    │
├─────────┼──────────┼────────┼───────────────┤
│ 彼      │        0 │      3 │ head          │
│ は      │        0 │      3 │ function      │
│ 赤い    │        1 │      2 │ head_function │
│ 花      │        2 │      3 │ head          │
│ を      │        2 │      3 │ function      │
│ 見      │        3 │   NULL │ head          │
│ た      │        3 │   NULL │ function      │
│ 。      │        3 │   NULL │ other         │
└─────────┴──────────┴────────┴───────────────┘
```

The sentence has four bunsetsu: 彼は and 花を depend on 見た。, and 赤い depends on 花を.

| Field | Meaning |
| --- | --- |
| `sentence` | The number of the sentence in the text, from 0 |
| `bunsetsu` | The number of the bunsetsu of the token in its sentence, from 0 |
| `head` | The number of the bunsetsu that it depends on; NULL for the last bunsetsu of a sentence |
| `role` | What the token is in its bunsetsu: `head`, `function`, `head_function` (both), or `other` |
| `score` | The score of the decision that attached the bunsetsu to its head; 0 where nothing was decided |

## Search for pairs of words

The token filter `japanese_dependency_pair`, after `japanese_dependency`, turns the tokens into pairs of a word and the word that it depends on:

```yaml
token_filters:
  - kind: "japanese_dependency"
    args:
      model: "/path/to/lindera-dependency-ipadic/dependency.model"
  - kind: "japanese_dependency_pair"
```

The surfaces for the sentence above are then `彼>見る`, `赤い>花`, and `花>見る`. An index of such pairs finds the documents that state a relation, and not only its words. Build it with `ignore = '\s+'` in `create_fts_index`, as the default pattern splits the pairs at `>`. See [Token Filter](https://lindera.github.io/lindera/lindera-dependency/token_filter.html) in the documentation of Lindera.

In [DuckDB-Wasm](wasm.md), the model cannot be read from a file. It has to be [embedded in the extension](embedded_dictionaries.md#embed-a-model).
