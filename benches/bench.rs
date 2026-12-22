//! The cost of the binding: `tokenize` of this crate next to the `tokenize` of Lindera that it
//! calls.
//!
//! Both tokenize the same Japanese text with the same tokenizer. The one of this crate also reads
//! the details of each token from the dictionary, and copies the token into the struct that
//! `lindera_tokenize` returns to DuckDB, so the difference between the two is what the binding adds.
//! The vectors of DuckDB, into which the extension writes those structs, are not measured.
//!
//! The benchmark compiles the modules of the extension itself, because it cannot link the library:
//! that is a cdylib only, so that cargo builds the extension with LTO.

// The benchmark calls one function of the modules. Cargo sets `cfg(test)` for it, which also
// compiles their unit tests, without running them.
#![allow(dead_code, unused_imports)]

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use lindera::analysis::tokenizer::Tokenizer;
use lindera::dictionary::load_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

#[path = "../src/bind.rs"]
mod bind;
#[path = "../src/cache.rs"]
mod cache;
#[path = "../src/config.rs"]
mod config;
#[path = "../src/tokenize.rs"]
mod tokenize;

use tokenize::tokenize;

/// The modules read this constant from the root of the crate, which is `src/lib.rs` in the extension.
const CATEGORY: &str = "lindera";

/// The sentence that the text repeats, the first one of "Botchan" by Natsume Soseki.
const SENTENCE: &str = "親譲りの無鉄砲で小供の時から損ばかりしている。";

/// The size of the text in bytes, rounded up to a whole number of sentences.
const TEXT_SIZE: usize = 60 * 1024;

fn tokenize_benchmark(c: &mut Criterion) {
    // The dictionary comes from the dev-dependency `lindera`: the extension embeds none. The
    // tokenizer reads no configuration file, so LINDERA_CONFIG_FILE does not change the result.
    let dictionary = load_dictionary("embedded://ipadic").expect("load IPADIC");
    let tokenizer = Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None));
    let text = SENTENCE.repeat(TEXT_SIZE.div_ceil(SENTENCE.len()));

    // The difference is the cost of the binding only when both return the same tokens.
    let expected = tokenizer.tokenize(&text).expect("tokenize").len();
    assert_ne!(expected, 0);
    assert_eq!(
        tokenize(&tokenizer, &text).expect("tokenize").len(),
        expected
    );

    let mut group = c.benchmark_group("tokenize japanese 60kb");
    group.throughput(Throughput::Bytes(text.len() as u64));
    // `iter` also measures the drop of the tokens, which is part of the cost of the copies.
    group.bench_function("lindera", |b| {
        b.iter(|| tokenizer.tokenize(black_box(&text)).expect("tokenize"))
    });
    group.bench_function("lindera-duckdb", |b| {
        b.iter(|| tokenize(&tokenizer, black_box(&text)).expect("tokenize"))
    });
    group.finish();
}

criterion_group!(benches, tokenize_benchmark);
criterion_main!(benches);
