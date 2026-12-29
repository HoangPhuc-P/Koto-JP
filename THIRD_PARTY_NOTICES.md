# Third-Party Notices & Attributions

KotoJP incorporates or derives from the following open-source projects, datasets, and fonts.
All original source code and original KotoJP-authored curriculum assets in this repository are licensed under the MIT License (see `LICENSE`), while bundled fonts, third-party libraries, and upstream datasets remain subject to their respective licenses below.

---

## 1. Original KotoJP-Authored Content (MIT License)

- **JLPT N5–N1 Grammar Pack (`data/grammar_n5_n1.json.gz`)** — Built by `scripts/build-grammar-pack.py`. Contains 450 original Vietnamese-explained JLPT grammar patterns (N5: 80, N4: 85, N3: 105, N2: 100, N1: 80) with dual JP/VI examples and contextual `blankPromptJp` cloze prompts.
- **JLPT N5–N1 Dokkai Reading Pack (`data/reading_n5_n1.json.gz`)** — Built by `scripts/build-reading-pack.py`. Contains 50 original offline reading comprehension passages (10 per level N5–N1) with inline furigana, Vietnamese translations, key vocabulary lists, and 112 multiple-choice comprehension questions with Vietnamese explanations.
- **Clean-Room Vietnamese Dictionary Overlay (`data/cleanroom_vi_overrides.json.gz`, 1,070.9 KB, provenance `"kotojp-cleanroom"`)** — Contains 14,176 original KotoJP-authored Vietnamese dictionary entries (14,091 `meaningVi` glosses and 14,176 JP–VI example sentence pairs; **14,091 `meaningVi`** and **11,050 `exampleJpVi`** merged by default into the 23,000-entry `data/dict_core.json.gz` pack, excluded from Android APK/AAB runtime assets) for 100% Vietnamese meaning coverage and 100% JP–VI example coverage with zero ambiguous-license sources.
- **Curated N3 Curriculum Core (807 entries inside `data/vocab_data.json.gz`)** — Original KotoJP-curated N3 lessons with preserved stable IDs.

### Canonical Pack Sizes & Provenance Summary (`data/*.provenance.json`)
- `data/vocab_data.json.gz` (**812.0 KB**, 7,115 entries / 238 lessons): `curated_n3`: 807, `meiiie/Tatoeba`: 6,308; `hanvietMap` (10,008): `kanjidic_vn`: 7,471, `neko_kanji`: 2,373, `hanviet_overrides`: 164.
- `data/dict_core.json.gz` (**2,741.7 KB**, 23,000 entries): `meaningVi` (`kotojp-cleanroom`: 14,091, `vocab_data`: 7,230, `meiiie/Tatoeba`: 1,679); `exampleJpVi` (`kotojp-cleanroom`: 11,050, `vocab_data`: 7,426, `meiiie/Tatoeba`: 4,168, `grammar_n5_n1`: 204, `reading_n5_n1`: 152); 18,068 Kanjium pitch accents; 452 Gairaigo origins.
- `data/kanji_joyo.json.gz` (**927.8 KB**, 2,136 Jōyō Kanji): `hanviet` (`neko_kanji`: 1,903, `hanviet_overrides`: 164, `kanjidic_vn`: 69); `meaningVi` (`orme-jp`: 2,136); `strokePaths` (`kanjivg`: 2,136).
- `data/grammar_n5_n1.json.gz` (**69.9 KB**, 450 patterns) & `data/reading_n5_n1.json.gz` (**41.9 KB**, 50 passages / 112 MCQs).

---

## 2. Algorithms & Scheduling (MIT License)

### FSRS v5 (Free Spaced Repetition Scheduler)
- **Source:** https://github.com/open-spaced-repetition/fsrs4anki
- **License:** MIT License
- **Usage:** Default FSRS v5 19-weight parameters and memory-stability scheduling formulas implemented in `kotojp-core/src/fsrs.rs`.

---

## 3. Embedded Fonts & Iconography

### SIL Open Font License 1.1 (OFL-1.1)
- **Be Vietnam Pro** — https://github.com/bettergui/BeVietnamPro — Embedded in `kotojp-ui/assets/fonts/` for crisp Vietnamese UI typography and diacritic alignment.
- **Noto Sans JP** — https://github.com/notofonts/noto-cjk — Embedded in `kotojp-ui/assets/fonts/` for complete Hiragana, Katakana, and Kanji rendering.

### ISC License
- **Lucide-compatible UI Icon Geometry** — https://lucide.dev — Minimalist 24×24 `2px` rounded-stroke UI icons in `shared-design/icons/` loaded directly as GPU SVGs via `KotoAssets` (`AssetSource`) in `kotojp-ui/src/assets.rs` and Android VectorDrawables in `appandroid-kt/`.

---

## 4. Dictionary, Kanji & Corpus Datasets (Separated by License)

