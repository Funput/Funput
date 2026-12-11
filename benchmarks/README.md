# Funput benchmarks

Reproducible, open measurements for Funput's speed (a lean Rust core) and
**round-trip coverage** of Vietnamese syllables. Everything here
runs from the `app/` directory with stock `cargo` — no hidden setup, so anyone can
verify the numbers.

> Numbers below were measured on an Apple M-series dev machine; latency is
> machine-dependent, so **re-run on your hardware**. Coverage is deterministic for
> a fixed corpus and Funput revision.

## B1 — Speed (latency / throughput / footprint)

[Criterion](https://github.com/bheisler/criterion.rs) microbenchmarks over a
realistic Vietnamese key sequence (tones, circumflex/horn/breve, the `đ` stroke).

```sh
cargo bench -p funput-core   --bench apply          # per-keystroke transform
cargo bench -p funput-engine --bench process_char   # full engine path (+ boundaries)
cargo bench -p funput-ffi    --bench latency         # end-to-end across the C FFI
```

Criterion writes an interactive HTML summary to
`target/criterion/report/index.html`. Individual benchmark reports live under
their corresponding directories in `target/criterion/`.

Telex V2 baseline (`telex_v2_w_before`, same machine/toolchain): core Telex
**19.39 M keys/s**, engine **9.01 M keys/s**, and C FFI **8.23 M keys/s**.
The V2 suites add equal-length `w-permutation/canonical` and
`w-permutation/deferred` inputs without renaming these common-path IDs.
Final median latency changed by **+0.85% core**, **+0.69% engine**, and
**+1.53% FFI**, all inside the 3% regression gate.

Telex V3 baseline (`telex_v3_multi_before`, same machine/toolchain): core Telex
**19.43 M keys/s**, engine **8.99 M keys/s**, and C FFI **8.31 M keys/s**.
V3 keeps these common-path IDs unchanged and measures canonical/multi-intent
`w + dd` sequences separately.
Final V3 median latency changed by **-2.31% core**, **-0.78% engine**, and
**-0.90% FFI**. Paired canonical/pending-`w` throughput is **17.25/16.74 M
keys/s** in core and **8.92/8.92 M keys/s** through the engine. Both paired
paths use 43 allocation events; the existing allocation budgets remain unchanged.

Telex V5 measurements and the dedicated Full Telex pairs are recorded in
[`results/telex-v5.md`](results/telex-v5.md).

| Metric | Result |
|---|---|
| Compose latency (core `apply`) | **~0.05 µs / keystroke** (Telex), ~0.05 µs (VNI) |
| Compose throughput | **~20.57 million keystrokes / second** |
| Free-position `aa/ee/oo` compose throughput | **~18.4 million keystrokes / second** |
| Full engine path (`process_char`, incl. boundary + English-restore) | **~0.11 µs / keystroke** (~9.48 M/s) |
| Free-position `aa/ee/oo` through the full engine | **~0.09 µs / keystroke** (~10.6 M/s) |
| Free-order `w`, core canonical / deferred | **~16.3 / 14.8 M keys/s** |
| Free-order `w`, engine canonical / deferred | **~8.0 / 6.9 M keys/s** |
| Full Telex same-output core canonical / Full | **17.02 / 27.18 M keys/s** |
| Full Telex same-output engine canonical / Full | **7.73 / 8.54 M keys/s** |
| **End-to-end across the C FFI** (`process_char` + read composed text back) | **~0.11 µs / keystroke** (~8.78 M/s) |
| `size_of::<Engine>` (per-field session state) | **216 bytes** |
| Heap allocations per keystroke (with or without spell-check) | **~1** (~7 B) |
| Release FFI shared lib (`libfunput_ffi.dylib`, LTO + stripped) | ~0.37 MB |

A human types a few keys per second; Funput answers each in **sub-microsecond**
time, i.e. millions of times faster than needed — composition is never the
bottleneck.

The core and engine suites also contain equal-length canonical/free-position
circumflex pairs (`chaan`/`chana`, `hoom`/`homo`, …). They keep the ordinary
typing benchmark stable while measuring the extra candidate validation directly.

### What "end-to-end" measures (and what it doesn't)

The `latency` bench drives the **real C ABI a platform shell uses** for every key:
`funput_process_char` (returns the ~268-byte `FunputResult` POD by value) **plus**
`funput_buffer` (copies the composed text back out to render the marked text). This
is the layer the pure-core bench skips.

Key finding: it lands at **~0.12 µs/keystroke — essentially identical to the engine
alone**, so the FFI boundary (handle indirection + by-value result + UTF-32 copy)
adds negligible cost.

**Honest scope:** this is *keystroke → composed text available to the platform* —
Funput's full contribution. It does **not** include OS keystroke delivery (IMKit /
ibus / fcitx5 / the Windows hook) or the host app's own text render, which are not
Funput's code and cannot be measured reproducibly here. To measure true
keystroke-to-pixels you need per-platform instrumentation (e.g. a high-FPS capture
or an accessibility-API probe); that is out of scope for an automated benchmark.

