use super::{map_vocab_row, normalize_jlpt_filter, Database};
use crate::deinflect;
use crate::error::KotoJpError;
use crate::japanese::{
    is_kana_char, is_kanji_char, katakana_to_hiragana, strip_vietnamese_diacritics,
};
use crate::models::{QuizQuestion, VocabEntry};
use rand::seq::SliceRandom;
use rand::thread_rng;
use rusqlite::params_from_iter;
use rusqlite::types::Value;
use std::collections::HashSet;

fn normalize_word_type_bucket(wt: &str) -> String {
    let lower = strip_vietnamese_diacritics(wt.trim());
    if lower.is_empty() {
        return String::new();
    }
    if lower.contains("dong tu")
        || lower.contains("verb")
        || lower.starts_with("v1")
        || lower.starts_with("v5")
        || lower == "vs"
    {
        return "verb".to_string();
    }
    if lower.contains("tinh tu") || lower.contains("adj") {
        return "adj".to_string();
    }
    if lower.contains("danh tu") || lower.contains("noun") {
        return "noun".to_string();
    }
    if lower.contains("pho tu") || lower.contains("adv") {
        return "adv".to_string();
    }
    lower
}

/// Partition distractors so same `word_type` and similar length are preferred before falling back.
fn order_smart_distractors<'a, F>(
    target: &VocabEntry,
    pool: &'a [VocabEntry],
    field_fn: F,
    rng: &mut impl rand::Rng,
) -> Vec<&'a VocabEntry>
where
    F: Fn(&VocabEntry) -> &str,
{
    let target_bucket = normalize_word_type_bucket(&target.word_type);
    let target_len = field_fn(target).trim().chars().count() as isize;

    let mut tier0: Vec<&VocabEntry> = Vec::new(); // same word_type + similar length
    let mut tier1: Vec<&VocabEntry> = Vec::new(); // same word_type
    let mut tier2: Vec<&VocabEntry> = Vec::new(); // similar length
    let mut tier3: Vec<&VocabEntry> = Vec::new(); // fallback

    for cand in pool {
        if cand.id == target.id {
            continue;
        }
        let same_type = !target_bucket.is_empty()
            && normalize_word_type_bucket(&cand.word_type) == target_bucket;
        let cand_len = field_fn(cand).trim().chars().count() as isize;
        let similar_len = (cand_len - target_len).abs() <= 2;

        match (same_type, similar_len) {
            (true, true) => tier0.push(cand),
            (true, false) => tier1.push(cand),
            (false, true) => tier2.push(cand),
            (false, false) => tier3.push(cand),
        }
    }

    tier0.shuffle(rng);
    tier1.shuffle(rng);
    tier2.shuffle(rng);
    tier3.shuffle(rng);

    let mut out = Vec::with_capacity(pool.len());
    out.extend(tier0);
    out.extend(tier1);
    out.extend(tier2);
    out.extend(tier3);
    out
}

