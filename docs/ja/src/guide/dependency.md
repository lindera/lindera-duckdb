# 係り受け解析

トークンフィルター `japanese_dependency` は、日本語の文のトークンを文節にまとめ、各文節の係り先を求めます。`lindera_tokenize` は、その結果をトークンごとの `dependency` フィールドで返します。

## モデルのダウンロード

フィルターは、辞書ごとに作られたモデルを読みます。IPADIC の例を示します。

```sh
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-dependency-ipadic-7.4.3.zip
unzip lindera-dependency-ipadic-7.4.3.zip
```

Windows の PowerShell では、次のようにします。

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera/releases/download/v7.4.3/lindera-dependency-ipadic-7.4.3.zip
tar -xf lindera-dependency-ipadic-7.4.3.zip
```

| 辞書 | モデル |
| --- | --- |
| `lindera-ipadic` | `lindera-dependency-ipadic` |
| `lindera-unidic` | `lindera-dependency-unidic` |
| `lindera-unidic-cwj` | `lindera-dependency-unidic-cwj` |
| `lindera-unidic-csj` | `lindera-dependency-unidic-csj` |

ほかの辞書のモデルはありません。

## フィルターの追加

辞書が区切ったままのトークンを受け取れるように、トークンフィルターの先頭に書きます。

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"

token_filters:
  - kind: "japanese_dependency"
    args:
      model: "/path/to/lindera-dependency-ipadic/dependency.model"
```

## 結果の読み方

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

この文には 4 つの文節があります。「彼は」と「花を」は「見た。」に係り、「赤い」は「花を」に係ります。

| フィールド | 意味 |
| --- | --- |
| `sentence` | テキストの中での文の番号。0 から数えます |
| `bunsetsu` | 文の中での、トークンの文節の番号。0 から数えます |
| `head` | 係り先の文節の番号。文の最後の文節では NULL |
| `role` | 文節の中でのトークンの役割。`head`（主辞）、`function`（機能語）、`head_function`（両方）、`other`（その他）のいずれか |
| `score` | 文節の係り先を決めた判定のスコア。判定がなかったところは 0 |

## 単語の組の検索

`japanese_dependency` の後にトークンフィルター `japanese_dependency_pair` を書くと、トークンが、単語とその係り先の単語の組に変わります。

```yaml
token_filters:
  - kind: "japanese_dependency"
    args:
      model: "/path/to/lindera-dependency-ipadic/dependency.model"
  - kind: "japanese_dependency_pair"
```

上の文の `surface` は、`彼>見る`、`赤い>花`、`花>見る` になります。この組を索引に入れると、単語を含むだけの文書ではなく、単語どうしの関係を述べた文書を見つけられます。索引を作るときは、`create_fts_index` に `ignore = '\s+'` を指定します。既定のパターンでは、組が `>` で分かれてしまうためです。詳しくは、Lindera のドキュメントの[トークンフィルター](https://lindera.github.io/lindera/ja/lindera-dependency/token_filter.html)を参照してください。

[DuckDB-Wasm](wasm.md) では、モデルをファイルから読めません。[拡張に組み込む](embedded_dictionaries.md#モデルの組み込み)必要があります。
