# Licences of what voigic is built with

Written 2026-12-15. This page records **what voigic uses and under which licences, as the packages say about themselves**. It is an inventory and a policy, not a legal opinion. The questions that need one are at the end and stay open.

## What is bundled and what is not

| What | How voigic uses it | Licence situation |
|---|---|---|
| voigic code | shipped | MIT (`LICENSE`, ADR 0003, proposed) |
| Tauri 2 and its crates | linked into the desktop app | permissive (MIT OR Apache-2.0); list them when the first release is built |
| ONNX Runtime | a library file loaded at run time through the `ort` crate (ADR 0008); not yet packaged | MIT |
| Mandarin word readings (`libs/core/src/features/mandarin_phonemes/word_readings.tsv`) | built in: 15 055 words of jieba's dictionary with pypinyin's reading, made by `tools/make_mandarin_readings.py` | MIT (jieba, pypinyin and its phrase-pinyin-data) |
| Japanese word list and kana table (`libs/core/src/features/japanese_phonemes/ja_words.txt`, `kana_phonemes_mapper.rs`) | built in: copied from misaki 0.7.4 (`misaki/data/ja_words.txt` and the `HEPBURN` table of `misaki/ja.py`) | Apache-2.0 (misaki) |
| Japanese dictionary (UniDic 2.1.2, Lindera build `lindera-unidic-7.4.2.zip`) | downloaded only when the user installs it (`voigic install japanese-dictionary`, or the button in the voice designer) | BSD-3-Clause (UniDic is also offered under GPL-2.0 and LGPL-2.1; voigic uses the BSD terms that Lindera's NOTICE.txt carries) |
| Parler-TTS mini v1 (parler-tts/parler-tts-mini-v1, with flan-t5-large and DAC 44 kHz inside) | downloaded only when the user installs it (`voigic install parler-tts`); voigic converts the weights on the user's computer and ships only the ONNX graphs without weights (`libs/core/assets/parler-mini-1`) | Apache-2.0 |
| ONNX Runtime 1.24.4 with DirectML (Microsoft.ML.OnnxRuntime.DirectML) and DirectML 1.15.4 (Microsoft.AI.DirectML) | downloaded only when the user installs it (`voigic install onnxruntime-directml`, Windows x64) | MIT (ONNX Runtime); the Microsoft DirectML licence, which lets apps distribute DirectML.dll on Windows |
| Kokoro v1.0 model and voices | **not packaged**: downloaded on first use from the official release, pinned by sha256, with consent | Apache-2.0 |
| **espeak-ng** | **not packaged and never linked**: downloaded by the user with consent from the official GitHub release, and run as a separate program (ADR 0007) | GPL-3.0; nothing of it is linked or shipped, so its licence does not reach voigic |
| **FFmpeg** | **not installed by voigic**: the app finds it or shows the install command, and runs it as a separate program for MP3 | LGPL or GPL, by build; the user's build decides |

## The crates and packages

Regenerate with `python tools/list_licences.py .` (copied from loomgic; it reads what each package says, not licence texts). The table lists what `libs/core` and `apps/cli` link. The desktop app is listed apart, below.

### Rust crates

- 82 x MIT OR Apache-2.0
- 35 x MIT
- 18 x Unicode-3.0
- 13 x Apache-2.0 OR MIT
- 6 x MIT/Apache-2.0
- 4 x Apache-2.0
- 3 x Zlib
- 3 x Unlicense OR MIT
- 2 x Unlicense/MIT
- 2 x (MIT OR Apache-2.0) AND Unicode-3.0
- 2 x BSD-3-Clause
- 1 x 0BSD OR MIT OR Apache-2.0
- 1 x Apache-2.0/MIT
- 1 x (Apache-2.0 OR MIT) AND BSD-3-Clause
- 1 x ISC
- 1 x MIT OR Zlib OR Apache-2.0
- 1 x MIT OR Apache-2.0 OR LGPL-2.1-or-later
- 1 x Apache-2.0 OR BSL-1.0
- 1 x Zlib OR Apache-2.0 OR MIT
- 1 x BSD-3-Clause AND BSD-2-Clause

| Package | Version | Licence |
|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| adler32 | 1.2.0 | Zlib |
| aho-corasick | 1.1.5 | Unlicense OR MIT |
| allocator-api2 | 0.2.22 | MIT OR Apache-2.0 |
| anyhow | 1.0.105 | MIT OR Apache-2.0 |
| arbitrary | 1.5.0 | MIT OR Apache-2.0 |
| autocfg | 1.5.2 | Apache-2.0 OR MIT |
| bitflags | 1.3.2 | MIT/Apache-2.0 |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 |
| bytecheck | 0.8.3 | MIT |
| bytecheck_derive | 0.8.3 | MIT |
| bytecount | 0.6.9 | Apache-2.0/MIT |
| byteorder | 1.5.1 | Unlicense OR MIT |
| bytes | 1.12.2 | MIT |
| cc | 1.14.0 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| core_detect | 1.0.0 | MIT/Apache-2.0 |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 |
| crawdad | 0.4.1 | MIT OR Apache-2.0 |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 |
| csv | 1.4.0 | Unlicense/MIT |
| csv-core | 0.1.13 | Unlicense/MIT |
| daachorse | 5.1.0 | MIT OR Apache-2.0 |
| dary_heap | 0.3.9 | MIT OR Apache-2.0 |
| derive_arbitrary | 1.5.0 | MIT OR Apache-2.0 |
| digest | 0.10.7 | MIT OR Apache-2.0 |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 |
| either | 1.19.0 | MIT OR Apache-2.0 |
| encoding_rs | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| encoding_rs_io | 0.1.8 | MIT OR Apache-2.0 |
| equivalent | 1.0.3 | Apache-2.0 OR MIT |
| filetime | 0.2.30 | MIT/Apache-2.0 |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 |
| flate2 | 1.1.11 | MIT OR Apache-2.0 |
| foldhash | 0.2.0 | Zlib |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 |
| futures-core | 0.3.34 | MIT OR Apache-2.0 |
| futures-task | 0.3.34 | MIT OR Apache-2.0 |
| futures-util | 0.3.34 | MIT OR Apache-2.0 |
| generic-array | 0.14.7 | MIT |
| getrandom | 0.4.4 | MIT OR Apache-2.0 |
| glob | 0.3.4 | MIT OR Apache-2.0 |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 |
| heck | 0.5.0 | MIT OR Apache-2.0 |
| icu_collections | 2.4.0 | Unicode-3.0 |
| icu_locale_core | 2.4.0 | Unicode-3.0 |
| icu_normalizer | 2.4.0 | Unicode-3.0 |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 |
| icu_properties | 2.4.0 | Unicode-3.0 |
| icu_properties_data | 2.4.0 | Unicode-3.0 |
| icu_provider | 2.4.0 | Unicode-3.0 |
| idna | 1.1.0 | MIT OR Apache-2.0 |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT |
| include-flate | 0.3.5 | Apache-2.0 |
| include-flate-codegen | 0.3.5 | Apache-2.0 |
| include-flate-compress | 0.3.5 | Apache-2.0 |
| indexmap | 2.15.0 | Apache-2.0 OR MIT |
| itoa | 1.0.19 | MIT OR Apache-2.0 |
| jieba-macros | 0.12.1 | MIT |
| jieba-rs | 0.12.1 | MIT |
| jobserver | 0.1.35 | MIT OR Apache-2.0 |
| js-sys | 0.3.107 | MIT OR Apache-2.0 |
| kanaria | 0.2.0 | MIT |
| libc | 0.2.191 | MIT OR Apache-2.0 |
| libflate | 2.3.3 | MIT |
| libflate_lz77 | 2.3.0 | MIT |
| libloading | 0.9.1 | ISC |
| lindera | 7.4.2 | MIT |
| lindera-analysis | 7.4.2 | MIT |
| lindera-crf | 7.4.2 | MIT |
| lindera-dictionary | 7.4.2 | MIT |
| lindera-segmenter | 7.4.2 | MIT |
| litemap | 0.8.3 | Unicode-3.0 |
| log | 0.4.35 | MIT OR Apache-2.0 |
| matrixmultiply | 0.3.11 | MIT/Apache-2.0 |
| memchr | 2.8.4 | Unlicense OR MIT |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| multiversion_no_op | 1.0.0 | Apache-2.0 OR MIT |
| munge | 0.4.7 | MIT |
| munge_macro | 0.4.7 | MIT |
| ndarray | 0.17.2 | MIT OR Apache-2.0 |
| no_std_io2 | 0.9.4 | Apache-2.0 OR MIT |
| num-complex | 0.4.6 | MIT OR Apache-2.0 |
| num-integer | 0.1.47 | MIT OR Apache-2.0 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 |
| once_cell | 1.21.4 | MIT OR Apache-2.0 |
| ort | 2.0.0-rc.15 | MIT OR Apache-2.0 |
| ort-sys | 2.0.0-rc.15 | MIT OR Apache-2.0 |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT |
| pinyin | 0.11.0 | MIT |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 |
| portable-atomic | 1.15.0 | Apache-2.0 OR MIT |
| portable-atomic-util | 0.2.8 | Apache-2.0 OR MIT |
| potential_utf | 0.1.6 | Unicode-3.0 |
| proc-macro-error-attr3 | 3.1.1 | MIT OR Apache-2.0 |
| proc-macro-error3 | 3.1.1 | MIT OR Apache-2.0 |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| ptr_meta | 0.3.2 | MIT |
| ptr_meta_derive | 0.3.2 | MIT |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| rancor | 0.1.3 | MIT |
| rawpointer | 0.2.1 | MIT/Apache-2.0 |
| rayon | 1.12.0 | MIT OR Apache-2.0 |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 |
| regex | 1.13.2 | MIT OR Apache-2.0 |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 |
| rend | 0.5.4 | MIT |
| rkyv | 0.8.18 | MIT |
| rkyv_derive | 0.8.18 | MIT |
| rle-decode-fast | 1.0.3 | MIT OR Apache-2.0 |
| rustc-hash | 2.1.4 | Apache-2.0 OR MIT |
| rustversion | 1.0.23 | MIT OR Apache-2.0 |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| serde_yaml_ng | 0.10.0 | MIT |
| sha2 | 0.10.9 | MIT OR Apache-2.0 |
| shlex | 2.0.1 | MIT OR Apache-2.0 |
| simd-adler32 | 0.3.10 | MIT |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 |
| slab | 0.4.12 | MIT |
| smallvec | 1.16.6 | MIT OR Apache-2.0 |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 |
| strum | 0.28.0 | MIT |
| strum_macros | 0.28.0 | MIT |
| syn | 2.0.119 | MIT OR Apache-2.0 |
| syn | 3.0.10 | MIT OR Apache-2.0 |
| synstructure | 0.14.0 | MIT |
| tar | 0.4.47 | MIT OR Apache-2.0 |
| thiserror | 2.0.21 | MIT OR Apache-2.0 |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 |
| tinystr | 0.8.5 | Unicode-3.0 |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT |
| tracing | 0.1.45 | MIT |
| tracing-core | 0.1.37 | MIT |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| unicode-blocks | 0.1.11 | MIT |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-normalization | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 |
| unsafe-libyaml | 0.2.11 | MIT |
| url | 2.5.9 | MIT OR Apache-2.0 |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT |
| utf_types | 1.0.0 | Apache-2.0 OR MIT |
| uuid | 1.29.3 | Apache-2.0 OR MIT |
| version_check | 0.9.5 | MIT/Apache-2.0 |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |
| writeable | 0.6.4 | Unicode-3.0 |
| yoke | 0.8.4 | Unicode-3.0 |
| yoke-derive | 0.8.4 | Unicode-3.0 |
| zerofrom | 0.1.8 | Unicode-3.0 |
| zerofrom-derive | 0.1.8 | Unicode-3.0 |
| zerotrie | 0.2.5 | Unicode-3.0 |
| zerovec | 0.11.9 | Unicode-3.0 |
| zerovec-derive | 0.11.7 | Unicode-3.0 |
| zip | 2.6.1 | MIT |
| zlib-rs | 0.6.9 | Zlib |
| zmij | 1.0.23 | MIT |
| zopfli | 0.8.4 | Apache-2.0 |
| zstd | 0.14.5 | BSD-3-Clause |
| zstd-safe | 8.4.0 | BSD-3-Clause |
| zstd-sys | 2.2.0+zstd.1.6.0 | BSD-3-Clause AND BSD-2-Clause |

### The desktop app

`python tools/list_licences.py apps/desktop/src-tauri` lists 507 crates for the window (Tauri 2, its plugins `dialog` and `opener`, WebView2 bindings, `base64`, `serde_json`, and the core with jieba and Lindera). By what they say:

- All are MIT, Apache-2.0, BSD, ISC, Zlib, Unlicense, CC0 or Unicode-3.0, alone or in an `OR` that includes one, except the five below.
- MPL-2.0, unmodified, through Tauri's HTML and CSS handling: `cssparser` 0.38.0, `cssparser-macros` 0.7.1, `dtoa-short` 0.3.5, `option-ext` 0.2.0, `selectors` 0.41.0. MPL-2.0 is file-level: a release must say where the source of these files is (crates.io) and keep their notices. This goes in the third-party notices file (Still open, item 2).
- `r-efi` is `MIT OR Apache-2.0 OR LGPL-2.1-or-later`; voigic takes it under MIT.

The npm packages of the window are React and React DOM (MIT), `@verogic/react` (MIT), `@tauri-apps/api` and `@tauri-apps/plugin-dialog` (MIT OR Apache-2.0), `sonner` (MIT), `lucide-react` (ISC) and Tailwind CSS (MIT). Vite bundles them into the window; their notices go in the same notices file.

### Data inside voigic

- `libs/core/src/features/speak/kokoro_vocabulary.json`: the phoneme vocabulary of Kokoro v1.0 (the `vocab` of its `config.json`), copied from kokoro-onnx 0.6.1 (MIT). Kokoro itself is Apache-2.0.
- `libs/core/src/features/speak/trim_silence_algorithm.rs` follows librosa's `effects.trim` (ISC), as kokoro-onnx's `trim.py` does.
- `libs/core/src/features/speak/punctuation_chunks_algorithm.rs` follows the punctuation rules of phonemizer 3.6 (GPL-3.0). It is a new implementation of the behaviour in Rust, with no code copied. Confirm this reading with the espeak-ng question below.

## Models

The licence of the code does not change the licence of a model. A model with a non-commercial licence (for example F5-TTS or XTTS) binds the people who use its weights, whatever the licence of the app. verogic's own product videos are commercial use, so verogic may not use those engines for them.

voigic may still offer such an engine later, if each download shows its licence and the user accepts it (`--accept <licence>`), as loomgic requires. Choose the engines for verogic's own videos from permissive weights only.

## Policy for adding a dependency

A new dependency must be, by what its package says: MIT, Apache-2.0, BSD, ISC, Zlib, Unlicense, CC0 or Unicode, alone or in an `OR` that includes one of them. Before it goes in, look at what it adds, including what it brings along.

A different licence needs a written decision first (an issue or a line on this page):

- **GPL, AGPL, SSPL, a custom licence, or no licence**: not accepted into the core, the command line or the desktop app. A GPL program may only be a separate program that the user downloads, as espeak-ng is.
- **LGPL** (also as a dynamic library): a decision about how it is linked and how a user can replace it.
- **MPL-2.0**: acceptable as an unmodified dependency; record it here so the notice and the source of those files can go with the program.
- A model or data file: read its own licence where it comes from, and write it in `docs/installing.md`.

## Still open

These need a person with the right to decide:

1. A lawyer must confirm the separate-program reading of the GPL for espeak-ng before a wide release (milestone 6).
2. Whether a shipped binary needs a third-party notices file, and its content.
3. The final choice of MIT for the voigic code (ADR 0003 is proposed).
4. Whether reimplementing phonemizer's punctuation behaviour (GPL-3.0) in new Rust code keeps voigic free of the GPL. No code was copied; the rules were read and written again.
