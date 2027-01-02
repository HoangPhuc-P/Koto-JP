mod backup;
mod dict;
mod exam;
mod grammar;
mod kanji_srs;
mod quiz;
mod reading;
mod srs;
mod vocab;

use crate::error::KotoJpError;
use crate::japanese::parse_furigana;
use crate::models::{CardState, DictEntry, SrsCardRecord, VocabEntry};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use std::time::{SystemTime, UNIX_EPOCH};

pub use backup::is_valid_sync_setting;
pub use exam::{evaluate_jlpt_mock_exam, evaluate_placement_test};
pub use quiz::make_fill_blank_sentence;

/// Minimum lapse count before a word is flagged as a leech ("từ hay quên").
pub const LEECH_MIN_LAPSES: i32 = 3;
pub(crate) const MAX_UNDO_STACK: usize = 30;

/// Settings whitelist allowed to synchronize across devices in `.kotojp` backups & LAN QR sync.
/// Device-local settings (`device_id`, `vocab_dataset_version`, `dict_pack_version`, `theme_mode`,
/// `global_hotkey_enabled`, `reminders_enabled`) are intentionally excluded.
pub const SYNCABLE_SETTINGS: &[&str] = &[
    "daily_goal",
    "onboarding_done",
    "show_romaji",
    "fsrs_retention",
    "new_cards_per_day",
    "auto_speak_on_flip",
    "target_jlpt_level",
    "reminder_hour",
    "reminder_minute",
    "audio_online_fallback",
    "streak_freezes",
    "cloud_sync_encrypted",
    "advanced_srs_expanded",
];

pub fn is_syncable_setting(key: &str) -> bool {
    SYNCABLE_SETTINGS.contains(&key)
}

/// Normalize a JLPT level filter (`"N5"`..`"N1"` -> `Some(...)`; `""`, `"ALL"`, `"BEGINNER"`, etc. -> `None`).
pub(crate) fn normalize_jlpt_filter(jlpt_level: &str) -> Option<&'static str> {
    match jlpt_level.trim().to_ascii_uppercase().as_str() {
        "N5" => Some("N5"),
        "N4" => Some("N4"),
        "N3" => Some("N3"),
        "N2" => Some("N2"),
        "N1" => Some("N1"),
        _ => None,
    }
}

pub fn now_unix_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn now_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// RAII guard for fast bulk imports: switches SQLite to `temp_store = MEMORY` while
/// keeping `synchronous = NORMAL` (safe with WAL), always restoring on drop.
pub(crate) struct BulkImportGuard<'a> {
    conn: &'a Connection,
}

impl<'a> BulkImportGuard<'a> {
    pub(crate) fn new(conn: &'a Connection) -> Self {
        let _ = conn.execute_batch("PRAGMA temp_store = MEMORY; PRAGMA synchronous = NORMAL;");
        Self { conn }
    }
}

impl Drop for BulkImportGuard<'_> {
    fn drop(&mut self) {
        let _ = self.conn.execute_batch("PRAGMA synchronous = NORMAL;");
    }
}

