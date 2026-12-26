# インストール

拡張は `lindera.duckdb_extension` という 1 つのファイルです。リリースからダウンロードして、DuckDB v2.0.1 に読み込みます。

## DuckDB のバージョンの確認

```sh
duckdb --version
```

`v2.0.1` と表示されることを確かめます。それより新しいバージョンも含めて、ほかのバージョンでは読み込めません。

## 拡張のダウンロード

各[リリース](https://github.com/lindera/lindera-duckdb/releases)に、プラットフォームごとの zip ファイルがあります。

| プラットフォーム | ファイル |
| --- | --- |
| Linux、x86_64 | `lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip` |
| Linux、ARM64 | `lindera-duckdb-aarch64-unknown-linux-gnu-v7.4.3.zip` |
| macOS、Intel | `lindera-duckdb-x86_64-apple-darwin-v7.4.3.zip` |
| macOS、Apple シリコン | `lindera-duckdb-aarch64-apple-darwin-v7.4.3.zip` |
| Windows、x86_64 | `lindera-duckdb-x86_64-pc-windows-msvc-v7.4.3.zip` |
| Windows、ARM64 | `lindera-duckdb-aarch64-pc-windows-msvc-v7.4.3.zip` |
| DuckDB-Wasm | `lindera-duckdb-wasm_eh-v7.4.3.zip`（[DuckDB-Wasm](wasm.md) を参照） |

Linux の x86_64 では、次のようにします。

```sh
curl -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.4.3/lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip
unzip lindera-duckdb-x86_64-unknown-linux-gnu-v7.4.3.zip
```

Windows の PowerShell では `curl.exe` と `tar` を使います。Windows PowerShell の `curl` は別のコマンドで、Windows には `unzip` がないためです。

```powershell
curl.exe -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.4.3/lindera-duckdb-x86_64-pc-windows-msvc-v7.4.3.zip
tar -xf lindera-duckdb-x86_64-pc-windows-msvc-v7.4.3.zip
```

`lindera.duckdb_extension` の名前は変えないでください。DuckDB は、拡張の名前をファイル名から決めます。

## 拡張の読み込み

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

`INSTALL` は、DuckDB の拡張用のディレクトリにファイルをコピーします。その後は `LOAD lindera;` だけで読み込めます。このときも、署名のない拡張の許可は必要です。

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
│ lindera        │ true    │ v7.4.3            │
└────────────────┴─────────┴───────────────────┘
```

関数を使うには辞書が必要です。続きは[クイックスタート](quickstart.md)か[設定](configuration.md)にあります。

## ほかの入れ方

- [ソースからビルドする](../development/build.md)。[辞書を組み込む](embedded_dictionaries.md)ときなどに使います
- [Rust のアプリケーションに組み込む](rust.md)
