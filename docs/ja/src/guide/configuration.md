# 設定

`lindera_tokenize` を使うには、辞書と、その辞書を指定した Lindera の設定ファイルが必要です。

## 辞書のダウンロード

拡張と同じバージョンの [Lindera のリリース](https://github.com/lindera/lindera/releases)から辞書をダウンロードして展開します。IPADIC の例を示します。

```sh
curl -fsSL -O https://github.com/lindera/lindera/releases/download/v7.5.0/lindera-ipadic-7.5.0.zip
unzip lindera-ipadic-7.5.0.zip
```

Windows の PowerShell では、次のようにします。

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera/releases/download/v7.5.0/lindera-ipadic-7.5.0.zip
tar -xf lindera-ipadic-7.5.0.zip
```

展開すると、ディレクトリ `lindera-ipadic` ができます。リリースには次の辞書があり、ファイル名はどれも `<名前>-7.5.0.zip` です。

| 名前 | 言語 | 辞書 | zip の大きさ | 展開後の大きさ |
| --- | --- | --- | --- | --- |
| `lindera-ipadic` | 日本語 | IPADIC | 11 MB | 48 MB |
| `lindera-ipadic-neologd` | 日本語 | IPADIC NEologd（新語と固有名詞が多い） | 142 MB | 737 MB |
| `lindera-unidic` | 日本語 | UniDic | 46 MB | 199 MB |
| `lindera-unidic-cwj` | 日本語 | 書き言葉用の UniDic | 744 MB | 1305 MB |
| `lindera-unidic-csj` | 日本語 | 話し言葉用の UniDic | 758 MB | 1327 MB |
| `lindera-jumandic` | 日本語 | JUMAN | 22 MB | 131 MB |
| `lindera-sudachidict` | 日本語 | SudachiDict | 131 MB | 592 MB |
| `lindera-ko-dic` | 韓国語 | ko-dic | 20 MB | 86 MB |
| `lindera-cc-cedict` | 中国語 | CC-CEDICT | 7 MB | 23 MB |
| `lindera-jieba` | 中国語 | Jieba | 15 MB | 51 MB |

単語の区切り方と、単語ごとの詳細の内容は、辞書によって違います。それぞれの説明は [Lindera のドキュメント](https://lindera.github.io/lindera/ja/concepts/dictionaries.html)にあります。

## 設定ファイルの作成

設定ファイルは、辞書のディレクトリを指定した YAML ファイルです。名前は `lindera.yml` などとします。

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"
```

ファイルの中の相対パスは、DuckDB のプロセスの作業ディレクトリから解決されます。設定ファイルのあるディレクトリからではありません。

設定できるキーの一覧は [Lindera のドキュメント](https://lindera.github.io/lindera/ja/lindera-analysis/configuration.html)にあります。以下では、検索の結果に大きく影響するものを説明します。

### 複合語の分割

`mode: "decompose"` にすると、長い複合語が構成要素に分かれます。「空港」で「関西国際空港」を検索できるようになります。

| `mode` | 「関西国際空港で買った」のトークン |
| --- | --- |
| `"normal"` | 関西国際空港 で 買っ た |
| `"decompose"` | 関西 国際 空港 で 買っ た |

### トークンのフィルター

文字フィルターは分かち書きの前のテキストを変え、トークンフィルターは分かち書きの後のトークンを変えたり、まとめたり、除いたりします。次のファイルは、文字を正規化し、単語を基本形に変え、助詞と助動詞と句読点を除きます。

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

| 設定 | 「彼はｶﾒﾗを買った。」のトークン |
| --- | --- |
| フィルターなし | 彼 は ｶﾒﾗ を 買っ た 。 |
| フィルターあり | 彼 カメラ 買う |

タグには、品詞の細分類まですべて書きます。IPADIC では、`助詞` とだけ書いても何も除かれません。

除いたトークンの場所は、`fts` の索引に残りません。フレーズ検索を使う前に、[単語の位置とフレーズ検索](full_text_search.md#単語の位置とフレーズ検索)を読んでください。

フィルターは、ファイルに書いた順に動きます。[フィルターの一覧](https://lindera.github.io/lindera/ja/lindera-analysis/filters.html)は Lindera のドキュメントにあります。

リポジトリの [`resources/`](https://github.com/lindera/lindera-duckdb/tree/main/resources) に、いくつかの辞書について、より長い例があります。例のファイルは、[拡張に組み込んだ辞書](embedded_dictionaries.md)を指定しています。ダウンロードした辞書で使うときは、`dictionary:` の行を辞書のディレクトリに変えてください。

### 数の変換

`japanese_number` は漢数字を算用数字に変えます。これで、「35本」の検索で「三十五本」が見つかり、その逆も見つかります。このフィルターが変えるのは全体が数のトークンだけで、IPADIC は「三十五」を「三」「十」「五」に分けます。そこで、先に `japanese_compound_word` で数の文字をまとめます。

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

`japanese_compound_word` のタグには、「本」や「年」のような助数詞の品詞 `名詞,接尾,助数詞` を入れません。助数詞とまとめた「三十五本」は全体が数ではないので、変換されずに残ります。`resources/lindera.yml` も、この方法で数を変換します。

| テキスト | トークン |
| --- | --- |
| 三十五本 | 35 本 |
| 35本 | 35 本 |
| 二千二十六年 | 2026 年 |
| 一万円 | 10000 円 |
| 百二十三 | 123 |

変換で意味が変わる語もあります。

| テキスト | トークン |
| --- | --- |
| 二三日（2、3 日） | 23 日 |
| 数の付かない「万円」 | 10000 円 |
| 「十分」だけ | 10 分 |

「十分な説明」のように文の中にある「十分」は「十分」のまま残るので、「十分」だけの検索語では見つかりません。

IPADIC には、月の名前の「三月」「十二月」や「一つ」のように、漢数字を含んでいても数の品詞ではない語があります。これらは変換されずに残る一方、「3月」「12月」「1つ」は「3 月」「12 月」「1 つ」になります。そのため、「3月」で検索しても「三月」は見つからず、その逆も見つかりません。

`fts` の索引に数字が残るのは、[全文検索](full_text_search.md#索引の作成)のように、数字を取り除かないパターンを `ignore` に指定したときだけです。

### 大文字と小文字、記号の扱い

`resources/lindera.yml` は、英字を小文字に変え、ASCII の記号と、それに続く句読点や括弧を除きます。これで、`lindera` で「Lindera」が見つかり、句読点だけが同じ文書は見つからなくなります。

| テキスト | トークン |
| --- | --- |
| Linderaを使う | lindera 使う |
| 東京，大阪 | 東京 大阪 |
| 本当！？ | 本当 |
| 面白い（笑）。 | 面白い 笑 |
| 3.5本 | 3 5 本 |

IPADIC は ASCII の記号に「検索」のような単語と同じ品詞を付けるので、`japanese_stop_tags` では記号だけを除けません。「，」や「？」のように、`unicode_normalize` が ASCII に変える全角の記号も同じです。自分の設定ファイルで同じことをするには、[`resources/lindera.yml`](https://github.com/lindera/lindera-duckdb/blob/main/resources/lindera.yml) の最後の 3 つのフィルターを写します。`lowercase` と、記号のトークンを空にする `mapping` と、空のトークンを除く `length` です。

この扱いには限界があります。

- 記号だけが違う名前は同じになります。「C++」も「C#」も c になります。区別するには、`mapping` から `+` と `#` を外し、名前を[ユーザー辞書](#ユーザー辞書)に登録して、索引をトークンの記号を取り除かない `ignore = '\s+'` で作ります。
- ユーザー辞書はこれらのフィルターより先に働くので、記号の入った名前は、大文字と小文字の書き方ごとに登録します。「Node.js」だけを登録すると、「Node.js」は nodejs に、「node.js」は node js になり、互いに見つかりません。両方を登録すると、どちらも nodejs になります。「C++」と「c++」も同じです。
- `lowercase` はテキストを分けた後に働きます。IPADIC には「Tシャツ」があり「tシャツ」はないので、「Tシャツ」は tシャツ に、「tシャツ」は t シャツ になり、互いに見つかりません。
- 「€」や「♪」のようなほかの記号は、トークンとして残ります。

7.4.3 までの `resources/lindera.yml` では、大文字と、これらの記号と、助数詞の付いた漢数字がそのまま残りました。このファイルを写して使っているときは、新しいものに替えた後に、トークンの列と索引を作り直してください。索引は、[全文検索](full_text_search.md#索引の作成)にあるコマンドで作ります。作り直しは、これらの変更をまとめて 1 回で済みます。

### ユーザー辞書

`user_dictionary` には、辞書にない単語を書いた CSV ファイルを指定します。1 行に 1 語ずつ、単語、品詞、読みを書きます。

```csv
東京スカイツリー,カスタム名詞,トウキョウスカイツリー
```

```yaml
segmenter:
  mode: "normal"
  dictionary: "/path/to/lindera-ipadic"
  user_dictionary: "/path/to/user.csv"
```

| 設定 | 「東京スカイツリーへ行く」のトークン |
| --- | --- |
| `user_dictionary` なし | 東京 スカイ ツリー へ 行く |
| `user_dictionary` あり | 東京スカイツリー へ 行く |

値には、パスを文字列で直接書きます。ファイルの書式は、Lindera のドキュメントの[ユーザー辞書](https://lindera.github.io/lindera/ja/concepts/user_dictionary.html)にあります。

## 設定ファイルの指定

`LOAD` の後に、設定 `lindera_config_file` でファイルの場所を指定します。

```sql
SET lindera_config_file = '/path/to/lindera.yml';
```

DuckDB を起動する前に、環境変数 `LINDERA_CONFIG_FILE` で指定することもできます。[lindera-sqlite](https://github.com/lindera/lindera-sqlite) と同じ変数です。

```sh
export LINDERA_CONFIG_FILE=/path/to/lindera.yml
```

クエリは、次の順にファイルを探します。

1. 設定 `lindera_config_file`（空でないとき）
2. 環境変数 `LINDERA_CONFIG_FILE`（空でないとき）
3. どちらもなければ、クエリは失敗します

今の設定は `SELECT current_setting('lindera_config_file');` で確かめられ、`RESET lindera_config_file;` で空に戻せます。ここでも、相対パスは DuckDB のプロセスの作業ディレクトリから解決されます。

`SET` は、そのデータベースのすべての接続の設定を変えます。複数の設定を同時に使うときは、`SET SESSION` で接続ごとに設定し、`RESET SESSION` で戻します。

## 変更が反映される時点

拡張は、設定ファイルごとにトークナイザーを 1 回だけ作り、プロセスの中のクエリと接続で共有します。

- 設定ファイルを編集すると、次のクエリが新しいトークナイザーを作ります
- 辞書、ユーザー辞書、モデルのファイルの変更は検知しません。置き換えた後は、DuckDB を再起動するか、設定ファイルを保存し直してください

[全文検索](full_text_search.md)の索引には、作ったときの設定で分かち書きしたトークンが入っています。設定を変えたら、トークンの列と索引を作り直してください。

## 設定ファイルの間違い

Lindera は、知らないキーと、型の違う値の多くを無視して、プロセスの標準エラー出力に警告を書きます。たとえば `token_filters:` を `token_filter:` と書くと、クエリはフィルターなしで実行され、次の警告が出ます。

```text
Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0
```

警告は、`SET` のときではなく、そのファイルを使う最初のクエリで、1 つのプロセスにつき 1 回だけ出ます。DuckDB の CLI では画面に表示されます。アプリケーションでは、標準エラー出力の行き先を確かめてください。

警告が示す箇所は直してください。Lindera 8.0.0 ではエラーになります。直すとトークンが変わることがあるので、その後にトークンの列と索引を作り直します。間違いの[一覧](https://lindera.github.io/lindera/ja/lindera-analysis/configuration.html#設定の書き間違い)は、Lindera のドキュメントにあります。
