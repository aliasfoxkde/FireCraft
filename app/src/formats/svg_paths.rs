use crate::doc::PathHandles;
use eframe::egui::Vec2;

/// Serialize path anchors and relative cubic handles as editable SVG path data.
pub(super) fn path_svg_data(points: &[Vec2], handles: &[PathHandles], closed: bool) -> String {
    let Some(first) = points.first() else {
        return String::new();
    };
    let mut commands = format!("M {},{}", first.x, first.y);
    let segment_count = if closed {
        points.len()
    } else {
        points.len().saturating_sub(1)
    };
    for index in 0..segment_count {
        let next = (index + 1) % points.len();
        let start = points[index];
        let end = points[next];
        let start_handle = handles.get(index).copied().unwrap_or_default();
        let end_handle = handles.get(next).copied().unwrap_or_default();
        let control1 = start + start_handle.outgoing;
        let control2 = end + end_handle.incoming;
        if start_handle.outgoing.length_sq() <= f32::EPSILON
            && end_handle.incoming.length_sq() <= f32::EPSILON
        {
            commands.push_str(&format!(" L {},{}", end.x, end.y));
        } else {
            commands.push_str(&format!(
                " C {},{} {},{} {},{}",
                control1.x, control1.y, control2.x, control2.y, end.x, end.y
            ));
        }
    }
    if closed {
        commands.push_str(" Z");
    }
    commands
}
pub(super) fn parse_svg_path_data(d: &str) -> Vec<(Vec<Vec2>, Vec<crate::doc::PathHandles>, bool)> {
    struct PathScanner<'a> {
        bytes: &'a [u8],
        pos: usize,
    }
    impl<'a> PathScanner<'a> {
        fn skip_sep(&mut self) {
            while self.pos < self.bytes.len()
                && (self.bytes[self.pos].is_ascii_whitespace() || self.bytes[self.pos] == b',')
            {
                self.pos += 1;
            }
        }
        fn peek_cmd(&mut self) -> Option<char> {
            self.skip_sep();
            if self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_alphabetic() {
                Some(self.bytes[self.pos] as char)
            } else {
                None
            }
        }
        fn next_num(&mut self) -> Option<f32> {
            self.skip_sep();
            let start = self.pos;
            if self.pos < self.bytes.len()
                && (self.bytes[self.pos] == b'+' || self.bytes[self.pos] == b'-')
            {
                self.pos += 1;
            }
            let mut saw_digit = false;
            let mut saw_dot = false;
            while self.pos < self.bytes.len() {
                let b = self.bytes[self.pos];
                if b.is_ascii_digit() {
                    saw_digit = true;
                    self.pos += 1;
                } else if b == b'.' && !saw_dot {
                    saw_dot = true;
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if !saw_digit {
                self.pos = start;
                return None;
            }
            if self.pos < self.bytes.len()
                && (self.bytes[self.pos] == b'e' || self.bytes[self.pos] == b'E')
            {
                let exp_save = self.pos;
                self.pos += 1;
                if self.pos < self.bytes.len()
                    && (self.bytes[self.pos] == b'+' || self.bytes[self.pos] == b'-')
                {
                    self.pos += 1;
                }
                let mut exp_digits = false;
                while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                    exp_digits = true;
                    self.pos += 1;
                }
                if !exp_digits {
                    self.pos = exp_save;
                }
            }
            std::str::from_utf8(&self.bytes[start..self.pos])
                .ok()
                .and_then(|s| s.parse::<f32>().ok())
        }
        fn next_flag(&mut self) -> Option<bool> {
            self.skip_sep();
            if self.pos < self.bytes.len()
                && (self.bytes[self.pos] == b'0' || self.bytes[self.pos] == b'1')
            {
                let v = self.bytes[self.pos] == b'1';
                self.pos += 1;
                Some(v)
            } else {
                None
            }
        }
    }

    let mut scanner = PathScanner {
        bytes: d.as_bytes(),
        pos: 0,
    };
    let mut subpaths: Vec<(Vec<Vec2>, Vec<crate::doc::PathHandles>, bool)> = Vec::new();
    let mut pts: Vec<Vec2> = Vec::new();
    let mut handles: Vec<crate::doc::PathHandles> = Vec::new();
    let mut cur = Vec2::ZERO;
    let mut start = Vec2::ZERO;
    let mut prev_cubic_ctrl: Option<Vec2> = None;
    let mut prev_quad_ctrl: Option<Vec2> = None;
    let mut cmd = ' ';

    let flush_subpath =
        |pts: &mut Vec<Vec2>,
         handles: &mut Vec<crate::doc::PathHandles>,
         closed: bool,
         subpaths: &mut Vec<(Vec<Vec2>, Vec<crate::doc::PathHandles>, bool)>| {
            if pts.len() >= 2 {
                subpaths.push((std::mem::take(pts), std::mem::take(handles), closed));
            } else {
                pts.clear();
                handles.clear();
            }
        };

    loop {
        if let Some(c) = scanner.peek_cmd() {
            scanner.pos += 1;
            cmd = c;
            if matches!(cmd, 'Z' | 'z') {
                flush_subpath(&mut pts, &mut handles, true, &mut subpaths);
                cur = start;
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
                continue;
            }
        } else if matches!(cmd, ' ' | 'Z' | 'z') {
            break;
        }

        let rel = cmd.is_ascii_lowercase();
        let base = if rel { cur } else { Vec2::ZERO };
        match cmd {
            'M' | 'm' => {
                let (Some(x), Some(y)) = (scanner.next_num(), scanner.next_num()) else {
                    break;
                };
                flush_subpath(&mut pts, &mut handles, false, &mut subpaths);
                cur = base + Vec2::new(x, y);
                start = cur;
                pts.push(cur);
                handles.push(crate::doc::PathHandles::default());
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
                cmd = if rel { 'l' } else { 'L' };
            }
            'L' | 'l' => {
                let (Some(x), Some(y)) = (scanner.next_num(), scanner.next_num()) else {
                    break;
                };
                cur = base + Vec2::new(x, y);
                pts.push(cur);
                handles.push(crate::doc::PathHandles::default());
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
            }
            'H' | 'h' => {
                let Some(x) = scanner.next_num() else {
                    break;
                };
                cur.x = if rel { cur.x + x } else { x };
                pts.push(cur);
                handles.push(crate::doc::PathHandles::default());
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
            }
            'V' | 'v' => {
                let Some(y) = scanner.next_num() else {
                    break;
                };
                cur.y = if rel { cur.y + y } else { y };
                pts.push(cur);
                handles.push(crate::doc::PathHandles::default());
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
            }
            'C' | 'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                ) else {
                    break;
                };
                let c1 = base + Vec2::new(x1, y1);
                let c2 = base + Vec2::new(x2, y2);
                let end = base + Vec2::new(x, y);
                if let Some(last_h) = handles.last_mut() {
                    last_h.outgoing = c1 - cur;
                }
                pts.push(end);
                handles.push(crate::doc::PathHandles {
                    incoming: c2 - end,
                    outgoing: Vec2::ZERO,
                });
                prev_cubic_ctrl = Some(c2);
                prev_quad_ctrl = None;
                cur = end;
            }
            'S' | 's' => {
                let (Some(x2), Some(y2), Some(x), Some(y)) = (
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                ) else {
                    break;
                };
                let c1 = prev_cubic_ctrl.map_or(cur, |pc| cur * 2.0 - pc);
                let c2 = base + Vec2::new(x2, y2);
                let end = base + Vec2::new(x, y);
                if let Some(last_h) = handles.last_mut() {
                    last_h.outgoing = c1 - cur;
                }
                pts.push(end);
                handles.push(crate::doc::PathHandles {
                    incoming: c2 - end,
                    outgoing: Vec2::ZERO,
                });
                prev_cubic_ctrl = Some(c2);
                prev_quad_ctrl = None;
                cur = end;
            }
            'Q' | 'q' => {
                let (Some(qx), Some(qy), Some(x), Some(y)) = (
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                ) else {
                    break;
                };
                let q = base + Vec2::new(qx, qy);
                let end = base + Vec2::new(x, y);
                if let Some(last_h) = handles.last_mut() {
                    last_h.outgoing = (q - cur) * (2.0 / 3.0);
                }
                pts.push(end);
                handles.push(crate::doc::PathHandles {
                    incoming: (q - end) * (2.0 / 3.0),
                    outgoing: Vec2::ZERO,
                });
                prev_quad_ctrl = Some(q);
                prev_cubic_ctrl = None;
                cur = end;
            }
            'T' | 't' => {
                let (Some(x), Some(y)) = (scanner.next_num(), scanner.next_num()) else {
                    break;
                };
                let q = prev_quad_ctrl.map_or(cur, |pq| cur * 2.0 - pq);
                let end = base + Vec2::new(x, y);
                if let Some(last_h) = handles.last_mut() {
                    last_h.outgoing = (q - cur) * (2.0 / 3.0);
                }
                pts.push(end);
                handles.push(crate::doc::PathHandles {
                    incoming: (q - end) * (2.0 / 3.0),
                    outgoing: Vec2::ZERO,
                });
                prev_quad_ctrl = Some(q);
                prev_cubic_ctrl = None;
                cur = end;
            }
            'A' | 'a' => {
                let (Some(rx), Some(ry), Some(_rot), Some(large), Some(sweep), Some(x), Some(y)) = (
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_flag(),
                    scanner.next_flag(),
                    scanner.next_num(),
                    scanner.next_num(),
                ) else {
                    break;
                };
                let end = base + Vec2::new(x, y);
                let steps = 8usize;
                let mid_chord = (cur + end) * 0.5;
                let dir = end - cur;
                let perp = Vec2::new(-dir.y, dir.x).normalized();
                let sag = (rx.max(ry) * 0.25).min(dir.length() * 0.5);
                let sign = if large ^ sweep { -1.0 } else { 1.0 };
                let ctrl = mid_chord + perp * sag * sign;
                for s in 1..=steps {
                    let t = s as f32 / steps as f32;
                    let omt = 1.0 - t;
                    let p = cur * (omt * omt) + ctrl * (2.0 * omt * t) + end * (t * t);
                    pts.push(p);
                    handles.push(crate::doc::PathHandles::default());
                }
                cur = end;
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
            }
            _ => break,
        }
    }
    flush_subpath(&mut pts, &mut handles, false, &mut subpaths);
    subpaths
}