impl Database {
    pub(crate) fn load_quiz_pool(
        &self,
        jlpt_level: Option<&str>,
        lesson_filter: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        let mut sql = String::from(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE 1=1 ",
        );
        let mut bind: Vec<Value> = Vec::new();
        if lesson_filter != -1 {
            sql.push_str(" AND v.lesson = ? ");
            bind.push(Value::Integer(lesson_filter as i64));
        }
        if let Some(lvl) = jlpt_level {
            sql.push_str(" AND v.level = ? ");
            bind.push(Value::Text(lvl.to_string()));
        }
        sql.push_str(" ORDER BY RANDOM() LIMIT ?");
        bind.push(Value::Integer(limit as i64));

        let mut stmt = self.conn.prepare(&sql)?;
        let mut out = Vec::new();
        let rows = stmt.query_map(params_from_iter(bind.iter()), map_vocab_row)?;
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn generate_quiz(
        &self,
        lesson_filter: i32,
        mode: &str,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.generate_quiz_by_level("", lesson_filter, mode, count)
    }

    pub fn generate_quiz_by_level(
        &self,
        jlpt_level: &str,
        lesson_filter: i32,
        mode: &str,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        let want = count.clamp(1, 50) as usize;
        let level_opt = normalize_jlpt_filter(jlpt_level);
        // Sample randomly across the entire vocab table (all words across N5–N1, not just first 1,000).
        let sample_size = (want * 6).max(200) as i32;
        let pool = self.load_quiz_pool(level_opt, lesson_filter, sample_size)?;
        let all_pool = if pool.len() < 4 {
            let level_pool = if lesson_filter != -1 && level_opt.is_some() {
                self.load_quiz_pool(level_opt, -1, sample_size)?
            } else {
                Vec::new()
            };
            if level_pool.len() >= 4 {
                level_pool
            } else {
                self.load_quiz_pool(None, -1, sample_size)?
            }
        } else {
            pool.clone()
        };
        if pool.is_empty() || all_pool.len() < 4 {
            return Ok(vec![]);
        }

        let mut rng = thread_rng();
        let mut candidates = pool.clone();
        candidates.shuffle(&mut rng);

        let mut questions = Vec::new();
        for target in candidates {
            if questions.len() >= want {
                break;
            }

            match mode {
                "reading" => {
                    let distractors = order_smart_distractors(
                        &target,
                        &all_pool,
                        |v| v.hiragana.as_str(),
                        &mut rng,
                    );
                    let Some((opts, idx)) = build_unique_options(
                        &target.hiragana,
                        distractors.iter().map(|d| d.hiragana.as_str()),
                        &mut rng,
                    ) else {
                        continue;
                    };
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "reading".to_string(),
                        prompt: target.kanji.clone(),
                        sub_prompt: if target.hanviet.is_empty() {
                            String::new()
                        } else {
                            format!("Hán Việt: {}", target.hanviet)
                        },
                        correct_answer: target.hiragana.trim().to_string(),
                        options: opts,
                        correct_index: idx,
                        hint: target.meaning.clone(),
                    });
                }
                "fill_blank" => {
                    let Some(blanked) = make_fill_blank_sentence(&target) else {
                        continue;
                    };
                    let distractors =
                        order_smart_distractors(&target, &all_pool, |v| v.kanji.as_str(), &mut rng);
                    let Some((opts, idx)) = build_unique_options(
                        &target.kanji,
                        distractors.iter().map(|d| d.kanji.as_str()),
                        &mut rng,
                    ) else {
                        continue;
                    };
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "fill_blank".to_string(),
                        prompt: blanked,
                        sub_prompt: target.example_vi.clone(),
                        correct_answer: target.kanji.trim().to_string(),
                        options: opts,
                        correct_index: idx,
                        hint: if target.hanviet.is_empty() {
                            target.hiragana.clone()
                        } else {
                            format!("{} ({})", target.hiragana, target.hanviet)
                        },
                    });
                }
                "listening" => {
                    let distractors = order_smart_distractors(
                        &target,
                        &all_pool,
                        |v| v.meaning.as_str(),
                        &mut rng,
                    );
                    let Some((opts, idx)) = build_unique_options(
                        &target.meaning,
                        distractors.iter().map(|d| d.meaning.as_str()),
                        &mut rng,
                    ) else {
                        continue;
                    };
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "listening".to_string(),
                        prompt: target.hiragana.clone(),
                        sub_prompt: target.kanji.clone(),
                        correct_answer: target.meaning.trim().to_string(),
                        options: opts,
                        correct_index: idx,
                        hint: target.hanviet.clone(),
                    });
                }
                _ => {
                    let distractors = order_smart_distractors(
                        &target,
                        &all_pool,
                        |v| v.meaning.as_str(),
                        &mut rng,
                    );
                    let Some((opts, idx)) = build_unique_options(
                        &target.meaning,
                        distractors.iter().map(|d| d.meaning.as_str()),
                        &mut rng,
                    ) else {
                        continue;
                    };
                    let sub_prompt = if target.hanviet.is_empty() {
                        target.hiragana.clone()
                    } else {
                        format!("{} · {}", target.hiragana, target.hanviet)
                    };
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "meaning".to_string(),
                        prompt: target.kanji.clone(),
                        sub_prompt,
                        correct_answer: target.meaning.trim().to_string(),
                        options: opts,
                        correct_index: idx,
                        hint: target.example_jp.clone(),
                    });
                }
            }
        }
        Ok(questions)
    }
}

