# Embedded Dictionaries

The extension is distributed without a dictionary. An extension that you build yourself can have one inside, so that nothing is downloaded where it is used.

## Build the extension

[Build](../development/build.md) lists the tools that the build needs. Name the dictionaries in `FEATURES`:

```sh
git clone --recurse-submodules https://github.com/lindera/lindera-duckdb.git
cd lindera-duckdb
make build FEATURES=embed-ipadic
```

The extension is written to `build/release/lindera.duckdb_extension`. Commas separate several features, as in `FEATURES=embed-ipadic,embed-ko-dic`.

| Feature | Embedded dictionaries | Configuration |
| --- | --- | --- |
| `embed-ipadic` | Japanese (IPADIC) | `resources/lindera.yml` |
| `embed-ipadic-neologd` | Japanese (IPADIC NEologd) | None in `resources/` |
| `embed-unidic` | Japanese (UniDic) | `resources/lindera-unidic.yml` |
| `embed-jumandic` | Japanese (JUMAN) | `resources/lindera-jumandic.yml` |
| `embed-ko-dic` | Korean (ko-dic) | `resources/lindera-ko-dic.yml` |
| `embed-cc-cedict` | Chinese (CC-CEDICT) | `resources/lindera-cc-cedict.yml` |
| `embed-jieba` | Chinese (Jieba) | `resources/lindera-jieba.yml` |
| `embed-cjk` | Japanese (IPADIC) + Korean (ko-dic) + Chinese (Jieba) | `resources/lindera.yml` for IPADIC |

## Name the dictionary

The configuration file is needed still. It names an embedded dictionary with `embedded://` in place of a directory:

```yaml
segmenter:
  mode: "normal"
  dictionary: "embedded://ipadic"
```

An extension without the feature fails to load such a file.

## Embed a model

The model of the [dependency analysis](dependency.md) can be embedded too:

| Feature | Model | In the configuration file |
| --- | --- | --- |
| `embed-dependency-ipadic` | For IPADIC | `model: "embedded://ipadic"` |
| `embed-dependency-unidic` | For UniDic | `model: "embedded://unidic"` |
| `embed-dependency-unidic-cwj` | For UniDic for written Japanese | `model: "embedded://unidic-cwj"` |
| `embed-dependency-unidic-csj` | For UniDic for spoken Japanese | `model: "embedded://unidic-csj"` |

These features embed the model only, and not its dictionary.
