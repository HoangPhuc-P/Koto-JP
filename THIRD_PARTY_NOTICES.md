# Third-Party Notices & Attributions

KotoJP incorporates or derives from the following open-source projects, datasets, and fonts.
All original source code and original KotoJP-authored curriculum assets in this repository are licensed under the MIT License (see `LICENSE`), while bundled fonts, third-party libraries, and upstream datasets remain subject to their respective licenses below.

---

## 1. Original KotoJP-Authored Content (MIT License)

- **JLPT N5–N1 Grammar Pack (`data/grammar_n5_n1.json.gz`)** — Built by `scripts/build-grammar-pack.py`. Contains 450 original Vietnamese-explained JLPT grammar patterns (N5: 80, N4: 85, N3: 105, N2: 100, N1: 80) with dual JP/VI examples and contextual `blankPromptJp` cloze prompts.
- **JLPT N5–N1 Dokkai Reading Pack (`data/reading_n5_n1.json.gz`)** — Built by `scripts/build-reading-pack.py`. Contains 50 original offline reading comprehension passages (10 per level N5–N1) with inline furigana, Vietnamese translations, key vocabulary lists, and 112 multiple-choice comprehension questions with Vietnamese explanations.
- **Curated N3 Curriculum Core (807 entries inside `data/vocab_data.json.gz`)** — Original KotoJP-curated N3 lessons with preserved stable IDs.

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
- **`meiiie/hoc-tieng-nhat`** — https://github.com/meiiie/hoc-tieng-nhat — N5–N1 Vietnamese vocabulary glosses (upstream example sentences sourced from Tatoeba under CC BY 2.0 FR).
- **`trungnt2910/KanjiDictVN`** — https://github.com/trungnt2910/KanjiDictVN — Hán Nôm Kanji glosses, radicals, and Hán Việt readings.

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

### Supplemental Vietnamese Gloss / Example Sources (Default Full Build Only)
- **`vimitan/tu-dien-nhat-viet-yomitan`** (Hoang8F JDict & JaViDic Vietnamese definitions and JaViDic JP–VI example sentences) — https://github.com/vimitan/tu-dien-nhat-viet-yomitan — Used in the default full 23,000-entry `data/dict_core.json.gz` build for broader Vietnamese coverage and example sentences. These archives carry unclear upstream redistribution terms.
- **`vanvuvuong/japanese_anki_generator`** (`hanviet.json`) — https://github.com/vanvuvuong/japanese_anki_generator — Fallback Sino-Vietnamese reading table (supplemented by curated `HANVIET_OVERRIDES` and MIT `KanjiDictVN`).

#### Strict Open-License Build Option (`--strict-open-license`)
To build a dictionary pack containing **only** MIT, CC-BY-SA 4.0, CC-BY-SA 3.0, and CC BY 2.0 FR sources (strictly excluding `jdict.zip` and `javidic.zip` definitions and examples), pass `--strict-open-license`:

```sh
python scripts/build-dictionary-pack.py --strict-open-license
```

You can also specify `--output <path>` to write a strict build to a separate file without overwriting the default `data/dict_core.json.gz`. Both default and strict builds print a full `[PROVENANCE]` source breakdown for `meaningVi` and `exampleJp/Vi`.

---

## 5. Core Frameworks & Libraries

- **Rust (`kotojp-core`, `kotojp-ui`, `apppc-rs`)**: `gpui` / `gpui_platform` (Apache-2.0, Zed Industries), `gpui-component` (Apache-2.0, Longbridge), `rusqlite` + bundled SQLite3 FTS5 (MIT / Public Domain), `uniffi` (MPL-2.0), `serde` / `serde_json` (MIT/Apache-2.0), `thiserror` (MIT/Apache-2.0), `rand` (MIT/Apache-2.0), `flate2` / `aes-gcm` / `base64` / `qrcode` / `tokio` (MIT/Apache-2.0), `async-channel` / `rfd` (MIT/Apache-2.0), `reqwest` / `ed25519-dalek` / `zip` / `sha2` / `semver` (MIT/Apache-2.0).
- **Android (`appandroid-kt`)**: Kotlin, Jetpack Compose, AndroidX Material 3, Lifecycle Compose, WorkManager, Glance AppWidget, AndroidX CameraX (`camera-core`, `camera-camera2`, `camera-lifecycle`, `camera-view`) (Apache-2.0), ZXing Core (`com.google.zxing:core`, Apache-2.0), EdDSA (`net.i2p.crypto:eddsa`, CC0), Java Native Access / JNA (LGPL-2.1 OR Apache-2.0).
