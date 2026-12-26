# Lint and Benchmark

## Lint

Run these before a pull request. The CI fails on any warning:

```sh
make format
make check-format
make lint
make lint-features
make check-docs
```

| Target | What it does |
| --- | --- |
| `make format` | Formats the code |
| `make check-format` | Checks the format |
| `make lint` | Runs clippy on the extension, on the library for an application, and on `examples/rust` |
| `make lint-features` | Runs clippy with the features of `make test-features` |
| `make check-docs` | Checks the documentation comments with rustdoc, for the public and for the private items |

## Style

- The comments, the messages, the commits, the issues, and the pull requests are in English
- A module and a public item have a documentation comment, and a public function that can fail has a section `# Errors`
- No `unwrap` or `expect` outside the tests
- An `unsafe` block has a comment `// SAFETY:`

## Benchmark

```sh
make bench
```

It compares the function that `lindera_tokenize` calls for each row with the tokenizer of Lindera alone, on 60 KB of Japanese text. The difference is the cost of reading the details of the tokens and copying the tokens for DuckDB. Writing them into the vectors of DuckDB is not measured.

The benchmark embeds IPADIC, so it needs no dictionary.
