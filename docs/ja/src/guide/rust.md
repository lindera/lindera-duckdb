# Rust のアプリケーション

Rust のアプリケーションは、拡張をファイルから読み込む代わりに、lindera-duckdb を自分のバイナリに組み込めます。辞書も組み込めば、アプリケーションは 1 つのファイルになります。

## 依存関係の追加

lindera-duckdb の既定の feature は、ファイルから読み込む拡張を作るためのものです。アプリケーションではこれを切り、`static` を有効にします。

```toml
[dependencies]
duckdb = { version = "=1.20001.0", features = ["bundled"] }
lindera = "7.4"
lindera-duckdb = { version = "7.4.3", default-features = false, features = ["static", "embed-ipadic"] }
```

辞書を組み込む feature は[辞書の組み込み](embedded_dictionaries.md)にあります。

## トークナイザーの登録

`register_extension_with_tokenizer` は、アプリケーションがコードで作った Lindera のトークナイザーで拡張を登録します。設定ファイルは要りません。この呼び出しの後にプロセスが開いたデータベースでは、`LOAD` なしで `lindera_tokenize` を使えます。

```rust
use duckdb::Connection;
use lindera::analysis::tokenizer::Tokenizer;
use lindera::dictionary::load_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dictionary = load_dictionary("embedded://ipadic")?;
    let tokenizer = Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None));
    lindera_duckdb::register_extension_with_tokenizer(tokenizer)?;

    let connection = Connection::open_in_memory()?;
    let words: String = connection.query_row(
        "SELECT array_to_string([t.surface FOR t IN lindera_tokenize('日本語の全文検索')], ' ')",
        [],
        |row| row.get(0),
    )?;
    println!("{words}");
    Ok(())
}
```

`日本語 の 全文 検索` と表示されます。バイナリの実行に、DuckDB と lindera-duckdb の共有ライブラリも、辞書のファイルも要りません。

## 設定ファイルを使う登録

`register_extension` は、DuckDB がファイルから読み込むときと同じ形で拡張を登録します。`lindera_tokenize` は、`lindera_config_file` か `LINDERA_CONFIG_FILE` が指す[設定ファイル](configuration.md)を使います。

## 例の実行

リポジトリの [`examples/rust`](https://github.com/lindera/lindera-duckdb/tree/main/examples/rust) は、検索語の単語を表から探すアプリケーションです。

```sh
cargo run --manifest-path examples/rust/Cargo.toml -- 東京の空港
```

## 注意点

- アプリケーションの `duckdb` は、lindera-duckdb のビルドの対象と同じ DuckDB v2.0.1 用の `=1.20001.0` にします。Cargo は 1 つのビルドに libduckdb-sys を 1 つしかリンクできず、ほかのバージョンでは依存関係を解決できません。[`duckdb-neo`](https://crates.io/crates/duckdb-neo) の `=0.20001.0` も使えます
- `duckdb` の feature `bundled` は、DuckDB をコンパイルしてバイナリに入れます。これには数分かかります。付けなければ、ビルドが DuckDB の共有ライブラリをダウンロードします。`cargo run` と `cargo test` はそれを見つけますが、バイナリを単独で動かすには、Linux なら `LD_LIBRARY_PATH` のディレクトリなど、システムのローダーが探す場所に置く必要があります
- 最初の呼び出しより前に開いていたデータベースでは、関数を使えません
- トークナイザーを登録していても、`SET lindera_config_file` を実行すると、そのファイルの設定が使われます。環境変数 `LINDERA_CONFIG_FILE` は、トークナイザーを登録しているときは読まれません
- 2 回目の呼び出しは、プロセスのすべてのデータベースのトークナイザーを置き換えます。設定ファイルを使うときと同じく、検索語は索引と同じ方法で分かち書きしてください
- 設定ファイルに書ける文字フィルターとトークンフィルターは、Lindera の `TokenizerBuilder` で作ったトークナイザーでも使えます
- アプリケーションの `lindera` は、lindera-duckdb と同じバージョン 7 にします。関数が受け取る `Tokenizer` と型を揃えるためです

2 つの関数の説明は[クレートのドキュメント](https://docs.rs/lindera-duckdb)にあります。
