use std::fmt::Write;
use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use funput_core::ToneStyle;
use funput_suggestions::{SeedLanguage, SuggestionConfig, SuggestionEngine};
use tempfile::TempDir;

/// Two words from the middle of `populated`, so resolving them costs what
/// resolving a real context costs rather than what an early slot costs.
const SHARP_CONTEXT: &str = "word2500";
const FLAT_CONTEXT: &str = "word2501";
/// Two more, typed one after the other, for a trigram context.
const TRIGRAM_OLDER: &str = "word2498";
const TRIGRAM_PREVIOUS: &str = "word2502";

fn populated() -> SuggestionEngine {
    populated_with(SuggestionConfig::default())
}

fn populated_with(config: SuggestionConfig) -> SuggestionEngine {
    let mut engine = SuggestionEngine::in_memory(config);
    for index in 0..5_000 {
        let word = format!("word{index:04}");
        engine.learn(&word);
        engine.learn(&word);
    }
    for word in ["không", "khỏe", "khoa", "hòa", "hoa"] {
        engine.learn(word);
        engine.learn(word);
    }
    engine
}

fn bench_lookup(c: &mut Criterion) {
    let mut engine = populated();
    engine.learn_after(Some(SHARP_CONTEXT), "word1234");
    engine.learn_after(Some(SHARP_CONTEXT), "word1234");
    let engine = engine;
    let mut group = c.benchmark_group("suggestions/lookup");
    group.throughput(Throughput::Elements(1));
    for (name, prefix) in [
        ("exact-short", "w"),
        ("exact-medium", "word1"),
        ("exact-long", "word1234"),
        ("folded", "ho"),
        // Marked but the tone not typed yet: the marks walk through the exact trie.
        ("marks", "khô"),
        ("miss", "zzzz"),
    ] {
        group.bench_with_input(BenchmarkId::new("top3", name), prefix, |b, prefix| {
            b.iter(|| black_box(engine.suggest(black_box(prefix))).len());
        });
    }
    // The context path resolves the previous word against the whole lexicon and
    // then walks four follower slots, on every keystroke.
    for (name, prefix) in [("exact-medium", "word1"), ("miss", "zzzz")] {
        group.bench_with_input(
            BenchmarkId::new("with-context", name),
            prefix,
            |b, prefix| {
                b.iter(|| {
                    black_box(engine.suggest_with(black_box(Some("xin")), black_box(prefix))).len()
                });
            },
        );
    }
    group.finish();
}

/// Prediction has two outcomes and they cost different amounts: speaking walks the
/// follower slots and returns a word, staying quiet leaves after the dominance
/// test. Both run once per space, so both are measured.
///
/// The context words are picked from the middle of the lexicon on purpose.
/// Resolving one is a linear scan of `words`, so a context learned *after* the
/// fixture would land in a slot freed near the front and be found in a handful of
/// comparisons — a number that says nothing about the real cost.
fn bench_predict(c: &mut Criterion) {
    let mut engine = populated();
    // A sharp context: every sighting of it is followed by the same word.
    for _ in 0..8 {
        engine.learn_after(Some(SHARP_CONTEXT), "ơn");
    }
    // A flat one: more followers than the bar has slots sharing its sightings,
    // so no three of them account for enough of it and the bar stays quiet.
    for word in ["tôi", "bạn", "anh", "chị", "em", "họ", "nó", "mình"] {
        for _ in 0..3 {
            engine.learn_after(Some(FLAT_CONTEXT), word);
        }
    }
    // A trigram that speaks: the two words, then the same third word, each time.
    for _ in 0..8 {
        engine.learn(TRIGRAM_OLDER);
        engine.learn_after(Some(TRIGRAM_OLDER), TRIGRAM_PREVIOUS);
        engine.learn_after(Some(TRIGRAM_PREVIOUS), "bạn");
    }
    let engine = engine;
    assert_eq!(
        engine
            .suggest_in(&[TRIGRAM_OLDER, TRIGRAM_PREVIOUS], "")
            .len(),
        1
    );
    assert_eq!(engine.suggest_with(Some(SHARP_CONTEXT), "").len(), 1);
    assert_eq!(engine.suggest_with(Some(FLAT_CONTEXT), "").len(), 0);

    let mut group = c.benchmark_group("suggestions/predict");
    group.throughput(Throughput::Elements(1));
    // "unknown" is a context the engine never learned, which the platforms can
    // pass after an eviction or on a first-ever word. It scans the whole list
    // rather than half of it and is *faster* for it — see the results file.
    for (name, context) in [
        ("speaks", SHARP_CONTEXT),
        ("silent", FLAT_CONTEXT),
        ("unknown", "khôngcótrongtừđiển"),
    ] {
        group.bench_with_input(BenchmarkId::from_parameter(name), context, |b, context| {
            b.iter(|| {
                black_box(engine.suggest_with(black_box(Some(context)), black_box(""))).len()
            });
        });
    }
    group.bench_function("trigram", |b| {
        b.iter(|| {
            black_box(
                engine.suggest_in(black_box(&[TRIGRAM_OLDER, TRIGRAM_PREVIOUS]), black_box("")),
            )
            .len()
        });
    });
    group.finish();
}