Footprint check:

```sh
cargo test -p funput-engine -- --nocapture engine_struct_size   # prints size_of::<Engine>
cargo test -p funput-engine --test alloc_budget -- --nocapture  # heap allocs per keystroke (budget-guarded)
ls -lh target/release/libfunput_ffi.dylib                       # after: cargo build --release -p funput-ffi
```

The `alloc_budget` test doubles as a regression guard: it fails if a change adds
heap allocations to the keystroke hot path beyond the committed budget, and its
budgets are ratcheted down as allocation-removal work lands.

## B2 — Coverage (round-trip)

For each Vietnamese syllable in a corpus we **encode** it to the Telex/VNI
keystrokes that would produce it, type those back through the real engine, and
check we get the original syllable. A syllable is covered if it reproduces
under **either** tone style (`hòa` and `hoà` are both valid). Smart-restore is off
to isolate pure composition. The corpus is filtered to structurally valid
Vietnamese syllables, so acronyms (AIDS), symbols (Ar/As), foreign words, and
malformed entries (stacked or misplaced diacritics) are excluded.

```sh
# Default: the committed, MIT-clean sample corpus.
cargo run --release -p funput-cli -- dev coverage benchmarks/sample.txt --show-mismatches 10

# Headline: a large external word list (downloaded, not vendored — see below).
sh benchmarks/fetch-corpus.sh
cargo run --release -p funput-cli -- dev coverage benchmarks/.corpus/Viet74K.txt
cargo run --release -p funput-cli -- dev coverage benchmarks/.corpus/Viet74K.txt --json
```

| Corpus | Syllables | Telex | Adv. canonical | Adv. Full | VNI |
|---|---:|---:|---:|---:|---:|
| Viet74K (full) | 8,974 | **99.99%** | **99.99%** | **99.99%** | **100%** |
| `sample.txt` | 137 | **100%** | **100%** | **100%** | **100%** |

The Full encoder emits leading `w`, `[` and `]`; canonical parity proves that
TelexAdvanced also inherits every standard Telex sequence.

Every structurally valid syllable round-trips under VNI, and all but one under Telex.
One Telex subtlety — the `oo`→`ô` digraph in genuine double-`o` loanwords (`boong`,
`xoong`, `soóc`) — is handled exactly the way a user types them: a third `o` escapes
the digraph (`booong`→`boong`), which the encoder emits. VNI has no digraphs.

The one Telex miss is the Tây Nguyên name `Tbuăn`: the encoder's `Tbuawn` reads
`ua` + `w` as `ưa`, as in `mưa` — Vietnamese spells `uă` only after `q`. Typing the
`w` after the final instead (`Tbuanw`) gives `Tbuăn`. Place-name syllables such as
`Kpă`, `Xtiêng` or `Rcăm` count toward the total because their onset clusters are
accepted (see `validation/ethnic` in funput-core).

Malformed corpus entries (two tone marks in one syllable, or a tone on the wrong
vowel) are **not counted** — they are not valid Vietnamese, and the engine correctly
declines to reproduce them (see `CORPUS_NOISE` in `crates/funput-cli/src/dev/coverage/corpus.rs`).

## English coverage

The other direction: how English comes out of Telex, where a word is only known to be
English once it ends. Every lowercase word of
`crates/funput-suggestions/data/lexicon/en.tsv` is typed with a space after it, with eager
restore on and off, and each wrong word is sorted by kind.

```sh
cargo run --release -p funput-cli -- dev coverage --english --show-mismatches 5
```

| Setup | Words | Wrong | Lost a doubled key | Left Vietnamese | Other |
|---|---:|---:|---:|---:|---:|
| Telex, eager restore on | 25,979 | 587 | 10 | 577 | 0 |
| Telex, eager restore off | 25,979 | 1,243 | 13 | 1,230 | 0 |

