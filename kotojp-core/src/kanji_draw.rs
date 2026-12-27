use crate::models::{StrokeEvaluation, StrokePoint};

const RESAMPLE_COUNT: usize = 24;
const MIN_USER_STROKE_LEN: f32 = 6.0;
const MIN_EXPECTED_STROKE_LEN: f32 = 1.0;
const ACCEPT_SCORE_THRESHOLD: i32 = 60;
const CUBIC_STEPS: usize = 12;
const QUAD_STEPS: usize = 10;

#[derive(Debug, Clone, Copy)]
struct Pt {
    x: f32,
    y: f32,
}

impl Pt {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    fn dist(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

#[derive(Debug, Clone, Copy)]
enum Token {
    Cmd(char),
    Num(f32),
}

fn tokenize_svg_path(d: &str) -> Vec<Token> {
    let bytes = d.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut tokens = Vec::new();

    while i < len {
        let b = bytes[i];
        if b.is_ascii_whitespace() || b == b',' {
            i += 1;
            continue;
        }
        if matches!(
            b,
            b'M' | b'm'
                | b'L'
                | b'l'
                | b'H'
                | b'h'
                | b'V'
                | b'v'
                | b'C'
                | b'c'
                | b'S'
                | b's'
                | b'Q'
                | b'q'
                | b'T'
                | b't'
                | b'Z'
                | b'z'
        ) {
            tokens.push(Token::Cmd(b as char));
            i += 1;
            continue;
        }
        if b.is_ascii_digit() || b == b'+' || b == b'-' || b == b'.' {
            let start = i;
            let mut has_dot = false;
            if b == b'+' || b == b'-' {
                i += 1;
            }
            while i < len {
                let c = bytes[i];
                if c.is_ascii_digit() {
                    i += 1;
                } else if c == b'.' && !has_dot {
                    has_dot = true;
                    i += 1;
                } else {
                    break;
                }
            }
            if i < len && (bytes[i] == b'e' || bytes[i] == b'E') {
                let exp_pos = i;
                i += 1;
                if i < len && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                }
                let digits_start = i;
                while i < len && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i == digits_start {
                    i = exp_pos;
                }
            }
            if i > start {
                if let Ok(val) = d[start..i].parse::<f32>() {
                    if val.is_finite() {
                        tokens.push(Token::Num(val));
                    }
                }
            } else {
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    tokens
}

fn next_num(tokens: &[Token], idx: &mut usize) -> Option<f32> {
    match tokens.get(*idx) {
        Some(Token::Num(v)) => {
            *idx += 1;
            Some(*v)
        }
        _ => None,
    }
}

fn push_cubic(out: &mut Vec<Pt>, p0: Pt, p1: Pt, p2: Pt, p3: Pt) {
    for step in 1..=CUBIC_STEPS {
        let t = step as f32 / CUBIC_STEPS as f32;
        let mt = 1.0 - t;
        let mt2 = mt * mt;
        let t2 = t * t;
        let x = mt2 * mt * p0.x + 3.0 * mt2 * t * p1.x + 3.0 * mt * t2 * p2.x + t2 * t * p3.x;
        let y = mt2 * mt * p0.y + 3.0 * mt2 * t * p1.y + 3.0 * mt * t2 * p2.y + t2 * t * p3.y;
        let p = Pt::new(x, y);
        if p.is_finite() {
            out.push(p);
        }
    }
}

fn push_quad(out: &mut Vec<Pt>, p0: Pt, p1: Pt, p2: Pt) {
    for step in 1..=QUAD_STEPS {
        let t = step as f32 / QUAD_STEPS as f32;
        let mt = 1.0 - t;
        let x = mt * mt * p0.x + 2.0 * mt * t * p1.x + t * t * p2.x;
        let y = mt * mt * p0.y + 2.0 * mt * t * p1.y + t * t * p2.y;
        let p = Pt::new(x, y);
        if p.is_finite() {
            out.push(p);
        }
    }
}

/// Parse an SVG path `d` string (KanjiVG 109x109 coordinate space) into a flattened polyline.
fn parse_svg_path_to_points(svg_path: &str) -> Vec<Pt> {
    let tokens = tokenize_svg_path(svg_path);
    let mut pts = Vec::new();
    let mut cur = Pt::new(0.0, 0.0);
    let mut subpath_start = Pt::new(0.0, 0.0);
    let mut last_cubic_ctrl: Option<Pt> = None;
    let mut last_quad_ctrl: Option<Pt> = None;
    let mut idx = 0usize;
    let mut active_cmd: Option<char> = None;

    while idx < tokens.len() {
        if let Token::Cmd(c) = tokens[idx] {
            active_cmd = Some(c);
            idx += 1;
            if c == 'Z' || c == 'z' {
                if cur.dist(subpath_start) > 1e-3 {
                    pts.push(subpath_start);
                }
                cur = subpath_start;
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
                active_cmd = None;
            }
            continue;
        }

        let Some(cmd) = active_cmd else {
            idx += 1;
            continue;
        };

        match cmd {
            'M' | 'm' => {
                let Some(x) = next_num(&tokens, &mut idx) else {
                    break;
                };
                let Some(y) = next_num(&tokens, &mut idx) else {
                    break;
                };
                cur = if cmd == 'm' {
                    Pt::new(cur.x + x, cur.y + y)
                } else {
                    Pt::new(x, y)
                };
                subpath_start = cur;
                if cur.is_finite() {
                    pts.push(cur);
                }
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
                active_cmd = Some(if cmd == 'm' { 'l' } else { 'L' });
            }
            'L' | 'l' => {
                let Some(x) = next_num(&tokens, &mut idx) else {
                    break;
                };
                let Some(y) = next_num(&tokens, &mut idx) else {
                    break;
                };
                cur = if cmd == 'l' {
                    Pt::new(cur.x + x, cur.y + y)
                } else {
                    Pt::new(x, y)
                };
                if cur.is_finite() {
                    pts.push(cur);
                }
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            'H' | 'h' => {
                let Some(x) = next_num(&tokens, &mut idx) else {
                    break;
                };
                cur = if cmd == 'h' {
                    Pt::new(cur.x + x, cur.y)
                } else {
                    Pt::new(x, cur.y)
                };
                if cur.is_finite() {
                    pts.push(cur);
                }
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            'V' | 'v' => {
                let Some(y) = next_num(&tokens, &mut idx) else {
                    break;
                };
                cur = if cmd == 'v' {
                    Pt::new(cur.x, cur.y + y)
                } else {
                    Pt::new(cur.x, y)
                };
                if cur.is_finite() {
                    pts.push(cur);
                }
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            'C' | 'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                ) else {
                    break;
                };
                let (p1, p2, p3) = if cmd == 'c' {
                    (
                        Pt::new(cur.x + x1, cur.y + y1),
                        Pt::new(cur.x + x2, cur.y + y2),
                        Pt::new(cur.x + x, cur.y + y),
                    )
                } else {
                    (Pt::new(x1, y1), Pt::new(x2, y2), Pt::new(x, y))
                };
                push_cubic(&mut pts, cur, p1, p2, p3);
                last_cubic_ctrl = Some(p2);
                last_quad_ctrl = None;
                cur = p3;
            }
            'S' | 's' => {
                let (Some(x2), Some(y2), Some(x), Some(y)) = (
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                ) else {
                    break;
                };
                let p1 = match last_cubic_ctrl {
                    Some(prev) => Pt::new(2.0 * cur.x - prev.x, 2.0 * cur.y - prev.y),
                    None => cur,
                };
                let (p2, p3) = if cmd == 's' {
                    (
                        Pt::new(cur.x + x2, cur.y + y2),
                        Pt::new(cur.x + x, cur.y + y),
                    )
                } else {
                    (Pt::new(x2, y2), Pt::new(x, y))
                };
                push_cubic(&mut pts, cur, p1, p2, p3);
                last_cubic_ctrl = Some(p2);
                last_quad_ctrl = None;
                cur = p3;
            }
            'Q' | 'q' => {
                let (Some(x1), Some(y1), Some(x), Some(y)) = (
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                ) else {
                    break;
                };
                let (p1, p2) = if cmd == 'q' {
                    (
                        Pt::new(cur.x + x1, cur.y + y1),
                        Pt::new(cur.x + x, cur.y + y),
                    )
                } else {
                    (Pt::new(x1, y1), Pt::new(x, y))
                };
                push_quad(&mut pts, cur, p1, p2);
                last_quad_ctrl = Some(p1);
                last_cubic_ctrl = None;
                cur = p2;
            }
            'T' | 't' => {
                let (Some(x), Some(y)) = (next_num(&tokens, &mut idx), next_num(&tokens, &mut idx))
                else {
                    break;
                };
                let p1 = match last_quad_ctrl {
                    Some(prev) => Pt::new(2.0 * cur.x - prev.x, 2.0 * cur.y - prev.y),
                    None => cur,
                };
                let p2 = if cmd == 't' {
                    Pt::new(cur.x + x, cur.y + y)
                } else {
                    Pt::new(x, y)
                };
                push_quad(&mut pts, cur, p1, p2);
                last_quad_ctrl = Some(p1);
                last_cubic_ctrl = None;
                cur = p2;
            }
            _ => {
                idx += 1;
            }
        }
    }

    pts
}

fn polyline_length(pts: &[Pt]) -> f32 {
    let mut total = 0.0f32;
    for win in pts.windows(2) {
        let d = win[0].dist(win[1]);
        if d.is_finite() {
            total += d;
        }
    }
    total
}

fn resample(pts: &[Pt], count: usize) -> Vec<Pt> {
    if pts.is_empty() || count == 0 {
        return Vec::new();
    }
    if pts.len() == 1 || count == 1 {
        return vec![pts[0]; count];
    }

    let total_len = polyline_length(pts);
    if !total_len.is_finite() || total_len <= 1e-5 {
        return vec![pts[0]; count];
    }

    let step = total_len / (count - 1) as f32;
    let mut out = Vec::with_capacity(count);
    out.push(pts[0]);

    let mut acc = 0.0f32;
    let mut seg_start = pts[0];
    let mut i = 1usize;

    while i < pts.len() && out.len() < count {
        let seg_end = pts[i];
        let seg_len = seg_start.dist(seg_end);
        if seg_len <= 1e-6 || !seg_len.is_finite() {
            seg_start = seg_end;
            i += 1;
            continue;
        }
        if acc + seg_len >= step {
            let t = ((step - acc) / seg_len).clamp(0.0, 1.0);
            let np = Pt::new(
                seg_start.x + t * (seg_end.x - seg_start.x),
                seg_start.y + t * (seg_end.y - seg_start.y),
            );
            out.push(np);
            seg_start = np;
            acc = 0.0;
        } else {
            acc += seg_len;
            seg_start = seg_end;
            i += 1;
        }
    }

    if let Some(&last) = pts.last() {
        while out.len() < count {
            out.push(last);
        }
    }
    out
}

fn centroid(pts: &[Pt]) -> Pt {
    if pts.is_empty() {
        return Pt::new(0.0, 0.0);
    }
    let (sx, sy) = pts
        .iter()
        .fold((0.0f32, 0.0f32), |acc, p| (acc.0 + p.x, acc.1 + p.y));
    let n = pts.len() as f32;
    Pt::new(sx / n, sy / n)
}

/// Evaluate a user-drawn Kanji stroke (in KanjiVG 109x109 canvas coordinates) against the
/// expected SVG stroke path. Never panics on malformed SVG or empty/NaN points.
pub fn evaluate_kanji_stroke(
    expected_svg_path: &str,
    user_points: &[StrokePoint],
) -> StrokeEvaluation {
    let clean_user: Vec<Pt> = user_points
        .iter()
        .filter(|p| p.x.is_finite() && p.y.is_finite())
        .map(|p| Pt::new(p.x, p.y))
        .collect();

    if clean_user.len() < 2 {
        return StrokeEvaluation {
            accepted: false,
            score: 0,
            direction_ok: false,
            feedback_vi: "Nét vẽ quá ngắn, hãy kéo nét rõ ràng hơn.".to_string(),
        };
    }

    let user_len = polyline_length(&clean_user);
    if !user_len.is_finite() || user_len < MIN_USER_STROKE_LEN {
        return StrokeEvaluation {
            accepted: false,
            score: 0,
            direction_ok: false,
            feedback_vi: "Nét vẽ quá ngắn, hãy kéo nét rõ ràng hơn.".to_string(),
        };
    }

    let expected_raw = parse_svg_path_to_points(expected_svg_path);
    let expected_len = polyline_length(&expected_raw);
    if expected_raw.len() < 2 || !expected_len.is_finite() || expected_len < MIN_EXPECTED_STROKE_LEN
    {
        return StrokeEvaluation {
            accepted: false,
            score: 0,
            direction_ok: false,
            feedback_vi: "Không có dữ liệu mẫu hợp lệ cho nét này.".to_string(),
        };
    }

    let exp = resample(&expected_raw, RESAMPLE_COUNT);
    let usr = resample(&clean_user, RESAMPLE_COUNT);
    if exp.len() != RESAMPLE_COUNT || usr.len() != RESAMPLE_COUNT {
        return StrokeEvaluation {
            accepted: false,
            score: 0,
            direction_ok: false,
            feedback_vi: "Không thể chấm điểm nét vẽ lúc này.".to_string(),
        };
    }

    let mut fwd_sum = 0.0f32;
    let mut rev_sum = 0.0f32;
    for i in 0..RESAMPLE_COUNT {
        fwd_sum += exp[i].dist(usr[i]);
        rev_sum += exp[i].dist(usr[RESAMPLE_COUNT - 1 - i]);
    }
    let fwd_dist = fwd_sum / RESAMPLE_COUNT as f32;
    let rev_dist = rev_sum / RESAMPLE_COUNT as f32;

    let exp_dx = exp[RESAMPLE_COUNT - 1].x - exp[0].x;
    let exp_dy = exp[RESAMPLE_COUNT - 1].y - exp[0].y;
    let usr_dx = usr[RESAMPLE_COUNT - 1].x - usr[0].x;
    let usr_dy = usr[RESAMPLE_COUNT - 1].y - usr[0].y;
    let exp_chord = (exp_dx * exp_dx + exp_dy * exp_dy).sqrt();
    let usr_chord = (usr_dx * usr_dx + usr_dy * usr_dy).sqrt();

    let chord_reversed = if exp_chord >= 6.0 && usr_chord >= 6.0 {
        let cos_sim = (exp_dx * usr_dx + exp_dy * usr_dy) / (exp_chord * usr_chord);
        cos_sim.is_finite() && cos_sim < -0.25
    } else {
        false
    };
    let path_reversed = rev_dist + 3.0 < fwd_dist * 0.85;
    let direction_ok = !chord_reversed && !path_reversed;

    let exp_c = centroid(&exp);
    let usr_c = centroid(&usr);
    let shift_x = exp_c.x - usr_c.x;
    let shift_y = exp_c.y - usr_c.y;
    let mut shape_sum = 0.0f32;
    for i in 0..RESAMPLE_COUNT {
        let aligned = Pt::new(usr[i].x + shift_x, usr[i].y + shift_y);
        shape_sum += exp[i].dist(aligned);
    }
    let shape_dist = shape_sum / RESAMPLE_COUNT as f32;

    let max_len = user_len.max(expected_len).max(1.0);
    let len_ratio = (user_len.min(expected_len) / max_len).clamp(0.0, 1.0);
    let len_penalty = (1.0 - len_ratio) * 18.0;

    let blended_dist = 0.75 * fwd_dist + 0.25 * shape_dist + len_penalty;
    let raw_score = (100.0 - blended_dist * 2.1).round().clamp(0.0, 100.0) as i32;

    if !direction_ok {
        let capped = raw_score.min(45);
        return StrokeEvaluation {
            accepted: false,
            score: capped,
            direction_ok: false,
            feedback_vi: "Ngược chiều nét! Hãy viết theo đúng hướng mũi tên.".to_string(),
        };
    }

    let accepted = raw_score >= ACCEPT_SCORE_THRESHOLD;
    let feedback_vi = if raw_score >= 85 {
        "Rất chuẩn xác!".to_string()
    } else if raw_score >= 70 {
        "Nét vẽ khá tốt!".to_string()
    } else if accepted {
        "Đạt yêu cầu, có thể viết gọn hơn chút nữa.".to_string()
    } else {
        "Nét vẽ hơi lệch vị trí hoặc hình dạng, hãy thử viết lại theo đường mẫu.".to_string()
    };

    StrokeEvaluation {
        accepted,
        score: raw_score,
        direction_ok: true,
        feedback_vi,
    }
}
