//! What a big gõ tắt table costs away from the typing path: checking it, loading it
//! into the engine, and saving one edit of it.
//!
//! Typing itself looks a trigger up by hash and does not depend on the size. These do:
//! the keyboard hook's process reloads the table after every edit in Settings, on the
//! thread that answers keys, so `reload` is time a keystroke may have to wait.
//!
//! Run: `cargo bench -p funput-desktop --bench shortcuts`

use std::hint::black_box;
use std::path::PathBuf;

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use funput_config::{Settings, Shortcut};
use funput_desktop::{ShellState, ShortcutBook, fold, shortcut_notes};

const SIZES: [usize; 3] = [500, 5_000, 20_000];

/// `count` rows with distinct triggers; every 25th holds a passage of about 1 KB.
fn table(count: usize) -> Vec<Shortcut> {
    (0..count)
        .map(|n| Shortcut {
            trigger: trigger(n),
            expansion: if n % 25 == 0 {
                "Kính gửi quý khách, đơn hàng đã được giao. ".repeat(20)
            } else {
                format!("nội dung số {n}")
            },
        })
        .collect()
}

/// `n` spelled in letters, so every trigger is one that can fire.
fn trigger(mut n: usize) -> String {
    let mut letters = String::from("g");
    loop {
        letters.push(char::from(b'a' + (n % 26) as u8));
        n /= 26;
        if n == 0 {
            return letters;
        }
    }
}

fn saved(count: usize) -> (PathBuf, Settings) {
    let name = format!("funput-bench-{}-{count}.json", std::process::id());
    let path = std::env::temp_dir().join(name);
    let settings = Settings {
        shortcuts: table(count),
        ..Settings::default()
    };
    settings.save_to(&path);
    (path, settings)
}

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("shortcuts");
    group.sample_size(10);
    for count in SIZES {
        let (path, mut settings) = saved(count);
        group.bench_function(BenchmarkId::new("notes", count), |b| {
            b.iter(|| shortcut_notes(black_box(&settings.shortcuts)))
        });
        group.bench_function(BenchmarkId::new("list", count), |b| {
            b.iter(|| ShortcutBook::new(black_box(&settings.shortcuts)))
        });
        group.bench_function(BenchmarkId::new("search", count), |b| {
            let book = ShortcutBook::new(&settings.shortcuts);
            b.iter(|| book.search(&fold(black_box("Quý khách"))))
        });
        group.bench_function(BenchmarkId::new("edit", count), |b| {
            let mut shell = ShellState::new(Some(path.clone()));
            let mut book = ShortcutBook::new(shell.shortcuts());
            let mut n = 0;
            b.iter(|| {
                n += 1;
                let mut row = shell.shortcuts()[count / 2].clone();
                row.expansion = format!("lần {n}");
                shell.refresh_hook_state();
                shell.replace_shortcut(count / 2, row);
                book.replaced(count / 2, shell.shortcuts());
            })
        });
        // The file as Settings leaves it: one row differs from what is in memory.
        settings.shortcuts[count / 2].expansion = "khác".into();
        settings.save_to(&path);
        let edited = std::fs::read(&path).expect("the table was just saved");
        group.bench_function(BenchmarkId::new("reload", count), |b| {
            b.iter_batched(
                || {
                    settings.shortcuts[count / 2].expansion = "trước khi sửa".into();
                    settings.save_to(&path);
                    let shell = ShellState::new(Some(path.clone()));
                    std::fs::write(&path, &edited).expect("write the edited table");
                    shell
                },
                |mut shell| assert!(shell.reload_settings()),
                BatchSize::PerIteration,
            )
        });
        let _ = std::fs::remove_file(path);
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