pub(crate) fn build_unique_options<'a>(
    correct: &str,
    candidates: impl Iterator<Item = &'a str>,
    rng: &mut impl rand::Rng,
) -> Option<(Vec<String>, i32)> {
    let correct_trimmed = correct.trim();
    if correct_trimmed.is_empty() {
        return None;
    }
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(correct_trimmed.to_string());
    let mut opts = Vec::with_capacity(4);
    for c in candidates {
        let trimmed = c.trim();
        if trimmed.is_empty() {
            continue;
        }
        if seen.insert(trimmed.to_string()) {
            opts.push(trimmed.to_string());
            if opts.len() == 3 {
                break;
            }
        }
    }
    if opts.len() < 3 {
        return None;
    }
    opts.push(correct_trimmed.to_string());
    opts.shuffle(rng);
    let idx = opts.iter().position(|x| x == correct_trimmed)? as i32;
    Some((opts, idx))
}

fn is_hiragana(c: char) -> bool {
    let u = c as u32;
    (0x3041..=0x3096).contains(&u) || c == 'ー'
}

fn is_stop_char(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '。' | '、'
                | '！'
                | '？'
                | '!'
                | '?'
                | '.'
                | ','
                | '「'
                | '」'
                | '『'
                | '』'
                | '（'
                | '）'
                | '('
                | ')'
                | '・'
                | '：'
                | ':'
                | '；'
                | ';'
                | '…'
                | '〜'
                | '～'
        )
}

const TRAILING_PARTICLES: &[&str] = &[
    "けれども",
    "けれど",
    "ながら",
    "ばかり",
    "くらい",
    "ぐらい",
    "だけ",
    "まで",
    "から",
    "ので",
    "のに",
    "けど",
    "けども",
    "って",
    "とは",
    "には",
    "では",
    "でも",
    "とか",
    "など",
    "より",
    "しか",
    "こそ",
    "さえ",
    "は",
    "が",
    "を",
    "に",
    "で",
    "と",
    "も",
    "へ",
    "や",
    "か",
    "よ",
    "ね",
    "な",
    "わ",
    "の",
];

/// Given a match starting at `byte_start` of length `stem_len` inside `sentence`, extend over
/// conjugated hiragana okurigana while stopping before punctuation or trailing particles.
fn replace_conjugated_span(sentence: &str, byte_start: usize, stem_len: usize) -> String {
    let after_start = byte_start + stem_len;
    let tail = &sentence[after_start..];
    let mut hira_end = 0usize;
    for (idx, ch) in tail.char_indices() {
        if is_hiragana(ch) && !is_stop_char(ch) {
            hira_end = idx + ch.len_utf8();
        } else {
            break;
        }
    }

    let mut okuri = &tail[..hira_end];
    // Strip trailing sentence/clause particles attached after the conjugated verb/adjective.
    // Loop at most twice (e.g. `ますからね` -> strip `ね` -> strip `から`).
    for _ in 0..2 {
        let mut stripped = false;
        for &p in TRAILING_PARTICLES {
            if let Some(prefix) = okuri.strip_suffix(p) {
                // Never strip `で` from godan te-forms like `読んで` or `泳いで`.
                if p == "で" && (prefix.ends_with('ん') || prefix.ends_with('い')) {
                    continue;
                }
                // Keep at least 1 char of conjugation if we only matched a 1-char stem.
                if !prefix.is_empty() {
                    okuri = prefix;
                    stripped = true;
                    break;
                }
            }
        }
        if !stripped {
            break;
        }
    }

    let end_byte = after_start + okuri.len();
    let mut out = String::with_capacity(sentence.len() + 16);
    out.push_str(&sentence[..byte_start]);
    out.push_str("（＿＿＿）");
    out.push_str(&sentence[end_byte..]);
    out
}