### MIT License
- **`elzup/jlpt-word-list`** — https://github.com/elzup/jlpt-word-list — JLPT N5–N1 level tags.
- **`meiiie/hoc-tieng-nhat`** (incl. **`neko_kanji`**) — https://github.com/meiiie/hoc-tieng-nhat — N5–N1 Vietnamese vocabulary glosses and Hán Việt Kanji readings (`neko_kanji`, used in `data/vocab_data.json.gz`, `data/dict_core.json.gz`, and `data/kanji_joyo.json.gz`; upstream example sentences sourced from Tatoeba under CC BY 2.0 FR).
- **`trungnt2910/KanjiDictVN`** (**`kanjidic_vn`**) — https://github.com/trungnt2910/KanjiDictVN — Hán Nôm Kanji glosses, radicals, and Hán Việt readings (used in `data/vocab_data.json.gz`, `data/dict_core.json.gz`, and `data/kanji_joyo.json.gz`).

### Creative Commons Attribution-ShareAlike 4.0 (CC-BY-SA 4.0)
- **EDRDG JMdict & KANJIDIC2** (via `jmdict-simplified` & `kanji-data`)
  - https://www.edrdg.org/wiki/index.php/JMdict-EDICT_Dictionary_Project
  - https://github.com/scriptin/jmdict-simplified
  - https://github.com/davidluzgouveia/kanji-data
  - Usage: Common N5–N1 Japanese vocabulary, English glosses, POS tags, Gairaigo origins, and 2,136 Jōyō Kanji metadata in `data/dict_core.json.gz` and `data/kanji_joyo.json.gz`.
- **Kanjium Pitch Accent Data** — https://github.com/mifunetoshiro/kanjium — Pitch accent downstep positions compiled into `data/dict_core.json.gz`.
- **`orme-jp/jlpt-kanji`** — https://github.com/orme-jp/jlpt-kanji — Vietnamese Kanji meanings in `data/kanji_joyo.json.gz`.

### Creative Commons Attribution-ShareAlike 3.0 Unported (CC-BY-SA 3.0)
- **KanjiVG (Stroke Order SVG Data)** — https://github.com/KanjiVG/kanjivg — Author: Ulrich Apel and KanjiVG contributors. Ordered stroke SVG path geometry for all 2,136 Jōyō Kanji embedded in `data/kanji_joyo.json.gz` and rendered interactively offline on Desktop (GPUI `PathBuilder`) and Android (Compose `Canvas`).

### Creative Commons Attribution 2.0 France (CC BY 2.0 FR)
- **Tatoeba Project** — https://tatoeba.org — Japanese–Vietnamese example sentence pairs distributed via `meiiie/hoc-tieng-nhat` and matched into `data/vocab_data.json.gz` and `data/dict_core.json.gz`.

#### Strict Open-License Default Build & Removed Sources
Strict open-license mode is the **default** in `scripts/build-dictionary-pack.py` and `scripts/build-vocab-curriculum.py` (using only MIT, CC-BY-SA 4.0, CC-BY-SA 3.0, and CC BY 2.0 FR upstream datasets together with the MIT `data/cleanroom_vi_overrides.json.gz` overlay). Previously used ambiguous-license sources — **`vanvuvuong/hanviet.json`**, **`jdict`**, and **`javidic`** — have been **100% removed** from every canonical pack (including `data/vocab_data.json.gz`, `data/dict_core.json.gz`, and `data/kanji_joyo.json.gz`). The `--strict-open-license` flag remains accepted for compatibility, and both builds and `--verify` enforce SHA-256 + `entryCount` sidecar integrity (`*.provenance.json`) and 100% provenance coverage.

---

## 5. Core Frameworks & Libraries

- **Rust (`kotojp-core`, `kotojp-ui`, `apppc-rs`)**:
  - `gpui` / `gpui_platform` (Apache-2.0, Zed Industries), `gpui-component` (Apache-2.0, Longbridge)
  - `uniffi` (MPL-2.0), `dwrote` (MPL-2.0), `symphonia` (MPL-2.0, transitive via `rodio`)
  - `rusqlite` + bundled SQLite3 FTS5 (MIT / Public Domain)
  - `ed25519-dalek` (BSD-3-Clause), `rustls` (Apache-2.0 OR ISC OR MIT)
  - `zip` (MIT), `winres` (MIT)
  - `serde` / `serde_json`, `rand`, `flate2`, `aes-gcm`, `base64`, `qrcode`, `tokio`, `tokio-rustls`, `rcgen`, `async-channel`, `rfd`, `reqwest`, `sha2`, `rodio`, `futures-util`, `libc`, `windows`, `windows-core` (MIT OR Apache-2.0)
- **Android (`appandroid-kt`)**: Kotlin, Jetpack Compose, AndroidX Material 3, Lifecycle Compose, WorkManager, Glance AppWidget, AndroidX CameraX (`camera-core`, `camera-camera2`, `camera-lifecycle`, `camera-view`) (Apache-2.0), ZXing Core (`com.google.zxing:core`, Apache-2.0), EdDSA (`net.i2p.crypto:eddsa`, CC0, `sideload` flavor), Java Native Access / JNA (LGPL-2.1 OR Apache-2.0).
