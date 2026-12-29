# インストール

拡張は、次のどちらかの方法でインストールします。どちらの方法でも、DuckDB v2.0.1 が必要です。

- [Community Extensions からのインストール](#community-extensions-からのインストール)：SQL を 2 行実行するだけです。通常はこちらを使います
- [ダウンロードしたファイルからのインストール](#ダウンロードしたファイルからのインストール)：インターネットにつながらないコンピューターで使うときや、拡張のバージョンを固定するときに使います

## DuckDB のバージョンの確認

```sh
duckdb --version
```

`v2.0.1` と表示されることを確かめます。それより新しいバージョンも含めて、ほかのバージョンでは読み込めません。

## Community Extensions からのインストール

拡張は [DuckDB Community Extensions](https://duckdb.org/community_extensions/) に登録されています。DuckDB で次の SQL を実行します。

```sql
INSTALL lindera FROM community;
LOAD lindera;
```

`INSTALL` は、プラットフォームに合うファイルをダウンロードして、DuckDB の拡張用のディレクトリに保存します。実行するのは最初の 1 回だけです。`LOAD` はセッションごとに実行します。

クライアントライブラリでも、同じ SQL を実行します。Python の例を示します。

```python
import duckdb

connection = duckdb.connect()
connection.execute("INSTALL lindera FROM community")
connection.execute("LOAD lindera")
```

前にファイルからインストールした拡張があると、`INSTALL` は何もせずに終わります。次の SQL で置き換えてください。

```sql
FORCE INSTALL lindera FROM community;
```

## ダウンロードしたファイルからのインストール

拡張は `lindera.duckdb_extension` という 1 つのファイルです。リリースからダウンロードして、DuckDB に読み込みます。

### 拡張のダウンロード

各[リリース](https://github.com/lindera/lindera-duckdb/releases)に、プラットフォームごとの zip ファイルがあります。

| プラットフォーム | ファイル |
| --- | --- |
| Linux、x86_64 | `lindera-duckdb-x86_64-unknown-linux-gnu-v7.5.0.zip` |
| Linux、ARM64 | `lindera-duckdb-aarch64-unknown-linux-gnu-v7.5.0.zip` |
| macOS、Intel | `lindera-duckdb-x86_64-apple-darwin-v7.5.0.zip` |
| macOS、Apple シリコン | `lindera-duckdb-aarch64-apple-darwin-v7.5.0.zip` |
| Windows、x86_64 | `lindera-duckdb-x86_64-pc-windows-msvc-v7.5.0.zip` |
| Windows、ARM64 | `lindera-duckdb-aarch64-pc-windows-msvc-v7.5.0.zip` |
| DuckDB-Wasm | `lindera-duckdb-wasm_eh-v7.5.0.zip`（[DuckDB-Wasm](wasm.md) を参照） |

Linux の x86_64 では、次のようにします。

```sh
curl -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.5.0/lindera-duckdb-x86_64-unknown-linux-gnu-v7.5.0.zip
unzip lindera-duckdb-x86_64-unknown-linux-gnu-v7.5.0.zip
```

Windows の PowerShell では `curl.exe` と `tar` を使います。Windows PowerShell の `curl` は別のコマンドで、Windows には `unzip` がないためです。

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.5.0/lindera-duckdb-x86_64-pc-windows-msvc-v7.5.0.zip
tar -xf lindera-duckdb-x86_64-pc-windows-msvc-v7.5.0.zip
```

`lindera.duckdb_extension` の名前は変えないでください。DuckDB は、拡張の名前をファイル名から決めます。

### 拡張の読み込み

このファイルには DuckDB の署名がないので、署名のない拡張を許可したときだけ読み込めます。許可は DuckDB の起動時に指定します。

```sh
duckdb -unsigned
```

```sql
LOAD './lindera.duckdb_extension';
```

作業ディレクトリのファイルでも、`./` のようにディレクトリを付けて書きます。Linux の DuckDB は、ファイル名だけではファイルを見つけられません。

クライアントライブラリでは、接続の設定で署名のない拡張を許可します。Python の例を示します。

```python
import duckdb

connection = duckdb.connect(config={"allow_unsigned_extensions": "true"})
connection.execute("LOAD './lindera.duckdb_extension'")
```

拡張はセッションごとに読み込みます。どのディレクトリからも名前だけで読み込めるようにするには、ファイルを 1 回インストールします。

```sql
INSTALL './lindera.duckdb_extension';
```

`INSTALL` は、DuckDB の拡張用のディレクトリにファイルをコピーします。その後は `LOAD lindera;` だけで読み込めます。このときも、署名のない拡張の許可は必要です。前に Community Extensions からインストールした拡張があるときは、`INSTALL` の代わりに `FORCE INSTALL` と書いて置き換えます。

## インストールの確認

```sql
SELECT extension_name, loaded, extension_version
FROM duckdb_extensions()
WHERE extension_name = 'lindera';
```

```text
┌────────────────┬─────────┬───────────────────┐
│ extension_name │ loaded  │ extension_version │
│    varchar     │ boolean │      varchar      │
├────────────────┼─────────┼───────────────────┤
│ lindera        │ true    │ v7.5.0            │
└────────────────┴─────────┴───────────────────┘
```

関数を使うには辞書が必要です。続きは[クイックスタート](quickstart.md)か[設定](configuration.md)にあります。

## 更新

Community Extensions からインストールした拡張は、次の SQL で新しいバージョンにします。

```sql
UPDATE EXTENSIONS (lindera);
```

ファイルからインストールした拡張は、新しいリリースのファイルをダウンロードして置き換えます。このときも、署名のない拡張の許可が必要です。

```sql
FORCE INSTALL './lindera.duckdb_extension';
```

どちらの場合も、DuckDB を再起動して `LOAD lindera;` を実行すると、新しいバージョンになります。[辞書](configuration.md#辞書のダウンロード)も、拡張と同じバージョンのものに替えてください。

### 7.4.3 から 7.5.0 への更新

次のどれかに当てはまるときは、テキストをトークンに分け直し、索引も作り直してください。

- `byte_start` と `byte_end` を保存していて、設定ファイルに `character_filters` がある。7.4.3 までは、文字フィルターが 2 つ以上あると、テキストの終わりに近いトークンの位置が誤ることがありました。また、`<b>東京</b>` のタグのようにフィルターが取り除いた文字があると、その次のトークンの位置は、取り除いた文字の前から始まっていました。7.5.0 では後から始まります
- SudachiDict を使っている。新しいリリースになり、一部の単語が変わりました
- トークンフィルターの `lowercase` か `uppercase` を使っていて、テキストに `ǅ` のような、2 つの文字を 1 文字にまとめた文字がある。7.5.0 では、これらの文字も変換します
- `resources/lindera.yml` を写して使っていて、[新しいもの](configuration.md#大文字と小文字記号の扱い)に替える

それ以外のときは、トークンは変わりません。

索引は、7.4.3 の README のコマンドではなく、[全文検索](full_text_search.md#索引の作成)にあるコマンドで作ってください。README のコマンドには `ignore` と `strip_accents` がありませんでした。`ignore` がないと、新しい `resources/lindera.yml` が書く数字を `fts` が取り除くので、「三十五本」のすべての単語を含む文書を検索しても「二本」が見つかります。

設定ファイルに間違いがあると、7.4.3 は何も知らせずに無視していましたが、7.5.0 は[警告](configuration.md#設定ファイルの間違い)を出します。

## アンインストール

DuckDB には、拡張をアンインストールするコマンドがありません。インストールされたファイルを削除します。ファイルの場所は、次の SQL で分かります。

```sql
SELECT install_path
FROM duckdb_extensions()
WHERE extension_name = 'lindera';
```

DuckDB を終了してから、そのファイルと、同じディレクトリにある `lindera.duckdb_extension.info` を削除します。Linux の x86_64 では、次のようにします。

```sh
rm ~/.duckdb/extensions/v2.0.1/linux_amd64/lindera.duckdb_extension
rm ~/.duckdb/extensions/v2.0.1/linux_amd64/lindera.duckdb_extension.info
```

辞書と設定ファイルは、このディレクトリにはありません。不要なら、置いた場所から削除してください。

## ほかの入れ方

- [ソースからビルドする](../development/build.md)。[辞書を組み込む](embedded_dictionaries.md)ときなどに使います
- [Rust のアプリケーションに組み込む](rust.md)