/// Valid initial okurigana chars for conjugated forms of a word ending with `ending_char`.
fn conjugated_initial_chars(first_okuri: char, last_char: char) -> &'static [char] {
    if first_okuri == last_char {
        match last_char {
            'う' => &['う', 'い', 'わ', 'え', 'お', 'っ'],
            'く' => &['く', 'き', 'か', 'け', 'こ', 'い', 'っ'],
            'ぐ' => &['ぐ', 'ぎ', 'が', 'げ', 'ご', 'い'],
            'す' => &['す', 'し', 'さ', 'せ', 'そ'],
            'つ' => &['つ', 'ち', 'た', 'て', 'と', 'っ'],
            'ぬ' => &['ぬ', 'に', 'な', 'ね', 'の', 'ん'],
            'ぶ' => &['ぶ', 'び', 'ば', 'べ', 'ぼ', 'ん'],
            'む' => &['む', 'み', 'ま', 'め', 'も', 'ん'],
            'る' => &[
                'る', 'り', 'ら', 'れ', 'ろ', 'っ', 'ま', 'た', 'て', 'な', 'よ', 'さ', 'こ', 'き',
            ],
            'い' => &['い', 'く', 'か', 'け', 'さ', 'そ', 'っ'],
            _ => &[],
        }
    } else {
        &[]
    }
}

/// Extract clean surface variants from a kanji/hiragana entry (stripping `〜`, parenthetical notes,
/// splitting on `/`, `・`, `；`).
fn surface_variants(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return out;
    }
    let push_uniq = |out: &mut Vec<String>, s: String| {
        let t = s.trim().to_string();
        if !t.is_empty() && !out.contains(&t) {
            out.push(t);
        }
    };

    push_uniq(&mut out, trimmed.to_string());
    let cleaned = trimmed.replace(['〜', '～', '~'], "");
    push_uniq(&mut out, cleaned.clone());

    for part in cleaned.split(['/', '／', '・', '、', ',']) {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        push_uniq(&mut out, p.to_string());
        if let Some(pos) = p.find(['（', '(', '〔', '[']) {
            push_uniq(&mut out, p[..pos].to_string());
        }
        // Handle na-adjectives / suru-verbs / no-adjectives
        if let Some(base) = p.strip_suffix("する") {
            if !base.is_empty() {
                push_uniq(&mut out, base.to_string());
            }
        }
        if let Some(base) = p.strip_suffix('な') {
            if base.chars().count() >= 2 {
                push_uniq(&mut out, base.to_string());
            }
        }
        if let Some(base) = p.strip_suffix('の') {
            if base.chars().count() >= 2 {
                push_uniq(&mut out, base.to_string());
            }
        }
    }
    out
}

fn find_kanji_stem_match(sentence: &str, surface: &str) -> Option<(usize, usize)> {
    let kanji_prefix: String = surface.chars().take_while(|c| is_kanji_char(*c)).collect();
    let k_count = kanji_prefix.chars().count();
    if k_count == 0 {
        return None;
    }
    let rest = &surface[kanji_prefix.len()..];
    let first_okuri = rest.chars().next();
    let last_char = rest.chars().last();

    let mut search_from = 0usize;
    while let Some(rel_pos) = sentence[search_from..].find(&kanji_prefix) {
        let abs_pos = search_from + rel_pos;
        let after_pos = abs_pos + kanji_prefix.len();
        let next_ch = sentence[after_pos..].chars().next();

        if k_count >= 2 {
            // Multi-kanji stem (e.g. `勉強` from `勉強する`, `約束`, `大切`):
            // Avoid splitting a longer kanji compound if immediately followed by another kanji
            // UNLESS no better match exists.
            if next_ch.map(|c| !is_kanji_char(c)).unwrap_or(true) {
                return Some((abs_pos, kanji_prefix.len()));
            }
        } else if let (Some(fo), Some(lc), Some(nc)) = (first_okuri, last_char, next_ch) {
            // 1-kanji stem with okurigana (e.g. `食べる`, `行く`, `高い`, `来る`):
            // Require following char in sentence to be hiragana matching either `first_okuri`
            // or a valid conjugated initial char for that ending.
            if is_hiragana(nc) {
                let valid_chars = conjugated_initial_chars(fo, lc);
                if nc == fo || valid_chars.contains(&nc) {
                    return Some((abs_pos, kanji_prefix.len()));
                }
            }
        }
        search_from = after_pos;
    }

    // Fallback for multi-kanji stems even inside compounds (e.g. `学校` in `小学校`)
    if k_count >= 2 {
        if let Some(pos) = sentence.find(&kanji_prefix) {
            return Some((pos, kanji_prefix.len()));
        }
    }
    None
}

