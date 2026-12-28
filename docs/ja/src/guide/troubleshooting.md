# トラブルシューティング

表示されたメッセージから、原因と対処を探せます。メッセージの中のファイル名は例です。

## 拡張を読み込むとき

### signature is either missing or invalid

```text
IO Error: Extension "./lindera.duckdb_extension" could not be loaded because its signature is either missing or invalid and unsigned extensions are disabled by configuration.
Start the shell with the -unsigned parameter to allow this (e.g. duckdb -unsigned).
```

ダウンロードしたファイルの拡張と、自分でビルドした拡張には署名がないので、署名のない拡張を許可したときだけ読み込めます。CLI は `duckdb -unsigned` で起動し、クライアントライブラリでは接続の設定に `allow_unsigned_extensions` を指定します。データベースを開いた後では変えられません。手順は[拡張の読み込み](installation.md#拡張の読み込み)にあります。

[Community Extensions](installation.md#community-extensions-からのインストール) の拡張には署名があります。`LOAD lindera;` でこのメッセージが出るときは、前にファイルからインストールした拡張が残っています。`FORCE INSTALL lindera FROM community;` で置き換えてください。

### Failed to download extension

```text
HTTP Error: Failed to download extension "lindera" at URL "http://community-extensions.duckdb.org/v1.5.6/linux_amd64/lindera.duckdb_extension.gz" (HTTP 404)
```

その DuckDB のバージョンかプラットフォーム用の拡張が、Community Extensions にありません。どちらも URL に出ていて、この例では `v1.5.6` と `linux_amd64` です。拡張があるのは DuckDB v2.0.1 用で、プラットフォームは `linux_amd64`、`linux_arm64`、`osx_amd64`、`osx_arm64`、`windows_amd64`、`windows_arm64`、`wasm_eh` です。Alpine Linux の DuckDB（`linux_amd64_musl` と `linux_arm64_musl`）用はありません。

URL のホストが `extensions.duckdb.org` のときは、`FROM community` が抜けています。`INSTALL lindera FROM community;` と書いてください。

### The file was built specifically for DuckDB version 'v2.0.1'

```text
Invalid Input Error: Failed to load './lindera.duckdb_extension', The file was built specifically for DuckDB version 'v2.0.1' and can only be loaded with that version of DuckDB. (this version of DuckDB is 'v1.5.6')
```

DuckDB v2.0.1 を使ってください。クライアントライブラリでは、CLI のバージョンではなく、ライブラリに入っている DuckDB のバージョンで決まります。バージョンは `SELECT version();` で分かります。

### The file was built for the platform

```text
Invalid Input Error: Failed to load './arm/lindera.duckdb_extension', The file was built for the platform 'linux_arm64', but we can only load extensions built for platform 'linux_amd64'.
```

別のプラットフォームのファイルです。メッセージの最後に出ているプラットフォームのファイルを、[表](installation.md#拡張のダウンロード)から選び直してください。

### cannot open shared object file

```text
IO Error: Extension "lindera.duckdb_extension" could not be loaded: lindera.duckdb_extension: cannot open shared object file: No such file or directory
```

Linux では、ディレクトリのないパスを書いても、作業ディレクトリの中は探されません。`LOAD './lindera.duckdb_extension';` と書いてください。

### did not contain function

```text
IO Error: File "./renamed.duckdb_extension" did not contain function "renamed_init_c_api_v2".
```

ファイルの名前が変わっています。DuckDB は拡張の名前をファイル名から決めるので、`lindera.duckdb_extension` に戻してください。

## クエリを実行するとき

### Scalar Function with name lindera_tokenize does not exist

```text
Catalog Error: Scalar Function with name lindera_tokenize does not exist!
```

このセッションで拡張を読み込んでいません。`LOAD` は、DuckDB を起動するたびに実行します。

### no configuration file

```text
Invalid Input Error: lindera: no configuration file; run SET lindera_config_file = '<path>' or set LINDERA_CONFIG_FILE
```

設定にも環境変数にもファイルが指定されていません。[設定ファイルの指定](configuration.md#設定ファイルの指定)を参照してください。

### cannot read the configuration file

```text
Invalid Input Error: lindera: cannot read the configuration file missing.yml: No such file or directory (os error 2)
```

そのパスにファイルがありません。相対パスは DuckDB のプロセスの作業ディレクトリから解決されるので、絶対パスで書くと確実です。

### Dictionary path does not exist

```text
Invalid Input Error: lindera: cannot make a tokenizer from lindera.yml: LinderaError(kind=Parse, source=failed to build tokenizer: LinderaError(kind=Io, source=Dictionary path does not exist: nowhere/lindera-ipadic))
```

設定ファイルの `dictionary:` が指すディレクトリがありません。このパスも、設定ファイルのあるディレクトリではなく、DuckDB のプロセスの作業ディレクトリから解決されます。

### this build does not embed ipadic

```text
Invalid Input Error: lindera: cannot make a tokenizer from lindera.yml: LinderaError(kind=Parse, source=failed to build tokenizer: LinderaError(kind=Dictionary, source=embedded://ipadic: this build does not embed ipadic, which the feature embed-ipadic embeds, and this build embeds no dictionary; load a built dictionary from its directory instead, such as one of a release))
```

設定ファイルが組み込みの辞書を指定していますが、拡張には辞書が入っていません。`resources/` の例をそのまま使ったときにも起こります。`dictionary:` を[ダウンロードした辞書](configuration.md#辞書のダウンロード)のディレクトリに変えるか、[辞書を組み込んで](embedded_dictionaries.md)ください。

係り受け解析のモデルでは、`the model for ipadic is not embedded in this build` と表示されます。[ダウンロードしたモデル](dependency.md#モデルのダウンロード)のファイルを指定してください。

### Failed to parse YAML config file

```text
Invalid Input Error: lindera: cannot make a tokenizer from lindera.yml: LinderaError(kind=Deserialize, source=Failed to parse YAML config file: /path/to/lindera.yml)
```

ファイルが正しい YAML になっていません。引用符と字下げを確かめてください。

### the model is for the dictionary

```text
Invalid Input Error: lindera: cannot tokenize: LinderaError(kind=Dictionary, source=the model is for the dictionary "ipadic", and the morphemes are of "unidic")
```

[辞書に対応するモデル](dependency.md#モデルのダウンロード)を使ってください。

## 結果が期待と違うとき

| 起こること | 原因と対処 |
| --- | --- |
| その単語がある文書が検索で見つからない | 文書の中では、単語が長いトークンの一部になっているか、別の活用形になっています。文書と検索語のトークンを `lindera_tokenize` で見比べ、[複合語の分割](configuration.md#複合語の分割)を参照してください |
| 設定を変えたら何も見つからなくなった | 索引に、前の設定で分かち書きしたトークンが入っています。列と索引を作り直してください |
| ユーザー辞書の単語が使われない | `user_dictionary` には、パスを文字列で書きます。`path` と `kind` を持つ形で書くと、エラーも出ずに無視されます |
| 新しいバージョンの辞書が使われない | プロセスが前の辞書を保持しています。[DuckDB を再起動](configuration.md#変更が反映される時点)してください |
| `RESET lindera_config_file` で設定が空にならない | `SET SESSION` で設定した値です。`RESET SESSION lindera_config_file` を使ってください |

## 問題の報告

[Issue](https://github.com/lindera/lindera-duckdb/issues) に、DuckDB のバージョン、プラットフォーム、設定ファイル、クエリ、メッセージの全文を書いてください。