#[derive(Debug, Clone)]
pub(crate) struct KanjiUndoSnapshot {
    pub(crate) state: i32,
    pub(crate) stability: f64,
    pub(crate) difficulty: f64,
    pub(crate) due_at: i64,
    pub(crate) last_review: i64,
    pub(crate) reps: i32,
    pub(crate) lapses: i32,
    pub(crate) is_mastered: bool,
    pub(crate) best_stroke_score: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct GrammarUndoSnapshot {
    pub(crate) card: SrsCardRecord,
    pub(crate) prev_progress: Option<(bool, i64)>,
}

#[derive(Debug, Clone)]
pub(crate) enum UndoTarget {
    Vocab {
        vocab_id: String,
        prev_card: Option<SrsCardRecord>,
        log_id: String,
    },
    Kanji {
        kanji_char: String,
        prev_state: Option<KanjiUndoSnapshot>,
        log_row_id: i64,
    },
    Grammar {
        grammar_id: String,
        prev_state: Option<GrammarUndoSnapshot>,
        log_id: String,
    },
}

pub struct Database {
    pub(crate) conn: Connection,
    pub(crate) undo_stack: Vec<UndoTarget>,
}

impl Database {
    pub fn open(path: &str) -> Result<Self, KotoJpError> {
        let conn = if path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            if let Some(parent) = std::path::Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)?;
                }
            }
            Connection::open(path)?
        };
        let db = Self {
            conn,
            undo_stack: Vec::new(),
        };
        db.init_schema()?;
        Ok(db)
    }

    /// Open a secondary read-only WAL connection for concurrent queries without write-lock contention.
    /// Must only be called on file-backed databases AFTER `Database::open` has run `init_schema()`.
    pub fn open_read_only(path: &str) -> Result<Self, KotoJpError> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        conn.execute_batch("PRAGMA busy_timeout = 5000; PRAGMA query_only = ON;")?;
        Ok(Self {
            conn,
            undo_stack: Vec::new(),
        })
    }

    fn init_schema(&self) -> Result<(), KotoJpError> {
        self.conn.execute_batch(
            "
            PRAGMA busy_timeout = 5000;
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;

            CREATE TABLE IF NOT EXISTS vocab (
                id TEXT PRIMARY KEY,
                lesson INTEGER NOT NULL,
                lesson_title TEXT NOT NULL,
                kanji TEXT NOT NULL,
                hiragana TEXT NOT NULL,
                romaji TEXT NOT NULL,
                romaji_norm TEXT NOT NULL,
                hanviet TEXT NOT NULL,
                hanviet_norm TEXT NOT NULL,
                meaning TEXT NOT NULL,
                meaning_norm TEXT NOT NULL,
                word_type TEXT NOT NULL,
                level TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_romaji TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                note TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_vocab_lesson ON vocab(lesson);
            CREATE INDEX IF NOT EXISTS idx_vocab_level ON vocab(level);
            CREATE INDEX IF NOT EXISTS idx_vocab_kanji ON vocab(kanji);
            CREATE INDEX IF NOT EXISTS idx_vocab_hira ON vocab(hiragana);
            CREATE INDEX IF NOT EXISTS idx_vocab_romaji ON vocab(romaji_norm);

            CREATE VIRTUAL TABLE IF NOT EXISTS vocab_fts USING fts5(
                id UNINDEXED,
                kanji,
                hiragana,
                romaji_norm,
                hanviet_norm,
                meaning_norm,
                example_jp,
                note,
                tokenize='unicode61'
            );

            CREATE TABLE IF NOT EXISTS srs_cards (
                vocab_id TEXT PRIMARY KEY,
                state INTEGER NOT NULL DEFAULT 0,
                stability REAL NOT NULL DEFAULT 0.0,
                difficulty REAL NOT NULL DEFAULT 0.0,
                elapsed_days INTEGER NOT NULL DEFAULT 0,
                scheduled_days INTEGER NOT NULL DEFAULT 0,
                reps INTEGER NOT NULL DEFAULT 0,
                lapses INTEGER NOT NULL DEFAULT 0,
                due_at INTEGER NOT NULL DEFAULT 0,
                last_review INTEGER NOT NULL DEFAULT 0,
                is_favorite INTEGER NOT NULL DEFAULT 0,
                is_mastered INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL DEFAULT 0,
                favorite_updated_at INTEGER NOT NULL DEFAULT 0,
                mastered_updated_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_srs_due ON srs_cards(due_at, state);

            CREATE TABLE IF NOT EXISTS review_logs (
                id TEXT PRIMARY KEY,
                vocab_id TEXT NOT NULL,
                rating INTEGER NOT NULL,
                state_before INTEGER NOT NULL,
                elapsed_days INTEGER NOT NULL,
                scheduled_days INTEGER NOT NULL,
                reviewed_at INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_logs_time ON review_logs(reviewed_at);

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT 0
            );
            ",
        )?;

        self.init_ext_schema()?;
        self.ensure_srs_columns()?;
        self.ensure_kanji_columns()?;
        self.ensure_grammar_columns()?;
        self.ensure_dict_fts_schema()?;
        self.ensure_device_id()?;
        Ok(())
    }

    pub(crate) fn init_ext_schema(&self) -> Result<(), KotoJpError> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS dict_entries (
                id TEXT PRIMARY KEY,
                kanji TEXT NOT NULL,
                hiragana TEXT NOT NULL,
                hiragana_folded TEXT NOT NULL,
                romaji TEXT NOT NULL,
                romaji_norm TEXT NOT NULL,
                hanviet TEXT NOT NULL,
                hanviet_norm TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                meaning_vi_norm TEXT NOT NULL,
                meaning_en TEXT NOT NULL,
                meaning_en_norm TEXT NOT NULL,
                word_type TEXT NOT NULL,
                pos_tags TEXT NOT NULL,
                level TEXT NOT NULL,
                pitch_accent INTEGER NOT NULL DEFAULT -1,
                gairaigo_origin TEXT NOT NULL,
                gairaigo_norm TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                freq_rank INTEGER NOT NULL DEFAULT 0,
                vocab_id TEXT
            );

            CREATE INDEX IF NOT EXISTS idx_dict_kanji ON dict_entries(kanji);
            CREATE INDEX IF NOT EXISTS idx_dict_hira ON dict_entries(hiragana_folded);
            CREATE INDEX IF NOT EXISTS idx_dict_romaji ON dict_entries(romaji_norm);
            CREATE INDEX IF NOT EXISTS idx_dict_vocab_id ON dict_entries(vocab_id);
            CREATE INDEX IF NOT EXISTS idx_dict_level ON dict_entries(level);
            CREATE INDEX IF NOT EXISTS idx_dict_freq ON dict_entries(freq_rank);

            CREATE VIRTUAL TABLE IF NOT EXISTS dict_fts USING fts5(
                id UNINDEXED,
                kanji,
                kanji_chars,
                hiragana_folded,
                romaji_norm,
                hanviet_norm,
                meaning_vi_norm,
                meaning_en_norm,
                gairaigo_norm,
                tokenize='unicode61'
            );

            CREATE TABLE IF NOT EXISTS kanji_entries (
                ch TEXT PRIMARY KEY,
                hanviet TEXT NOT NULL,
                hanviet_norm TEXT NOT NULL,
                on_readings TEXT NOT NULL,
                kun_readings TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                meaning_en TEXT NOT NULL,
                radical TEXT NOT NULL,
                stroke_count INTEGER NOT NULL DEFAULT 0,
                jlpt TEXT NOT NULL,
                grade INTEGER NOT NULL DEFAULT 0,
                stroke_paths TEXT NOT NULL DEFAULT ''
            );

            CREATE INDEX IF NOT EXISTS idx_kanji_jlpt ON kanji_entries(jlpt);

            CREATE TABLE IF NOT EXISTS grammar_entries (
                id TEXT PRIMARY KEY,
                level TEXT NOT NULL,
                pattern TEXT NOT NULL,
                romaji TEXT NOT NULL,
                romaji_norm TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                meaning_vi_norm TEXT NOT NULL,
                formation TEXT NOT NULL,
                explanation_vi TEXT NOT NULL,
                explanation_vi_norm TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                example2_jp TEXT NOT NULL,
                example2_vi TEXT NOT NULL,
                blank_prompt_jp TEXT NOT NULL DEFAULT '',
                sort_order INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_grammar_level ON grammar_entries(level, sort_order);

            CREATE VIRTUAL TABLE IF NOT EXISTS grammar_fts USING fts5(
                id UNINDEXED,
                level,
                pattern,
                romaji_norm,
                meaning_vi_norm,
                formation,
                explanation_vi_norm,
                tokenize='unicode61'
            );

            CREATE TABLE IF NOT EXISTS custom_vocab (
                id TEXT PRIMARY KEY,
                kanji TEXT NOT NULL,
                hiragana TEXT NOT NULL,
                romaji TEXT NOT NULL,
                hanviet TEXT NOT NULL,
                meaning TEXT NOT NULL,
                word_type TEXT NOT NULL,
                level TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                note TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT 0,
                deleted INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS user_notes (
                vocab_id TEXT PRIMARY KEY,
                note TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS search_history (
                query TEXT PRIMARY KEY,
                searched_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS grammar_progress (
                grammar_id TEXT PRIMARY KEY,
                is_mastered INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS grammar_srs (
                grammar_id TEXT PRIMARY KEY,
                state INTEGER NOT NULL DEFAULT 0,
                stability REAL NOT NULL DEFAULT 0.0,
                difficulty REAL NOT NULL DEFAULT 0.0,
                elapsed_days INTEGER NOT NULL DEFAULT 0,
                scheduled_days INTEGER NOT NULL DEFAULT 0,
                reps INTEGER NOT NULL DEFAULT 0,
                lapses INTEGER NOT NULL DEFAULT 0,
                due_at INTEGER NOT NULL DEFAULT 0,
                last_review INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_grammar_srs_due ON grammar_srs(due_at, state);

            CREATE TABLE IF NOT EXISTS grammar_review_logs (
                id TEXT PRIMARY KEY,
                grammar_id TEXT NOT NULL,
                rating INTEGER NOT NULL,
                state_before INTEGER NOT NULL,
                elapsed_days INTEGER NOT NULL,
                scheduled_days INTEGER NOT NULL,
                reviewed_at INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_grammar_logs_time ON grammar_review_logs(reviewed_at);

            CREATE TABLE IF NOT EXISTS reading_entries (
                id TEXT PRIMARY KEY,
                level TEXT NOT NULL,
                title_jp TEXT NOT NULL,
                title_vi TEXT NOT NULL,
                passage_jp TEXT NOT NULL,
                passage_furigana TEXT NOT NULL,
                translation_vi TEXT NOT NULL,
                key_vocab_json TEXT NOT NULL,
                questions_json TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_reading_level ON reading_entries(level, sort_order);

            CREATE TABLE IF NOT EXISTS reading_progress (
                reading_id TEXT PRIMARY KEY,
                best_score INTEGER NOT NULL DEFAULT 0,
                total_questions INTEGER NOT NULL DEFAULT 0,
                attempts INTEGER NOT NULL DEFAULT 0,
                completed_at INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS kanji_srs (
                kanji_char TEXT PRIMARY KEY,
                state INTEGER NOT NULL DEFAULT 0,
                stability REAL NOT NULL DEFAULT 0.0,
                difficulty REAL NOT NULL DEFAULT 0.0,
                due_at INTEGER NOT NULL DEFAULT 0,
                last_review INTEGER NOT NULL DEFAULT 0,
                reps INTEGER NOT NULL DEFAULT 0,
                lapses INTEGER NOT NULL DEFAULT 0,
                is_mastered INTEGER NOT NULL DEFAULT 0,
                best_stroke_score INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_kanji_srs_due ON kanji_srs(due_at, state);

            CREATE TABLE IF NOT EXISTS kanji_review_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kanji_char TEXT NOT NULL,
                rating INTEGER NOT NULL,
                stroke_score INTEGER NOT NULL DEFAULT 0,
                duration_ms INTEGER NOT NULL DEFAULT 0,
                reviewed_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_kanji_logs_time ON kanji_review_logs(reviewed_at);

            CREATE TABLE IF NOT EXISTS exam_history (
                id TEXT PRIMARY KEY,
                jlpt_level TEXT NOT NULL,
                preset TEXT NOT NULL,
                total_score INTEGER NOT NULL,
                passed INTEGER NOT NULL DEFAULT 0,
                section_scores_json TEXT NOT NULL DEFAULT '[]',
                taken_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_exam_history_level_time
                ON exam_history(jlpt_level, taken_at DESC);
            ",
        )?;
        Ok(())
    }

    /// Upgrade pre-v4.1 `dict_fts` tables that lack the `kanji_chars` column.
    fn ensure_dict_fts_schema(&self) -> Result<(), KotoJpError> {
        let mut has_kanji_chars = false;
        {
            let mut stmt = self.conn.prepare("PRAGMA table_info(dict_fts)")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
            for r in rows {
                if r? == "kanji_chars" {
                    has_kanji_chars = true;
                    break;
                }
            }
        }
        if !has_kanji_chars {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute_batch(
                "DROP TABLE IF EXISTS dict_fts;
                 CREATE VIRTUAL TABLE dict_fts USING fts5(
                     id UNINDEXED,
                     kanji,
                     kanji_chars,
                     hiragana_folded,
                     romaji_norm,
                     hanviet_norm,
                     meaning_vi_norm,
                     meaning_en_norm,
                     gairaigo_norm,
                     tokenize='unicode61'
                 );",
            )?;
            struct DictFtsRow {
                id: String,
                kanji: String,
                h_fold: String,
                romaji: String,
                r_norm: String,
                hv_norm: String,
                mvi_norm: String,
                men_norm: String,
                g_norm: String,
            }
            let rows: Vec<DictFtsRow> = {
                let mut stmt = tx.prepare(
                    "SELECT id, kanji, hiragana_folded, romaji, romaji_norm,
                            hanviet_norm, meaning_vi_norm, meaning_en_norm, gairaigo_norm
                     FROM dict_entries",
                )?;
                let mapped = stmt.query_map([], |r| {
                    Ok(DictFtsRow {
                        id: r.get(0)?,
                        kanji: r.get(1)?,
                        h_fold: r.get(2)?,
                        romaji: r.get(3)?,
                        r_norm: r.get(4)?,
                        hv_norm: r.get(5)?,
                        mvi_norm: r.get(6)?,
                        men_norm: r.get(7)?,
                        g_norm: r.get(8)?,
                    })
                })?;
                let mut v = Vec::new();
                for row in mapped {
                    v.push(row?);
                }
                v
            };
            if !rows.is_empty() {
                let mut fts_stmt = tx.prepare(
                    "INSERT INTO dict_fts (
                        id, kanji, kanji_chars, hiragana_folded, romaji_norm, hanviet_norm,
                        meaning_vi_norm, meaning_en_norm, gairaigo_norm
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                )?;
                for row in rows {
                    let k_chars = dict::extract_kanji_chars(&row.kanji);
                    fts_stmt.execute(params![
                        row.id,
                        row.kanji,
                        k_chars,
                        row.h_fold,
                        format!("{} {}", row.romaji.to_ascii_lowercase(), row.r_norm),
                        row.hv_norm,
                        row.mvi_norm,
                        row.men_norm,
                        row.g_norm,
                    ])?;
                }
            }
            tx.commit()?;
        }
        Ok(())
    }

    fn ensure_srs_columns(&self) -> Result<(), KotoJpError> {
        let mut has_fav_ts = false;
        let mut has_mastered_ts = false;
        {
            let mut stmt = self.conn.prepare("PRAGMA table_info(srs_cards)")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
            for r in rows {
                match r?.as_str() {
                    "favorite_updated_at" => has_fav_ts = true,
                    "mastered_updated_at" => has_mastered_ts = true,
                    _ => {}
                }
            }
        }
        if !has_fav_ts {
            self.conn.execute(
                "ALTER TABLE srs_cards ADD COLUMN favorite_updated_at INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }
        if !has_mastered_ts {
            self.conn.execute(
                "ALTER TABLE srs_cards ADD COLUMN mastered_updated_at INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }
        Ok(())
    }

    fn ensure_kanji_columns(&self) -> Result<(), KotoJpError> {
        let mut has_stroke_paths = false;
        {
            let mut stmt = self.conn.prepare("PRAGMA table_info(kanji_entries)")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
            for r in rows {
                if r? == "stroke_paths" {
                    has_stroke_paths = true;
                    break;
                }
            }
        }
        if !has_stroke_paths {
            self.conn.execute(
                "ALTER TABLE kanji_entries ADD COLUMN stroke_paths TEXT NOT NULL DEFAULT ''",
                [],
            )?;
        }
        Ok(())
    }

    fn ensure_grammar_columns(&self) -> Result<(), KotoJpError> {
        let mut has_blank_prompt = false;
        {
            let mut stmt = self.conn.prepare("PRAGMA table_info(grammar_entries)")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
            for r in rows {
                if r? == "blank_prompt_jp" {
                    has_blank_prompt = true;
                    break;
                }
            }
        }
        if !has_blank_prompt {
            self.conn.execute(
                "ALTER TABLE grammar_entries ADD COLUMN blank_prompt_jp TEXT NOT NULL DEFAULT ''",
                [],
            )?;
        }
        Ok(())
    }

    fn ensure_device_id(&self) -> Result<String, KotoJpError> {
        if let Some(id) = self.get_setting("device_id")? {
            return Ok(id);
        }
        let id = format!("dev_{:x}_{:x}", now_unix_ms(), rand::random::<u32>());
        self.set_setting("device_id", &id)?;
        Ok(id)
    }

    pub fn get_device_id(&self) -> Result<String, KotoJpError> {
        self.ensure_device_id()
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, KotoJpError> {
        let val = self
            .conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?;
        Ok(val)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), KotoJpError> {
        let now = now_unix_ms();
        self.conn.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value, now],
        )?;
        Ok(())
    }
}

pub(crate) fn escape_like(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Compute an exclusive UTF-8 upper bound for indexed prefix range queries
/// (`col >= prefix AND col < next_prefix`).
pub(crate) fn next_prefix_bound(prefix: &str) -> Option<String> {
    let mut chars: Vec<char> = prefix.chars().collect();
    while let Some(last) = chars.pop() {
        if let Some(next) = char::from_u32(last as u32 + 1) {
            chars.push(next);
            return Some(chars.into_iter().collect());
        }
        // Handle the surrogate gap (0xD7FF -> 0xE000)
        if last == '\u{D7FF}' {
            chars.push('\u{E000}');
            return Some(chars.into_iter().collect());
        }
    }
    None
}

pub(crate) fn append_filters(sql: &mut String, lesson_filter: i32, status_filter: i32, now: i64) {
    if lesson_filter != -1 {
        sql.push_str(&format!(" AND v.lesson = {} ", lesson_filter));
    }
    match status_filter {
        1 => sql.push_str(" AND COALESCE(s.is_favorite, 0) = 1 "),
        2 => sql.push_str(&format!(
            " AND COALESCE(s.state, 0) != 0 AND COALESCE(s.due_at, 0) <= {} ",
            now
        )),
        3 => sql.push_str(" AND COALESCE(s.is_mastered, 0) = 1 "),
        4 => sql.push_str(" AND COALESCE(s.state, 0) = 0 "),
        _ => {}
    }
}

pub(crate) fn build_fts_query(q_norm: &str, q_romaji: &str) -> String {
    let mut terms: Vec<String> = Vec::new();
    for raw in q_norm.split_whitespace() {
        let clean: String = raw.chars().filter(|c| c.is_alphanumeric()).collect();
        if !clean.is_empty() {
            terms.push(format!("{}*", clean));
        }
    }
    if terms.is_empty() {
        return String::new();
    }
    if !q_romaji.is_empty() && q_romaji != q_norm && q_romaji.is_ascii() {
        return format!("({}) OR ({}*)", terms.join(" "), q_romaji);
    }
    terms.join(" ")
}

pub(crate) fn map_vocab_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<VocabEntry> {
    Ok(VocabEntry {
        id: r.get(0)?,
        lesson: r.get(1)?,
        lesson_title: r.get(2)?,
        kanji: r.get(3)?,
        hiragana: r.get(4)?,
        romaji: r.get(5)?,
        hanviet: r.get(6)?,
        meaning: r.get(7)?,
        word_type: r.get(8)?,
        level: r.get(9)?,
        example_jp: r.get(10)?,
        example_romaji: r.get(11)?,
        example_vi: r.get(12)?,
        note: r.get(13)?,
        is_favorite: r.get::<_, i32>(14)? != 0,
        is_mastered: r.get::<_, i32>(15)? != 0,
        srs_state: CardState::from_i32(r.get(16)?),
        due_at: r.get(17)?,
        reps: r.get(18)?,
        lapses: r.get(19)?,
        stability: r.get(20)?,
        difficulty: r.get(21)?,
    })
}

pub(crate) fn map_dict_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<DictEntry> {
    Ok(DictEntry {
        id: r.get(0)?,
        kanji: r.get(1)?,
        hiragana: r.get(2)?,
        romaji: r.get(3)?,
        hanviet: r.get(4)?,
        meaning_vi: r.get(5)?,
        meaning_en: r.get(6)?,
        word_type: r.get(7)?,
        pos_tags: r.get(8)?,
        level: r.get(9)?,
        pitch_accent: r.get(10)?,
        gairaigo_origin: r.get(11)?,
        example_jp: r.get(12)?,
        example_vi: r.get(13)?,
        vocab_id: r.get(14)?,
        freq_rank: r.get(15)?,
        is_in_srs: r.get::<_, i32>(16)? != 0,
    })
}

pub(crate) fn map_srs_card_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<SrsCardRecord> {
    Ok(SrsCardRecord {
        vocab_id: r.get(0)?,
        state: r.get(1)?,
        stability: r.get(2)?,
        difficulty: r.get(3)?,
        elapsed_days: r.get(4)?,
        scheduled_days: r.get(5)?,
        reps: r.get(6)?,
        lapses: r.get(7)?,
        due_at: r.get(8)?,
        last_review: r.get(9)?,
        is_favorite: r.get::<_, i32>(10)? != 0,
        is_mastered: r.get::<_, i32>(11)? != 0,
        updated_at: r.get(12)?,
        favorite_updated_at: r.get(13)?,
    })
}

/// Convert `YYYY-MM-DD` to days since Unix epoch (Howard Hinnant's civil calendar math).
pub(crate) fn parse_ymd_to_days(ymd: &str) -> Option<i64> {
    let mut parts = ymd.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = m + if m > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Expose furigana helper internally so tests/UI share identical logic.
pub fn furigana_for(surface: &str, reading: &str) -> Vec<crate::models::RubySegment> {
    parse_furigana(surface, reading)
}
