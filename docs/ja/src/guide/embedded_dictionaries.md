# 辞書の組み込み

配布している拡張には辞書が入っていません。自分でビルドする拡張には辞書を組み込めるので、使う場所でのダウンロードが要らなくなります。

## 拡張のビルド

必要なツールは[ビルド](../development/build.md)にあります。組み込む辞書を `FEATURES` で指定します。

```sh
git clone --recurse-submodules https://github.com/lindera/lindera-duckdb.git
cd lindera-duckdb
make build FEATURES=embed-ipadic
```

拡張は `build/release/lindera.duckdb_extension` にできます。複数の feature は、`FEATURES=embed-ipadic,embed-ko-dic` のようにコンマで区切ります。

| feature | 組み込む辞書 | 設定ファイル |
| --- | --- | --- |
| `embed-ipadic` | 日本語（IPADIC） | `resources/lindera.yml` |
| `embed-ipadic-neologd` | 日本語（IPADIC NEologd） | `resources/` にはありません |
| `embed-unidic` | 日本語（UniDic） | `resources/lindera-unidic.yml` |
| `embed-jumandic` | 日本語（JUMAN） | `resources/lindera-jumandic.yml` |
| `embed-ko-dic` | 韓国語（ko-dic） | `resources/lindera-ko-dic.yml` |
| `embed-cc-cedict` | 中国語（CC-CEDICT） | `resources/lindera-cc-cedict.yml` |
| `embed-jieba` | 中国語（Jieba） | `resources/lindera-jieba.yml` |
| `embed-cjk` | 日本語（IPADIC）、韓国語（ko-dic）、中国語（Jieba） | IPADIC は `resources/lindera.yml` |

## 辞書の指定

辞書を組み込んでも、設定ファイルは必要です。ディレクトリの代わりに `embedded://` で辞書を指定します。

```yaml
segmenter:
  mode: "normal"
  dictionary: "embedded://ipadic"
```

その feature を付けずにビルドした拡張では、このファイルを読むクエリは失敗します。

## モデルの組み込み

[係り受け解析](dependency.md)のモデルも組み込めます。

| feature | モデル | 設定ファイルでの書き方 |
| --- | --- | --- |
| `embed-dependency-ipadic` | IPADIC 用 | `model: "embedded://ipadic"` |
| `embed-dependency-unidic` | UniDic 用 | `model: "embedded://unidic"` |
| `embed-dependency-unidic-cwj` | 書き言葉用の UniDic 用 | `model: "embedded://unidic-cwj"` |
| `embed-dependency-unidic-csj` | 話し言葉用の UniDic 用 | `model: "embedded://unidic-csj"` |

これらの feature が組み込むのはモデルだけで、辞書は入りません。