"Left Vietnamese" is the price of composing without knowing the language (`is` → `í`).
The lost doubled keys left are ambiguous pairs kept on purpose (`off` → `of`). The counts are
committed in `results/english-coverage.txt`, and a test in `cargo test --workspace` fails when
any of them moves, up or down. See `docs/features/doubled-key-restore.md` §11.3.

## Word suggestions (`dev suggest`)

How much the iOS and Android suggestion bar helps, measured offline. `dev suggest` types a
chat-style text back through `funput-suggestions` the way both keyboards drive it: Predict is
asked after a space that followed a word, completions from the first letter of a word on,
and each word is learned with the one before it. Punctuation, digits and line ends drop the
context, as the keyboards' token trackers do. Words are compared in lowercase.

Completions started at the second letter before #852, and two-letter words were left out of
them. Completion and keystroke figures from before that change are not comparable with later
ones.

```sh
cargo run --release -p funput-cli -- dev suggest                     # benchmarks/chat-vi.txt
cargo run --release -p funput-cli -- dev suggest --no-learn          # a new install's first day
cargo run --release -p funput-cli -- dev suggest benchmarks/.corpus/my-chat.txt --json
```

It reports how often Predict spoke and how often it was wrong, split by where the guess came
from (the shipped pairs, or what was learned: a twin engine with the shipped data off tells
them apart), how full the bar was while typing, and the share of keystrokes a user who always
took a right suggestion would skip. A Predict is right when the next word sits in any slot of
the bar; `first` (`right_first` in `--json`) counts the ones that had it in the first slot, and
`slots` how many words the bars held in all. `--show N` lists the most frequent wrong Predicts
and the word pairs Predict had nothing for. `--lexicon PATH` attaches a packed `en.lex`.

Predict's three thresholds can be overridden for one run (`--predict-uses`, `--dominance`,
`--evidence`), or swept: `--sweep` replays the text once per combination (uses 2 to 4,
dominance 40 to 80%, evidence 3 to 5) and prints one line each, marking today's defaults and
the rows where personal Predict was right in at least 70% of the times it spoke. Defaults are
picked from a sweep over a real text, never from `chat-vi.txt`, which is far too small:

```sh
cargo run --release -p funput-cli -- dev suggest benchmarks/.corpus/my-chat.txt --sweep
```

| Setup (`chat-vi.txt`, Telex) | Predict shown | Predict wrong | Completion found | Keys saved |
|---|---:|---:|---:|---:|
| Shipped data on, learning on | 7.9% | 10.3% | 85.4% | 28.6% |
| Shipped data off, learning on | 0.0% | n/a | 28.9% | 9.4% |
| Shipped data on, learning off | 7.9% | 10.3% | 81.7% | 27.4% |

With Predict's current thresholds: a follower seen 3 times is a habit, and the habits offered
together (three at most) have to cover 70% of their context. Under the first ones (one word, 2
times, 40%), learning on and shipped data on read 6.2% shown, 52.2% wrong and 26.1% saved: the
text is too short for any pair to be seen 3 times, so learned Predicts are gone from it, and with
them 11 of the 12 wrong guesses. The same shortness hides what three slots change; replayed four
times over, the text reads 29.3% shown and 7.7% wrong against 26.0% and 14.1% for one word at 60%
(`docs/features/context-suggestion.md`).

`chat-vi.txt` is small (450 words) and only keeps the tests honest. Measure real changes on
a larger text of your own in `.corpus/` (gitignored). To judge a change to
`data/pairs/vi.txt`, run `--json` on `main` and on the branch (two worktrees, separate
`CARGO_TARGET_DIR`) and compare: per `docs/features/vietnamese-seed-suggestion.md`, a batch
that clearly raises the shipped wrong rate does not merge. The silent pairs are hints for the
person writing pairs, not a source: every pair is still written and reviewed by hand.

## Data & licensing

`sample.txt` and `chat-vi.txt` are our own, MIT-licensed. We **do not vendor** the large word list —
its license differs from Funput's MIT — so `fetch-corpus.sh` downloads
[Viet74K](https://github.com/duyet/vietnamese-wordlist) into `.corpus/`
(gitignored). This keeps the third-party corpus separate from the MIT repository.

## What this number means

This is a corpus **round-trip coverage** measurement, not a real-user accuracy
score: Funput's encoder generates one canonical key sequence per syllable and the
engine checks whether it can reproduce that syllable. It does not measure typing
habits, corrections, or false conversions in non-Vietnamese text. We publish
absolute numbers rather than head-to-head claims against closed-source IMEs.