fn find_hiragana_stem_match(sentence: &str, hira: &str) -> Option<(usize, usize)> {
    let chars: Vec<char> = hira.chars().collect();
    if chars.len() < 2 {
        return None;
    }
    let last = *chars.last()?;

    // Strip `する`
    if let Some(base) = hira.strip_suffix("する") {
        if base.chars().count() >= 2 {
            if let Some(pos) = sentence.find(base) {
                return Some((pos, base.len()));
            }
        }
    }

    // Verb / i-adjective stem: drop last char when stem >= 2 chars
    let valid_endings = conjugated_initial_chars(last, last);
    if !valid_endings.is_empty() && chars.len() >= 3 {
        let stem: String = chars[..chars.len() - 1].iter().collect();
        let mut search_from = 0usize;
        while let Some(rel) = sentence[search_from..].find(&stem) {
            let abs = search_from + rel;
            let after = abs + stem.len();
            if let Some(nc) = sentence[after..].chars().next() {
                if valid_endings.contains(&nc) {
                    return Some((abs, stem.len()));
                }
            }
            search_from = after;
        }
    }

    // Ichidan / stem with 1 char (e.g. `みる` -> `み` + `ます`/`た`/`て`) — check explicit polite/past tails
    if chars.len() == 2 && last == 'る' {
        let stem_ch = chars[0];
        for tail in [
            "ます",
            "ました",
            "ません",
            "て",
            "た",
            "ない",
            "られる",
            "よう",
        ] {
            let probe = format!("{stem_ch}{tail}");
            if let Some(pos) = sentence.find(&probe) {
                return Some((pos, probe.len()));
            }
        }
    }

    None
}

fn find_deinflected_token_match(
    sentence: &str,
    target_bases: &HashSet<String>,
) -> Option<(usize, usize)> {
    // Scan contiguous Japanese (kanji + kana) chunks in sentence, test substrings via deinflect.
    let mut idx = 0usize;
    let bytes = sentence.as_bytes();
    while idx < bytes.len() {
        let ch = sentence[idx..].chars().next()?;
        if !(is_kanji_char(ch) || is_kana_char(ch)) {
            idx += ch.len_utf8();
            continue;
        }
        let start = idx;
        while idx < bytes.len() {
            let Some(c) = sentence[idx..].chars().next() else {
                break;
            };
            if is_kanji_char(c) || is_kana_char(c) {
                idx += c.len_utf8();
            } else {
                break;
            }
        }
        let chunk = &sentence[start..idx];
        let char_offsets: Vec<usize> = chunk.char_indices().map(|(o, _)| o).collect();
        for &s_off in &char_offsets {
            let sub = &chunk[s_off..];
            // Try longest prefix up to 10 chars
            for (ci, (o, c)) in sub.char_indices().enumerate() {
                if ci >= 10 {
                    break;
                }
                let sub_end = o + c.len_utf8();
                if ci < 1 {
                    continue;
                }
                let token = &sub[..sub_end];
                for cand in deinflect::deinflect(token) {
                    if target_bases.contains(&cand.base_form) {
                        return Some((start + s_off, token.len()));
                    }
                }
            }
        }
    }
    None
}

