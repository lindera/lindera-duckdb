# ドキュメント

このドキュメントは [mdBook](https://rust-lang.github.io/mdBook/) で作っています。同じページを持つ 2 つの本があります。

| 言語 | ソース | 公開先 |
| --- | --- | --- |
| 英語 | `docs/src` | <https://lindera.github.io/lindera-duckdb/> |
| 日本語 | `docs/ja/src` | <https://lindera.github.io/lindera-duckdb/ja/> |

## 変更の確認

CI と同じ mdBook 0.5.4 を、[リリース](https://github.com/rust-lang/mdBook/releases/tag/v0.5.4)か Cargo で入れます。

```sh
cargo install mdbook --version 0.5.4 --locked
```

次のコマンドで、本をブラウザで開きます。ファイルを変更すると、ページも変わります。

```sh
mdbook serve docs --open
mdbook serve docs/ja --open
```

## 書くときの規則

- 2 つの言語を、同じプルリクエストで変更します。ファイル名と、見出しの順序を揃えます
- ページを増やすときは、両方の `SUMMARY.md` に行を足します
- 1 つの説明は 1 か所にだけ書きます。`README.md` と例の README からは、ここのページにリンクし、同じ説明を繰り返しません。Lindera の機能の説明は、[Lindera のドキュメント](https://lindera.github.io/lindera/ja/)にリンクします
- コマンドとクエリは実行し、その出力を貼ります。DuckDB の出力は、端末に表示される形のものを使います
- mdBook は、ほかのページや見出しへのリンクを検査しません。ブラウザでたどって確かめます

## 公開

ワークフロー `deploy-docs.yml` は、`docs/` を変えるプルリクエストで両方の本をビルドします。この時点では公開しません。プルリクエストが merge されると、`main` からビルドし直し、GitHub Pages に公開します。

公開するには、リポジトリの設定の「Pages」で、公開元を「GitHub Actions」にしておく必要があります。

mdBook の検索は日本語の単語を見つけられないので、日本語版では検索を切っています。
