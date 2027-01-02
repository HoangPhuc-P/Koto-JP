use crate::assets::FONT_UI_FAMILY;
use crate::theme::KotoTheme;
use gpui::{
    AnyElement, Bounds, IntoElement, ParentElement, PathBuilder, Pixels, Styled, canvas, div,
    point, px,
};
use kotojp_core::models::StrokePoint;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
enum PathCmd {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    CubicTo {
        c1x: f32,
        c1y: f32,
        c2x: f32,
        c2y: f32,
        x: f32,
        y: f32,
    },
    QuadTo {
        cx: f32,
        cy: f32,
        x: f32,
        y: f32,
    },
    Close,
}

#[derive(Clone, Debug)]
struct ParsedStroke {
    cmds: Vec<PathCmd>,
    start: (f32, f32),
}

struct SvgNumScanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> SvgNumScanner<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn skip_sep(&mut self) {
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_whitespace() || b == b',' {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn next_cmd(&mut self) -> Option<char> {
        self.skip_sep();
        if self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_alphabetic() {
            let ch = self.bytes[self.pos] as char;
            self.pos += 1;
            Some(ch)
        } else {
            None
        }
    }

    fn peek_is_number(&mut self) -> bool {
        self.skip_sep();
        if self.pos >= self.bytes.len() {
            return false;
        }
        let b = self.bytes[self.pos];
        b.is_ascii_digit() || b == b'-' || b == b'+' || b == b'.'
    }

    fn next_number(&mut self) -> Option<f32> {
        self.skip_sep();
        if self.pos >= self.bytes.len() {
            return None;
        }
        let start = self.pos;
        if self.bytes[self.pos] == b'-' || self.bytes[self.pos] == b'+' {
            self.pos += 1;
        }
        let mut seen_dot = false;
        let mut seen_digit = false;
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_digit() {
                seen_digit = true;
                self.pos += 1;
            } else if b == b'.' && !seen_dot {
                seen_dot = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        if !seen_digit {
            self.pos = start;
            return None;
        }
        if self.pos < self.bytes.len()
            && (self.bytes[self.pos] == b'e' || self.bytes[self.pos] == b'E')
        {
            let exp_start = self.pos;
            self.pos += 1;
            if self.pos < self.bytes.len()
                && (self.bytes[self.pos] == b'-' || self.bytes[self.pos] == b'+')
            {
                self.pos += 1;
            }
            let mut exp_digit = false;
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                exp_digit = true;
                self.pos += 1;
            }
            if !exp_digit {
                self.pos = exp_start;
            }
        }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .ok()?
            .parse::<f32>()
            .ok()
    }
}

fn parse_svg_path(d: &str) -> Option<ParsedStroke> {
    let mut sc = SvgNumScanner::new(d);
    let mut cmds = Vec::new();
    let mut cur_x = 0.0_f32;
    let mut cur_y = 0.0_f32;
    let mut start_x = 0.0_f32;
    let mut start_y = 0.0_f32;
    let mut last_ctrl: Option<(f32, f32)> = None;
    let mut last_cmd = ' ';
    let mut current_cmd = ' ';
    let mut first_point: Option<(f32, f32)> = None;

    loop {
        if let Some(c) = sc.next_cmd() {
            current_cmd = c;
        } else if !sc.peek_is_number() {
            break;
        } else if current_cmd == 'M' {
            current_cmd = 'L';
        } else if current_cmd == 'm' {
            current_cmd = 'l';
        }

        match current_cmd {
            'M' | 'm' => {
                let (x, y) = (sc.next_number()?, sc.next_number()?);
                let (nx, ny) = if current_cmd == 'm' {
                    (cur_x + x, cur_y + y)
                } else {
                    (x, y)
                };
                cmds.push(PathCmd::MoveTo(nx, ny));
                if first_point.is_none() {
                    first_point = Some((nx, ny));
                }
                cur_x = nx;
                cur_y = ny;
                start_x = nx;
                start_y = ny;
                last_ctrl = None;
            }
            'L' | 'l' => {
                let (x, y) = (sc.next_number()?, sc.next_number()?);
                let (nx, ny) = if current_cmd == 'l' {
                    (cur_x + x, cur_y + y)
                } else {
                    (x, y)
                };
                cmds.push(PathCmd::LineTo(nx, ny));
                cur_x = nx;
                cur_y = ny;
                last_ctrl = None;
            }
            'H' | 'h' => {
                let x = sc.next_number()?;
                let nx = if current_cmd == 'h' { cur_x + x } else { x };
                cmds.push(PathCmd::LineTo(nx, cur_y));
                cur_x = nx;
                last_ctrl = None;
            }
            'V' | 'v' => {
                let y = sc.next_number()?;
                let ny = if current_cmd == 'v' { cur_y + y } else { y };
                cmds.push(PathCmd::LineTo(cur_x, ny));
                cur_y = ny;
                last_ctrl = None;
            }
            'C' | 'c' => {
                let x1 = sc.next_number()?;
                let y1 = sc.next_number()?;
                let x2 = sc.next_number()?;
                let y2 = sc.next_number()?;
                let x = sc.next_number()?;
                let y = sc.next_number()?;
                let (c1x, c1y, c2x, c2y, nx, ny) = if current_cmd == 'c' {
                    (
                        cur_x + x1,
                        cur_y + y1,
                        cur_x + x2,
                        cur_y + y2,
                        cur_x + x,
                        cur_y + y,
                    )
                } else {
                    (x1, y1, x2, y2, x, y)
                };
                cmds.push(PathCmd::CubicTo {
                    c1x,
                    c1y,
                    c2x,
                    c2y,
                    x: nx,
                    y: ny,
                });
                last_ctrl = Some((c2x, c2y));
                cur_x = nx;
                cur_y = ny;
            }
            'S' | 's' => {
                let x2 = sc.next_number()?;
                let y2 = sc.next_number()?;
                let x = sc.next_number()?;
                let y = sc.next_number()?;
                let (c1x, c1y) = if matches!(last_cmd, 'C' | 'c' | 'S' | 's')
                    && let Some((lx, ly)) = last_ctrl
                {
                    (2.0 * cur_x - lx, 2.0 * cur_y - ly)
                } else {
                    (cur_x, cur_y)
                };
                let (c2x, c2y, nx, ny) = if current_cmd == 's' {
                    (cur_x + x2, cur_y + y2, cur_x + x, cur_y + y)
                } else {
                    (x2, y2, x, y)
                };
                cmds.push(PathCmd::CubicTo {
                    c1x,
                    c1y,
                    c2x,
                    c2y,
                    x: nx,
                    y: ny,
                });
                last_ctrl = Some((c2x, c2y));
                cur_x = nx;
                cur_y = ny;
            }
            'Q' | 'q' => {
                let cx = sc.next_number()?;
                let cy = sc.next_number()?;
                let x = sc.next_number()?;
                let y = sc.next_number()?;
                let (qcx, qcy, nx, ny) = if current_cmd == 'q' {
                    (cur_x + cx, cur_y + cy, cur_x + x, cur_y + y)
                } else {
                    (cx, cy, x, y)
                };
                cmds.push(PathCmd::QuadTo {
                    cx: qcx,
                    cy: qcy,
                    x: nx,
                    y: ny,
                });
                last_ctrl = Some((qcx, qcy));
                cur_x = nx;
                cur_y = ny;
            }
            'Z' | 'z' => {
                cmds.push(PathCmd::Close);
                cur_x = start_x;
                cur_y = start_y;
                last_ctrl = None;
                current_cmd = ' ';
            }
            _ => break,
        }
        last_cmd = current_cmd;
    }

    let start = first_point?;
    if cmds.is_empty() {
        None
    } else {
        Some(ParsedStroke { cmds, start })
    }
}

fn build_stroke_path(
    stroke: &ParsedStroke,
    ox: f32,
    oy: f32,
    scale: f32,
    width_px: f32,
) -> Option<gpui::Path> {
    let mut pb = PathBuilder::stroke(px(width_px));
    for cmd in &stroke.cmds {
        match *cmd {
            PathCmd::MoveTo(x, y) => pb.move_to(point(px(ox + x * scale), px(oy + y * scale))),
            PathCmd::LineTo(x, y) => pb.line_to(point(px(ox + x * scale), px(oy + y * scale))),
            PathCmd::CubicTo {
                c1x,
                c1y,
                c2x,
                c2y,
                x,
                y,
            } => pb.cubic_bezier_to(
                point(px(ox + x * scale), px(oy + y * scale)),
                point(px(ox + c1x * scale), px(oy + c1y * scale)),
                point(px(ox + c2x * scale), px(oy + c2y * scale)),
            ),
            PathCmd::QuadTo { cx, cy, x, y } => pb.curve_to(
                point(px(ox + x * scale), px(oy + y * scale)),
                point(px(ox + cx * scale), px(oy + cy * scale)),
            ),
            PathCmd::Close => pb.close(),
        }
    }
    pb.build().ok()
}

pub fn render_kanji_stroke_diagram(
    stroke_paths: &str,
    step: Option<usize>,
    size_px: f32,
    theme: &KotoTheme,
) -> AnyElement {
    let parsed: Vec<ParsedStroke> = stroke_paths
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter_map(parse_svg_path)
        .collect();
    let total = parsed.len();
    let visible_count = step.unwrap_or(total).min(total);
    let highlight_idx = if step.is_some() && visible_count > 0 {
        Some(visible_count - 1)
    } else {
        None
    };

    let guide_color = theme.border_strong.opacity(0.55);
    let done_color = theme.text_primary;
    let active_color = theme.accent;
    let pad = 8.0_f32;
    let inner = (size_px - pad * 2.0).max(20.0);
    let scale = inner / 109.0;

    let parsed_for_paint = parsed.clone();
    let stroke_canvas = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let ox = f32::from(bounds.origin.x) + pad;
            let oy = f32::from(bounds.origin.y) + pad;
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let bx = f32::from(bounds.origin.x);
            let by = f32::from(bounds.origin.y);

            // Center calligraphy crosshairs
            let mut cross = PathBuilder::stroke(px(1.0));
            cross.move_to(point(px(bx + w * 0.5), px(by + 4.0)));
            cross.line_to(point(px(bx + w * 0.5), px(by + h - 4.0)));
            cross.move_to(point(px(bx + 4.0), px(by + h * 0.5)));
            cross.line_to(point(px(bx + w - 4.0), px(by + h * 0.5)));
            if let Ok(cp) = cross.build() {
                window.paint_path(cp, guide_color);
            }

            // Pass 1: Ghost guide of remaining strokes
            for stroke in parsed_for_paint.iter().skip(visible_count) {
                if let Some(p) = build_stroke_path(stroke, ox, oy, scale, 3.0) {
                    window.paint_path(p, guide_color);
                }
            }

            // Pass 2: Drawn strokes
            for (i, stroke) in parsed_for_paint.iter().take(visible_count).enumerate() {
                let is_active = highlight_idx == Some(i);
                let col = if is_active { active_color } else { done_color };
                let sw = if is_active { 4.2 } else { 3.4 };
                if let Some(p) = build_stroke_path(stroke, ox, oy, scale, sw) {
                    window.paint_path(p, col);
                }
            }
        },
    )
    .size_full();

    let mut container = div()
        .relative()
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .rounded(px(12.0))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .overflow_hidden()
        .child(stroke_canvas);

    // Small numbered stroke-start markers
    for (i, st) in parsed.iter().take(visible_count).enumerate() {
        let is_active = highlight_idx == Some(i);
        let nx = (pad + st.start.0 * scale - 6.0).clamp(1.0, size_px - 14.0);
        let ny = (pad + st.start.1 * scale - 6.0).clamp(1.0, size_px - 14.0);
        container = container.child(
            div()
                .absolute()
                .left(px(nx))
                .top(px(ny))
                .size(px(13.0))
                .rounded_full()
                .bg(if is_active {
                    theme.accent
                } else {
                    theme.primary_soft
                })
                .flex()
                .items_center()
                .justify_center()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(8.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(if is_active {
                    theme.on_primary
                } else {
                    theme.on_primary_soft
                })
                .child(format!("{}", i + 1)),
        );
    }

    container.into_any_element()
}