/// The shipped Vietnamese data on a full store: what a keystroke costs once the
/// pairs and syllables fill what the store left empty.
fn bench_seed(c: &mut Criterion) {
    let mut engine = populated();
    engine.set_seed_language(SeedLanguage::Vietnamese(ToneStyle::Modern));
    let engine = engine;
    assert!(engine.suggest_with(None, "đươ").len() >= 2);

    let mut group = c.benchmark_group("suggestions/seed");
    group.throughput(Throughput::Elements(1));
    for (name, previous, prefix) in [
        ("marked", None, "đươ"),
        ("unmarked", None, "th"),
        // The bar answers from the first letter: the widest prefix the shells ask about.
        ("first-marked", None, "đ"),
        ("first-unmarked", None, "t"),
        ("pair", Some("tuy"), "nh"),
        ("predict", Some("cảm"), ""),
        ("miss", None, "zzzz"),
    ] {
        group.bench_function(name, |b| {
            b.iter(|| black_box(engine.suggest_with(black_box(previous), black_box(prefix))).len());
        });
    }
    group.finish();
}

fn bench_learning(c: &mut Criterion) {
    let mut engine = populated();
    c.bench_function("suggestions/learn/existing", |b| {
        b.iter(|| black_box(engine.learn(black_box("word1234"))))
    });

    // Every learn chained to the one before: with order 2 it writes a pair, with
    // order 3 a pair and a trigram. The difference is what the table costs.
    for (name, context_order) in [("chained", 2), ("trigram", 3)] {
        let mut engine = populated_with(SuggestionConfig {
            context_order,
            ..SuggestionConfig::default()
        });
        let pair = [SHARP_CONTEXT, FLAT_CONTEXT];
        let mut turn = 0;
        engine.learn(pair[0]);
        c.bench_function(&format!("suggestions/learn/{name}"), |b| {
            b.iter(|| {
                turn ^= 1;
                black_box(
                    engine.learn_after(black_box(Some(pair[turn ^ 1])), black_box(pair[turn])),
                )
            })
        });
    }

    // The eviction path, on a lexicon already full of promoted words. Each
    // iteration learns one new word twice: the first call evicts a promoted word
    // to take its slot, the second promotes the newcomer so the next iteration
    // evicts a promoted word in turn. One promoted eviction per iteration is
    // exactly the case that used to rebuild both tries on the spot.
    let mut engine = populated();
    let mut token = String::with_capacity(16);
    let mut counter = 0u32;
    c.bench_function("suggestions/learn/evicting", |b| {
        b.iter(|| {
            counter += 1;
            token.clear();
            write!(token, "evict{counter:07}").unwrap();
            engine.learn(black_box(&token));
            black_box(engine.learn(black_box(&token)))
        })
    });
}

fn persistent() -> (TempDir, SuggestionEngine) {
    let directory = tempfile::tempdir().unwrap();
    let mut engine = SuggestionEngine::open(directory.path(), SuggestionConfig::default()).unwrap();
    for index in 0..5_000 {
        let word = format!("word{index:04}");
        engine.learn(&word);
        engine.learn(&word);
    }
    engine.compact().unwrap();
    (directory, engine)
}

fn bench_persistence(c: &mut Criterion) {
    let (directory, mut engine) = persistent();
    c.bench_function("suggestions/persistence/open_snapshot", |b| {
        b.iter(|| {
            black_box(
                SuggestionEngine::open(directory.path(), SuggestionConfig::default()).unwrap(),
            )
        })
    });

    for index in 0..100 {
        engine.learn(&format!("journal{index:03}"));
    }
    engine.flush().unwrap();
    c.bench_function("suggestions/persistence/open_with_journal", |b| {
        b.iter(|| {
            black_box(
                SuggestionEngine::open(directory.path(), SuggestionConfig::default()).unwrap(),
            )
        })
    });

    let mut group = c.benchmark_group("suggestions/persistence/write");
    group.sample_size(20);
    group.bench_function("flush_256", |b| {
        b.iter_batched(
            || {
                let directory = tempfile::tempdir().unwrap();
                let mut engine =
                    SuggestionEngine::open(directory.path(), SuggestionConfig::default()).unwrap();
                for index in 0..256 {
                    engine.learn(&format!("pending{index:03}"));
                }
                (directory, engine)
            },
            |(_directory, mut engine)| {
                engine.flush().unwrap();
                black_box(())
            },
            BatchSize::SmallInput,
        )
    });
    group.bench_function("compact_5000", |b| {
        b.iter_batched(
            persistent,
            |(_directory, mut engine)| black_box(engine.compact().unwrap()),
            BatchSize::LargeInput,
        )
    });
    group.finish();
}

/// The merged path against the shipped word list, on the same 5,000-word store
/// the lookups above use. It needs the encoder, so it only measures anything
/// with `--features lexicon-build`.
fn bench_lexicon(c: &mut Criterion) {
    #[cfg(feature = "lexicon-build")]
    {
        use std::io::Write;

        let tsv = include_str!("../data/lexicon/en.tsv");
        let bytes = funput_suggestions::lexicon_build::encode(tsv).unwrap();
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(&bytes).unwrap();
        let mut engine = populated();
        engine.attach_lexicon(file.path()).unwrap();
        let engine = engine;

        let mut group = c.benchmark_group("suggestions/lexicon");
        group.throughput(Throughput::Elements(1));
        for (name, prefix) in [
            ("heavy", "th"),
            ("light", "quiz"),
            ("miss", "zzq"),
            ("personal-full", "word1"),
            ("merged", "ho"),
        ] {
            group.bench_with_input(BenchmarkId::new("top3", name), prefix, |b, prefix| {
                b.iter(|| black_box(engine.suggest(black_box(prefix))).len());
            });
        }
        group.finish();
    }
    #[cfg(not(feature = "lexicon-build"))]
    let _ = c;
}

criterion_group!(
    benches,
    bench_lookup,
    bench_predict,
    bench_seed,
    bench_learning,
    bench_persistence,
    bench_lexicon
);
criterion_main!(benches);
