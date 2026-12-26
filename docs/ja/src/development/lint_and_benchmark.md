# lint とベンチマーク

## lint

プルリクエストの前に、次を実行します。警告が 1 つでもあると CI は失敗します。

```sh
make format
make check-format
make lint
make lint-features
make check-docs
```

| target | すること |
| --- | --- |
| `make format` | コードを整形する |
| `make check-format` | 整形されているかを確かめる |
| `make lint` | 拡張、アプリケーション向けのライブラリ、`examples/rust` に clippy をかける |
| `make lint-features` | `make test-features` の feature を付けて clippy をかける |
| `make check-docs` | 公開の項目と非公開の項目のドキュメントコメントを rustdoc で確かめる |

## コードの書き方

- コメント、メッセージ、コミット、Issue、プルリクエストは英語で書きます
- モジュールと公開の項目には、ドキュメントコメントを書きます。失敗しうる公開関数には、`# Errors` の節を書きます
- テスト以外では `unwrap` と `expect` を使いません
- `unsafe` ブロックには `// SAFETY:` のコメントを付けます

## ベンチマーク

```sh
make bench
```

`lindera_tokenize` が 1 行ごとに呼ぶ関数と、Lindera のトークナイザー単体を、60 KB の日本語のテキストで比べます。差は、トークンの詳細を読み、DuckDB 用にトークンをコピーするコストです。DuckDB のベクトルに書き込むコストは含みません。

ベンチマークには IPADIC を組み込むので、辞書の用意は要りません。