pub fn map_pixel_to_kanjivg(
    pos: gpui::Point<Pixels>,
    bounds: Bounds<Pixels>,
    pad: f32,
    size_px: f32,
) -> StrokePoint {
    let bx = f32::from(bounds.origin.x);
    let by = f32::from(bounds.origin.y);
    let inner = (size_px - pad * 2.0).max(20.0);
    let x = ((f32::from(pos.x) - bx - pad) / inner * 109.0).clamp(0.0, 109.0);
    let y = ((f32::from(pos.y) - by - pad) / inner * 109.0).clamp(0.0, 109.0);
    StrokePoint { x, y }
}

pub struct KanjiDrawCanvasProps<'a> {
    pub stroke_paths: &'a str,
    pub current_stroke_idx: usize,
    pub completed_user_strokes: &'a [Vec<StrokePoint>],
    pub active_user_points: &'a [StrokePoint],
    pub show_hint: bool,
    pub size_px: f32,
    pub bounds_slot: Rc<Cell<Bounds<Pixels>>>,
}

pub fn render_kanji_draw_canvas(props: KanjiDrawCanvasProps<'_>, theme: &KotoTheme) -> AnyElement {
    let KanjiDrawCanvasProps {
        stroke_paths,
        current_stroke_idx,
        completed_user_strokes,
        active_user_points,
        show_hint,
        size_px,
        bounds_slot,
    } = props;
    let parsed: Vec<ParsedStroke> = stroke_paths
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter_map(parse_svg_path)
        .collect();
    let pad = 8.0_f32;
    let inner = (size_px - pad * 2.0).max(20.0);
    let scale = inner / 109.0;

    let guide_color = theme.border;
    let hint_color = theme.primary;
    let done_color = theme.good;
    let active_ink = theme.accent;
    let done_user: Vec<Vec<StrokePoint>> = completed_user_strokes.to_vec();
    let cur_user: Vec<StrokePoint> = active_user_points.to_vec();
    let parsed_for_paint = parsed.clone();
    let bounds_for_paint = bounds_slot;

    let stroke_canvas = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            bounds_for_paint.set(bounds);
            let ox = f32::from(bounds.origin.x) + pad;
            let oy = f32::from(bounds.origin.y) + pad;
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let bx = f32::from(bounds.origin.x);
            let by = f32::from(bounds.origin.y);

            // Calligraphy crosshairs
            let mut cross = PathBuilder::stroke(px(1.0));
            cross.move_to(point(px(bx + w * 0.5), px(by + 4.0)));
            cross.line_to(point(px(bx + w * 0.5), px(by + h - 4.0)));
            cross.move_to(point(px(bx + 4.0), px(by + h * 0.5)));
            cross.line_to(point(px(bx + w - 4.0), px(by + h * 0.5)));
            if let Ok(cp) = cross.build() {
                window.paint_path(cp, guide_color);
            }

            // Faint ghost template of all KanjiVG strokes
            for (i, stroke) in parsed_for_paint.iter().enumerate() {
                let col = if show_hint && i == current_stroke_idx {
                    hint_color
                } else {
                    guide_color
                };
                let width = if show_hint && i == current_stroke_idx {
                    4.2
                } else {
                    2.6
                };
                if let Some(p) = build_stroke_path(stroke, ox, oy, scale, width) {
                    window.paint_path(p, col);
                }
            }

            // Accepted user strokes
            for pts in &done_user {
                if pts.len() >= 2 {
                    let mut pb = PathBuilder::stroke(px(4.2));
                    pb.move_to(point(px(ox + pts[0].x * scale), px(oy + pts[0].y * scale)));
                    for pt in pts.iter().skip(1) {
                        pb.line_to(point(px(ox + pt.x * scale), px(oy + pt.y * scale)));
                    }
                    if let Ok(p) = pb.build() {
                        window.paint_path(p, done_color);
                    }
                }
            }

            // Live user ink trail
            if cur_user.len() >= 2 {
                let mut pb = PathBuilder::stroke(px(4.6));
                pb.move_to(point(
                    px(ox + cur_user[0].x * scale),
                    px(oy + cur_user[0].y * scale),
                ));
                for pt in cur_user.iter().skip(1) {
                    pb.line_to(point(px(ox + pt.x * scale), px(oy + pt.y * scale)));
                }
                if let Ok(p) = pb.build() {
                    window.paint_path(p, active_ink);
                }
            }
        },
    )
    .size_full();

    let mut container = div()
        .relative()
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .rounded(px(12.0))
        .bg(theme.surface)
        .border_2()
        .border_color(if show_hint {
            theme.primary
        } else {
            theme.border_strong
        })
        .overflow_hidden()
        .child(stroke_canvas);

    // Start marker dot for the expected current stroke
    if let Some(target) = parsed.get(current_stroke_idx) {
        let nx = (pad + target.start.0 * scale - 7.0).clamp(1.0, size_px - 16.0);
        let ny = (pad + target.start.1 * scale - 7.0).clamp(1.0, size_px - 16.0);
        container = container.child(
            div()
                .absolute()
                .left(px(nx))
                .top(px(ny))
                .size(px(15.0))
                .rounded_full()
                .bg(theme.primary_soft)
                .border_1()
                .border_color(theme.primary)
                .flex()
                .items_center()
                .justify_center()
                .font_family(FONT_UI_FAMILY)
                .text_size(px(9.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.on_primary_soft)
                .child(format!("{}", current_stroke_idx + 1)),
        );
    }

    container.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_kanjivg_water_strokes() {
        let mizu = [
            "M52.77,15.08c1.08,1.08,1.67,2.49,1.76,5.52c0.4,14.55-0.26,62.16-0.26,67.12c0,9.78-7.52,0.03-9.02-1.22",
            "M18.5,45.75c1.75,0.62,3.7,0.8,5.25,0.5c3.5-0.67,11.84-3.39,14.75-4.25c2.5-0.74,4.23,1.01,3.5,3.25c-3.38,10.38-12.75,24.62-23.5,31",
            "M81.22,27.5c0,1.25-0.37,2.28-1.08,3.11C74.88,36.75,68.25,42,58.25,47",
            "M57,46c8.95,9.77,20.43,21.48,29.37,27.71c2.58,1.8,5.08,3.62,8.13,4.54",
        ];
        for d in mizu {
            let parsed = parse_svg_path(d).expect("valid KanjiVG stroke");
            assert!(parsed.cmds.len() >= 2);
            assert!(parsed.start.0 > 0.0 && parsed.start.0 < 109.0);
            assert!(parsed.start.1 > 0.0 && parsed.start.1 < 109.0);
        }
    }
}