/// Replace the target vocabulary word (exact, conjugated kanji stem, hiragana, or deinflected form)
/// inside `target.example_jp` with `（＿＿＿）`.
pub fn make_fill_blank_sentence(target: &VocabEntry) -> Option<String> {
    let sentence = target.example_jp.trim();
    if sentence.is_empty() {
        return None;
    }

    let kanji_variants = surface_variants(&target.kanji);
    let hira_variants = surface_variants(&target.hiragana);

    // (a) Exact kanji (or cleaned variant) match
    for kv in &kanji_variants {
        if sentence.contains(kv.as_str()) {
            // Only extend over a conjugated suru tail when `kv` is actually the stem of a
            // `〜する` form (not an unrelated `/`-split or parenthetical-stripped word).
            let is_suru_stem = kanji_variants.iter().any(|cand| {
                cand.strip_suffix("する") == Some(kv.as_str())
                    && !cand.contains(['/', '／', '・', '（', '('])
            });
            if is_suru_stem {
                if let Some(pos) = sentence.find(kv.as_str()) {
                    let after = &sentence[pos + kv.len()..];
                    if ["し", "す", "さ", "せ"]
                        .iter()
                        .any(|p| after.starts_with(p))
                    {
                        return Some(replace_conjugated_span(sentence, pos, kv.len()));
                    }
                }
            }
            return Some(sentence.replacen(kv.as_str(), "（＿＿＿）", 1));
        }
    }

    // (b) Kanji stem (>=1 char) + conjugated okurigana tail
    for kv in &kanji_variants {
        if let Some((pos, len)) = find_kanji_stem_match(sentence, kv) {
            return Some(replace_conjugated_span(sentence, pos, len));
        }
    }

    // (c) Exact hiragana (or katakana-folded) match
    for hv in &hira_variants {
        if sentence.contains(hv.as_str()) {
            return Some(sentence.replacen(hv.as_str(), "（＿＿＿）", 1));
        }
    }
    let sentence_hira = katakana_to_hiragana(sentence);
    for hv in &hira_variants {
        let hv_hira = katakana_to_hiragana(hv);
        if !hv_hira.is_empty() && sentence_hira.contains(hv_hira.as_str()) {
            // Byte-aligned replacement when char counts match (katakana <-> hiragana are both 3 UTF-8 bytes)
            if sentence_hira.len() == sentence.len() {
                if let Some(pos) = sentence_hira.find(hv_hira.as_str()) {
                    let end = pos + hv_hira.len();
                    if sentence.is_char_boundary(pos) && sentence.is_char_boundary(end) {
                        let mut out = String::with_capacity(sentence.len() + 16);
                        out.push_str(&sentence[..pos]);
                        out.push_str("（＿＿＿）");
                        out.push_str(&sentence[end..]);
                        return Some(out);
                    }
                }
            }
        }
    }

    // (d) Hiragana stem of verbs / i-adjectives matching in example_jp
    for hv in &hira_variants {
        let hv_hira = katakana_to_hiragana(hv);
        if let Some((pos, len)) = find_hiragana_stem_match(sentence, &hv_hira) {
            return Some(replace_conjugated_span(sentence, pos, len));
        }
    }

    // (e) Deinflect-based token match (handles irregulars like いい->よかった, くる->きた, する->した)
    let mut base_set: HashSet<String> = HashSet::new();
    for kv in &kanji_variants {
        base_set.insert(kv.clone());
    }
    for hv in &hira_variants {
        base_set.insert(katakana_to_hiragana(hv));
    }
    if let Some((pos, len)) = find_deinflected_token_match(sentence, &base_set) {
        let end = pos + len;
        if sentence.is_char_boundary(pos) && sentence.is_char_boundary(end) {
            let mut out = String::with_capacity(sentence.len() + 16);
            out.push_str(&sentence[..pos]);
            out.push_str("（＿＿＿）");
            out.push_str(&sentence[end..]);
            return Some(out);
        }
    }

    // (f) Single-kanji fallback when target is a pure 1-kanji noun/word with no okurigana
    if target.kanji.chars().count() == 1 {
        if let Some(ch) = target.kanji.chars().next() {
            if is_kanji_char(ch) && sentence.contains(ch) {
                return Some(sentence.replacen(ch, "（＿＿＿）", 1));
            }
        }
    }

    None
}
