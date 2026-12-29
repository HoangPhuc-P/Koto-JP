use crate::models::{CardState, ReviewRating, SchedulePreview, SrsCardRecord};

/// FSRS v5 default 19 weights.
pub const FSRS5_WEIGHTS: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925,
    1.9395, 0.11, 0.29605, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];

const FSRS_FACTOR: f64 = 19.0 / 81.0;
const FSRS_DECAY: f64 = -0.5;
const REQUEST_RETENTION: f64 = 0.90;
const MAX_INTERVAL_DAYS: i32 = 36500;
/// Number of scheduled days before an actively reviewed card is automatically marked mastered.
pub const MASTERED_INTERVAL_DAYS: i32 = 14;

/// Compute retrievability R(t, S) in [0, 1] using fractional elapsed days.
pub fn retrievability(elapsed_days: f64, stability: f64) -> f64 {
    if !stability.is_finite() || stability <= 0.0 {
        return 0.0;
    }
    if elapsed_days.is_nan() {
        return 0.0;
    }
    if elapsed_days.is_infinite() {
        return if elapsed_days.is_sign_positive() {
            0.0
        } else {
            1.0
        };
    }
    let t = elapsed_days.max(0.0);
    let r = (1.0 + FSRS_FACTOR * t / stability).powf(FSRS_DECAY);
    if r.is_finite() {
        r.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Convert stability S to next interval in days for target retention.
pub fn next_interval_with_retention(stability: f64, request_retention: f64) -> i32 {
    if !stability.is_finite() || stability <= 0.0 {
        return 1;
    }
    let ret = if request_retention.is_finite() {
        request_retention.clamp(0.75, 0.97)
    } else {
        REQUEST_RETENTION
    };
    let raw = (stability / FSRS_FACTOR) * (ret.powf(1.0 / FSRS_DECAY) - 1.0);
    if !raw.is_finite() {
        return MAX_INTERVAL_DAYS;
    }
    (raw.round() as i32).clamp(1, MAX_INTERVAL_DAYS)
}

/// Convert stability S to next interval in days for default 0.90 target retention.
pub fn next_interval(stability: f64) -> i32 {
    next_interval_with_retention(stability, REQUEST_RETENTION)
}

fn init_stability(rating: ReviewRating) -> f64 {
    FSRS5_WEIGHTS[rating.as_i32() as usize - 1].max(0.1)
}

fn init_difficulty(rating: ReviewRating) -> f64 {
    let g = rating.grade_f64();
    let d = FSRS5_WEIGHTS[4] - (FSRS5_WEIGHTS[5] * (g - 1.0)).exp() + 1.0;
    d.clamp(1.0, 10.0)
}

fn next_difficulty(d: f64, rating: ReviewRating) -> f64 {
    let base_d = if d.is_finite() && d > 0.0 {
        d.clamp(1.0, 10.0)
    } else {
        init_difficulty(rating)
    };
    let g = rating.grade_f64();
    let delta_d = -FSRS5_WEIGHTS[6] * (g - 3.0);
    let d_prime = base_d + delta_d * ((10.0 - base_d) / 9.0);
    let d0_easy = init_difficulty(ReviewRating::Easy);
    let reverted = FSRS5_WEIGHTS[7] * d0_easy + (1.0 - FSRS5_WEIGHTS[7]) * d_prime;
    if reverted.is_finite() {
        reverted.clamp(1.0, 10.0)
    } else {
        5.0
    }
}

fn short_term_stability(s: f64, rating: ReviewRating) -> f64 {
    let base_s = if s.is_finite() && s > 0.0 { s } else { 0.1 };
    let g = rating.grade_f64();
    let next = base_s * (FSRS5_WEIGHTS[17] * (g - 3.0 + FSRS5_WEIGHTS[18])).exp();
    if next.is_finite() {
        next.clamp(0.1, MAX_INTERVAL_DAYS as f64)
    } else {
        MAX_INTERVAL_DAYS as f64
    }
}

fn recall_stability(d: f64, s: f64, r: f64, rating: ReviewRating) -> f64 {
    let hard_penalty = if rating == ReviewRating::Hard {
        FSRS5_WEIGHTS[15]
    } else {
        1.0
    };
    let easy_bonus = if rating == ReviewRating::Easy {
        FSRS5_WEIGHTS[16]
    } else {
        1.0
    };
    let mult = 1.0
        + FSRS5_WEIGHTS[8].exp()
            * (11.0 - d)
            * s.powf(-FSRS5_WEIGHTS[9])
            * ((FSRS5_WEIGHTS[10] * (1.0 - r)).exp() - 1.0)
            * hard_penalty
            * easy_bonus;
    let next = s * mult;
    if next.is_finite() {
        next.clamp(0.1, MAX_INTERVAL_DAYS as f64)
    } else {
        MAX_INTERVAL_DAYS as f64
    }
}

fn forget_stability(d: f64, s: f64, r: f64) -> f64 {
    let s_forget = FSRS5_WEIGHTS[11]
        * d.powf(-FSRS5_WEIGHTS[12])
        * ((s + 1.0).powf(FSRS5_WEIGHTS[13]) - 1.0)
        * (FSRS5_WEIGHTS[14] * (1.0 - r)).exp();
    if s_forget.is_finite() {
        s_forget.min(s).clamp(0.1, MAX_INTERVAL_DAYS as f64)
    } else {
        0.1
    }
}

/// Apply one FSRS v5 review at `now_sec` (Unix seconds) / `now_ms` (Unix ms)
/// with the requested retention target (default 0.90).
pub fn schedule_review_with_retention(
    card: &SrsCardRecord,
    rating: ReviewRating,
    now_sec: i64,
    now_ms: i64,
    request_retention: f64,
) -> SrsCardRecord {
    let mut next = card.clone();
    let state = CardState::from_i32(card.state);

    let elapsed_days_f = if card.last_review > 0 && now_sec > card.last_review {
        ((now_sec - card.last_review) as f64) / 86_400.0
    } else {
        0.0
    };
    let elapsed_days_i = elapsed_days_f.floor().clamp(0.0, i32::MAX as f64) as i32;

    let (new_stability, new_difficulty, new_state, scheduled_days, due_offset_sec) = match state {
        CardState::New => {
            let s = init_stability(rating);
            let d = init_difficulty(rating);
            match rating {
                ReviewRating::Again => (s, d, CardState::Learning, 0, 60),
                ReviewRating::Hard => (s, d, CardState::Learning, 0, 600),
                ReviewRating::Good => {
                    let days = next_interval_with_retention(s, request_retention).max(1);
                    (s, d, CardState::Review, days, days as i64 * 86_400)
                }
                ReviewRating::Easy => {
                    let days = next_interval_with_retention(s, request_retention).max(4);
                    (s, d, CardState::Review, days, days as i64 * 86_400)
                }
            }
        }
        CardState::Learning | CardState::Relearning => {
            let has_valid_s = card.stability.is_finite() && card.stability > 0.0;
            let has_valid_d = card.difficulty.is_finite() && card.difficulty > 0.0;
            let prior_s = if has_valid_s {
                card.stability.clamp(0.1, MAX_INTERVAL_DAYS as f64)
            } else {
                0.1
            };
            let prior_d = if has_valid_d {
                card.difficulty.clamp(1.0, 10.0)
            } else {
                init_difficulty(rating)
            };
            let s = if !has_valid_s {
                init_stability(rating)
            } else if elapsed_days_f < 0.5 {
                short_term_stability(prior_s, rating)
            } else {
                let r = retrievability(elapsed_days_f, prior_s);
                if rating == ReviewRating::Again {
                    forget_stability(prior_d, prior_s, r)
                } else {
                    recall_stability(prior_d, prior_s, r, rating)
                }
            };
            let d = if !has_valid_d {
                init_difficulty(rating)
            } else {
                next_difficulty(prior_d, rating)
            };
            match rating {
                ReviewRating::Again => (s, d, state, 0, 60),
                ReviewRating::Hard => (s, d, state, 0, 600),
                ReviewRating::Good | ReviewRating::Easy => {
                    let days = next_interval_with_retention(s, request_retention)
                        .max(if rating == ReviewRating::Easy { 3 } else { 1 });
                    (s, d, CardState::Review, days, days as i64 * 86_400)
                }
            }
        }
        CardState::Review => {
            let prior_s = if card.stability.is_finite() && card.stability > 0.0 {
                card.stability.clamp(0.1, MAX_INTERVAL_DAYS as f64)
            } else {
                0.1
            };
            let prior_d = if card.difficulty.is_finite() && card.difficulty > 0.0 {
                card.difficulty.clamp(1.0, 10.0)
            } else {
                5.0
            };
            let r = retrievability(elapsed_days_f, prior_s);
            let d = next_difficulty(prior_d, rating);
            if rating == ReviewRating::Again {
                let s = forget_stability(prior_d, prior_s, r);
                (s, d, CardState::Relearning, 0, 300)
            } else {
                let s = if elapsed_days_f < 0.25 {
                    let st = short_term_stability(prior_s, rating);
                    match rating {
                        ReviewRating::Good => st.min(prior_s),
                        ReviewRating::Easy => st.min((prior_s * 1.15).max(prior_s)),
                        _ => st,
                    }
                } else {
                    recall_stability(prior_d, prior_s, r, rating)
                };
                let mut days = next_interval_with_retention(s, request_retention);
                days = apply_deterministic_fuzz(days, card.reps, card.last_review, now_sec, rating);
                // Only force interval progression when enough time elapsed since last review;
                // early cram reviews should not artificially inflate scheduled intervals.
                let progressed = elapsed_days_f >= 0.5;
                if rating == ReviewRating::Hard {
                    days = days.clamp(1, MAX_INTERVAL_DAYS);
                } else if rating == ReviewRating::Good {
                    if progressed {
                        days = days.max(card.scheduled_days.saturating_add(1));
                    }
                    days = days.clamp(1, MAX_INTERVAL_DAYS);
                } else if rating == ReviewRating::Easy {
                    if progressed {
                        days = days.max(card.scheduled_days.saturating_add(2));
                    }
                    days = days.clamp(1, MAX_INTERVAL_DAYS);
                }
                (s, d, CardState::Review, days, days as i64 * 86_400)
            }
        }
    };

    next.state = new_state as i32;
    next.stability = new_stability;
    next.difficulty = new_difficulty;
    next.elapsed_days = elapsed_days_i;
    next.scheduled_days = scheduled_days;
    next.reps = card.reps.saturating_add(1);
    if rating == ReviewRating::Again && state == CardState::Review {
        next.lapses = card.lapses.saturating_add(1);
    }
    next.last_review = now_sec;
    next.due_at = now_sec.saturating_add(due_offset_sec);
    next.is_mastered = if new_state == CardState::Review && scheduled_days >= MASTERED_INTERVAL_DAYS
    {
        true
    } else if rating == ReviewRating::Again && state == CardState::Review {
        false
    } else {
        card.is_mastered
    };
    next.updated_at = now_ms;
    next
}

/// Apply one FSRS v5 review using the default 0.90 target retention.
pub fn schedule_review(
    card: &SrsCardRecord,
    rating: ReviewRating,
    now_sec: i64,
    now_ms: i64,
) -> SrsCardRecord {
    schedule_review_with_retention(card, rating, now_sec, now_ms, REQUEST_RETENTION)
}

pub fn format_interval_vi(due_offset_sec: i64) -> String {
    if due_offset_sec < 3600 {
        let mins = (due_offset_sec / 60).max(1);
        format!("{} phút", mins)
    } else if due_offset_sec < 86_400 {
        let hrs = (due_offset_sec / 3600).max(1);
        format!("{} giờ", hrs)
    } else {
        let days = due_offset_sec / 86_400;
        if days >= 365 {
            format!("{:.1} năm", days as f64 / 365.0)
        } else if days >= 30 {
            let months = ((days as f64) / 30.0).round().max(1.0) as i32;
            format!("{} tháng", months)
        } else {
            format!("{} ngày", days)
        }
    }
}

pub fn preview_schedule_with_retention(
    card: &SrsCardRecord,
    now_sec: i64,
    request_retention: f64,
) -> SchedulePreview {
    let now_ms = now_sec.saturating_mul(1000);
    let a = schedule_review_with_retention(
        card,
        ReviewRating::Again,
        now_sec,
        now_ms,
        request_retention,
    );
    let h = schedule_review_with_retention(
        card,
        ReviewRating::Hard,
        now_sec,
        now_ms,
        request_retention,
    );
    let g = schedule_review_with_retention(
        card,
        ReviewRating::Good,
        now_sec,
        now_ms,
        request_retention,
    );
    let e = schedule_review_with_retention(
        card,
        ReviewRating::Easy,
        now_sec,
        now_ms,
        request_retention,
    );

    SchedulePreview {
        again_label: format_interval_vi(a.due_at.saturating_sub(now_sec)),
        hard_label: format_interval_vi(h.due_at.saturating_sub(now_sec)),
        good_label: format_interval_vi(g.due_at.saturating_sub(now_sec)),
        easy_label: format_interval_vi(e.due_at.saturating_sub(now_sec)),
        again_days: a.scheduled_days,
        hard_days: h.scheduled_days,
        good_days: g.scheduled_days,
        easy_days: e.scheduled_days,
    }
}

pub fn preview_schedule(card: &SrsCardRecord, now_sec: i64) -> SchedulePreview {
    preview_schedule_with_retention(card, now_sec, REQUEST_RETENTION)
}

/// Deterministic ±4% interval fuzz for `days >= 5` to avoid review avalanches while keeping
/// schedules repeatable across previews and unit tests.
fn apply_deterministic_fuzz(
    days: i32,
    reps: i32,
    last_review: i64,
    now_sec: i64,
    rating: ReviewRating,
) -> i32 {
    if days < 5 {
        return days.clamp(1, MAX_INTERVAL_DAYS);
    }
    let day_bucket = now_sec.div_euclid(86_400) as u64;
    let mut h = (reps as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= (last_review as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= day_bucket.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    // Center in [-4%, +4%], biasing slightly lower for Hard and higher for Easy to preserve order.
    let raw_pct = ((h % 9) as i32) - 4;
    let adj_pct = match rating {
        ReviewRating::Hard => raw_pct.min(0),
        ReviewRating::Good => raw_pct,
        ReviewRating::Easy => raw_pct.max(0),
        ReviewRating::Again => 0,
    };
    let delta = ((days as f64) * (adj_pct as f64) / 100.0).round() as i32;
    (days.saturating_add(delta)).clamp(1, MAX_INTERVAL_DAYS)
}
