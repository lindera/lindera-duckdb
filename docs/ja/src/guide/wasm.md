# DuckDB-Wasm

拡張は、ブラウザの [DuckDB-Wasm](https://github.com/duckdb/duckdb-wasm) でも動きます。DuckDB v2.0.1 の DuckDB-Wasm が必要で、npm では `@duckdb/duckdb-wasm@1.33.1-dev136.0` です。npm が既定で入れるバージョンは古い DuckDB のもので、この拡張を読み込めません。

## 拡張の読み込み

[DuckDB Community Extensions](https://duckdb.org/community_extensions/) から拡張をインストールします。

```js
await db.open({});
const connection = await db.connect();
await connection.query('INSTALL lindera FROM community');
await connection.query('LOAD lindera');
```

拡張を自分のサイトから配信することもできます。ファイルは `lindera.duckdb_extension.wasm` で、[リリース](https://github.com/lindera/lindera-duckdb/releases)の `lindera-duckdb-wasm_eh-v7.5.0.zip` に入っています。署名がないので、署名のない拡張を許可したデータベースに URL で読み込みます。

```js
await db.open({ allowUnsignedExtensions: true });
const connection = await db.connect();
await connection.query(`LOAD '${location.origin}/lindera.duckdb_extension.wasm'`);
```

## 辞書の用意

ページからはコンピューターのディレクトリを読めません。設定ファイルと辞書は、次のどちらかに置きます。

| 置き場所 | 設定ファイルの `dictionary:` | 最初のクエリの前にすること |
| --- | --- | --- |
| ブラウザの[オリジンプライベートファイルシステム](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system)（OPFS） | `"opfs://lindera/ipadic"` | OPFS のディレクトリ `duckdb/fs/lindera/ipadic` にファイルを書き、登録する |
| Web サーバー | `"https://example.com/lindera-ipadic"` | なし |

OPFS では、辞書のダウンロードは 1 回で済み、ファイルはブラウザに残ります。ページがデータベースを開くたびにファイルを DuckDB-Wasm に登録し、その後で設定ファイルを指定します。

```js
await db.registerOPFSFileName('opfs://lindera/ipadic/*', 'read');
await connection.query("SET lindera_config_file = 'opfs://lindera/ipadic/lindera.yml'");
```

辞書のダウンロードと展開、ファイルの書き込み、登録、削除までの全体は、[`examples/wasm/src/database.js`](https://github.com/lindera/lindera-duckdb/blob/main/examples/wasm/src/database.js) にあります。

別のオリジンの Web サーバーは、ページがファイルを読むことを許可する必要があります（CORS）。GitHub のリリースは許可していないので、辞書は自分で配信してください。

## 例の実行

リポジトリの [`examples/wasm`](https://github.com/lindera/lindera-duckdb/tree/main/examples/wasm) は、分かち書きと `fts` での検索をブラウザだけで行うページです。Node.js 22.12 以降が必要です。リリースの拡張で動かすには、リポジトリのルートで zip を展開し、`LINDERA_EXTENSION` でファイルを指定します。

```sh
curl -fsSL -O https://github.com/lindera/lindera-duckdb/releases/download/v7.5.0/lindera-duckdb-wasm_eh-v7.5.0.zip
unzip lindera-duckdb-wasm_eh-v7.5.0.zip
npm ci --prefix examples/wasm
LINDERA_EXTENSION=lindera.duckdb_extension.wasm npm start --prefix examples/wasm
```

<http://localhost:8080> を開きます。ページは最初に 1 回だけ Lindera のリリースから IPADIC をダウンロードし、ブラウザに保存します。

DuckDB-Wasm 用の拡張をビルドする方法は[ビルド](../development/build.md#duckdb-wasm-用のビルド)にあります。

## 注意点

- 設定ファイルのユーザー辞書も、同じ場所から読まれます
- DuckDB-Wasm は、Web サーバーのファイルを、最初に読んだときの内容のまま保持します。変更した設定ファイルを次のクエリに読ませるには、`db.dropFiles()` を呼びます。登録したファイルも外れ、OPFS のファイルごとに `NoModificationAllowedError` がログに出ますが、害はありません
- `japanese_dependency` のモデルはファイルから読めません。`embed-dependency-ipadic` のような、[モデルを組み込む feature を付けて拡張をビルド](embedded_dictionaries.md#モデルの組み込み)してください
- 拡張はプラットフォーム `wasm_eh` 用で、テストは Chrome だけで行っています
