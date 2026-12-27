# Third-Party Notices & Attributions

KotoJP incorporates or derives from the following open-source projects and fonts.
All original source code in this repository is licensed under the MIT License (see `LICENSE`),
while bundled fonts and third-party libraries remain subject to their respective licenses.

---

## 1. Algorithms & Scheduling

### FSRS v5 (Free Spaced Repetition Scheduler)
- **Source:** https://github.com/open-spaced-repetition/fsrs4anki
- **License:** MIT License
- **Usage:** Default FSRS v5 19-weight parameters and memory-stability scheduling formulas implemented in `kotojp-core/src/fsrs.rs`.

---

## 2. Embedded Fonts & Iconography

### Be Vietnam Pro
- **Source:** https://github.com/bettergui/BeVietnamPro
- **License:** SIL Open Font License 1.1 (OFL-1.1)
- **Usage:** Embedded in `kotojp-ui/assets/fonts/` for crisp Vietnamese UI typography and diacritic alignment.

### Noto Sans JP
- **Source:** https://github.com/notofonts/noto-cjk
- **License:** SIL Open Font License 1.1 (OFL-1.1)
- **Usage:** Embedded in `kotojp-ui/assets/fonts/` for complete Hiragana, Katakana, and Kanji rendering.

### Lucide-compatible UI Icon Geometry
- **Source:** https://lucide.dev
- **License:** ISC License
- **Usage:** Minimalist 24×24 `2px` rounded-stroke UI icons in `shared-design/icons/` loaded directly as GPU SVGs via `KotoAssets` (`AssetSource`) in `kotojp-ui/src/assets.rs` and Android VectorDrawables in `appandroid-kt/`.

### Kanjium Pitch Accent Data
- **Source:** https://github.com/mifunetoshiro/kanjium
- **License:** CC-BY-SA 4.0
- **Usage:** Pitch accent downstep positions compiled into `data/dict_core.json.gz`.

### EDRDG JMdict & KANJIDIC2 (via `jmdict-simplified` & `kanji-data`)
- **Sources:**
  - https://www.edrdg.org/wiki/index.php/JMdict-EDICT_Dictionary_Project
  - https://github.com/scriptin/jmdict-simplified
  - https://github.com/davidluzgouveia/kanji-data
- **License:** Creative Commons Attribution-ShareAlike 4.0 (CC-BY-SA 4.0)
- **Usage:** Common N5–N1 Japanese vocabulary, English glosses, POS tags, Gairaigo origins, and 2,136 Jōyō Kanji metadata bundled in `data/dict_core.json.gz` and `data/kanji_joyo.json.gz`.

### KanjiVG (Stroke Order SVG Data)
- **Source:** https://github.com/KanjiVG/kanjivg
- **Author:** Ulrich Apel and KanjiVG contributors
- **License:** Creative Commons Attribution-ShareAlike 3.0 Unported (CC-BY-SA 3.0)
- **Usage:** Ordered stroke SVG path geometry for all 2,136 Jōyō Kanji embedded in `data/kanji_joyo.json.gz` and rendered interactively offline on Desktop (GPUI `PathBuilder`) and Android (Compose `Canvas`).

### JLPT Word Lists, Vietnamese Glosses & Sino-Vietnamese Hán Việt Mappings
- **Sources:**
  - https://github.com/elzup/jlpt-word-list (MIT)
  - https://github.com/meiiie/hoc-tieng-nhat (MIT; N5–N1 Vietnamese glosses & Tatoeba CC BY 2.0 FR example sentences)
  - https://github.com/vimitan/tu-dien-nhat-viet-yomitan (Hoang8F JDict & JaViDic Vietnamese definitions)
  - https://github.com/orme-jp/jlpt-kanji (CC-BY-SA 4.0; Vietnamese Kanji meanings)
  - https://github.com/trungnt2910/KanjiDictVN (MIT; Hán Nôm Kanji glosses, radicals & Hán Việt readings)
  - https://github.com/vanvuvuong/japanese_anki_generator (`hanviet.json`)
  - https://tatoeba.org (CC BY 2.0 FR; Japanese–Vietnamese example sentence pairs)
- **Usage:** Expanded N5/N4/N3 curriculum (`data/vocab_data.json`), 23,000-entry Vietnamese–Japanese dictionary (`data/dict_core.json.gz`), and 2,136 Jōyō Kanji metadata (`data/kanji_joyo.json.gz`) compiled reproducibly by `scripts/build-vocab-curriculum.py` and `scripts/build-dictionary-pack.py`.

---

## 3. Core Frameworks & Libraries

- **Rust (`kotojp-core`, `kotojp-ui`, `apppc-rs`)**: `gpui` / `gpui_platform` (Apache-2.0, Zed Industries), `gpui-component` (Apache-2.0, Longbridge), `rusqlite` + bundled SQLite3 FTS5 (MIT / Public Domain), `uniffi` (MPL-2.0), `serde` / `serde_json` (MIT/Apache-2.0), `thiserror` (MIT/Apache-2.0), `rand` (MIT/Apache-2.0), `flate2` / `aes-gcm` / `base64` / `qrcode` / `tokio` (MIT/Apache-2.0), `async-channel` / `rfd` (MIT/Apache-2.0), `reqwest` / `ed25519-dalek` / `zip` / `sha2` / `semver` (MIT/Apache-2.0).
- **Android (`appandroid-kt`)**: Kotlin, Jetpack Compose, AndroidX Material 3, Lifecycle Compose, WorkManager, Glance AppWidget, AndroidX CameraX (`camera-core`, `camera-camera2`, `camera-lifecycle`, `camera-view`) (Apache-2.0), ZXing Core (`com.google.zxing:core`, Apache-2.0), EdDSA (`net.i2p.crypto:eddsa`, CC0), Java Native Access / JNA (LGPL-2.1 OR Apache-2.0).
