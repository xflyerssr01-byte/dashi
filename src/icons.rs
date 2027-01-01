//! Hand-drawn vector icons. Keeping icons as painter primitives avoids icon
//! fonts, keeps stroke weights consistent, and scales cleanly with DPI.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, vec2};
use std::f32::consts::PI;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Icon {
    Home,
    Sun,
    Doc,
    Note,
    Code,
    Search,
    Plus,
    Check,
    ArrowLeft,
    ArrowRight,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    Star,
    StarFilled,
    Play,
    Trash,
    Folder,
    Close,
    Calendar,
    Sparkle,
    Leaf,
    Clock,
    Export,
    Terminal,
    Edit,
    Eye,
    Refresh,
    Info,
    Bolt,
    Stop,
    Lock,
    Filter,
}

fn p(c: Pos2, s: f32, x: f32, y: f32) -> Pos2 {
    c + vec2((x - 12.0) * s, (y - 12.0) * s)
}

fn line(painter: &Painter, c: Pos2, s: f32, a: (f32, f32), b: (f32, f32), stroke: Stroke) {
    painter.line_segment([p(c, s, a.0, a.1), p(c, s, b.0, b.1)], stroke);
}

fn poly(painter: &Painter, c: Pos2, s: f32, pts: &[(f32, f32)], stroke: Stroke) {
    let points: Vec<Pos2> = pts.iter().map(|&(x, y)| p(c, s, x, y)).collect();
    painter.add(Shape::line(points, stroke));
}

fn closed_poly(painter: &Painter, c: Pos2, s: f32, pts: &[(f32, f32)], stroke: Stroke) {
    let mut points: Vec<Pos2> = pts.iter().map(|&(x, y)| p(c, s, x, y)).collect();
    if let Some(&first) = points.first() {
        points.push(first);
    }
    painter.add(Shape::line(points, stroke));
}

fn star_points(c: Pos2, outer: f32, inner: f32) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let angle = -PI / 2.0 + i as f32 * PI / 5.0;
        let r = if i % 2 == 0 { outer } else { inner };
        pts.push(c + vec2(angle.cos() * r, angle.sin() * r));
    }
    pts
}

/// Paint a leaf silhouette centered at `center`, pointing along `angle`.
pub fn paint_leaf(painter: &Painter, center: Pos2, length: f32, width: f32, angle: f32, color: Color32) {
    let dir = vec2(angle.cos(), angle.sin());
    let perp = vec2(-angle.sin(), angle.cos());
    let n = 18;
    let mut pts = Vec::with_capacity(n * 2 + 1);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let w = width * 0.5 * (PI * t).sin().powf(0.82);
        pts.push(center + dir * (-length * 0.5 + length * t) + perp * w);
    }
    for i in (0..=n).rev() {
        let t = i as f32 / n as f32;
        let w = width * 0.5 * (PI * t).sin().powf(0.82);
        pts.push(center + dir * (-length * 0.5 + length * t) - perp * w);
    }
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// The Planme mark: a small sprout on a soft tile.
pub fn paint_logo(painter: &Painter, rect: Rect, bg: Color32, fg: Color32) {
    let s = rect.width().min(rect.height());
    let r = egui::CornerRadius::same((s * 0.28).round().clamp(0.0, 255.0) as u8);
    painter.rect_filled(rect, r, bg);
    let c = rect.center();
    let stem = Stroke::new((s * 0.075).max(1.2), fg);
    painter.line_segment(
        [c + vec2(0.0, s * 0.25), c + vec2(0.0, -s * 0.14)],
        stem,
    );
    // Left leaf
    paint_leaf(
        painter,
        c + vec2(-s * 0.16, s * 0.06),
        s * 0.38,
        s * 0.23,
        PI * 0.86,
        fg,
    );
    // Right leaf
    paint_leaf(
        painter,
        c + vec2(s * 0.16, -s * 0.02),
        s * 0.42,
        s * 0.25,
        -PI * 0.22,
        fg,
    );
    // Top bud
    paint_leaf(
        painter,
        c + vec2(0.0, -s * 0.24),
        s * 0.26,
        s * 0.15,
        -PI * 0.5,
        fg,
    );
}

fn arc_points(center: Pos2, radius: f32, start: f32, end: f32, steps: usize) -> Vec<Pos2> {
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = start + (end - start) * t;
            center + vec2(a.cos() * radius, a.sin() * radius)
        })
        .collect()
}

pub fn paint(painter: &Painter, icon: Icon, rect: Rect, color: Color32, stroke_width: f32) {
    let s = rect.width().min(rect.height()) / 24.0;
    let c = rect.center();
    let stroke = Stroke::new(stroke_width, color);
    match icon {
        Icon::Home => {
            poly(painter, c, s, &[(3.2, 10.8), (12.0, 3.6), (20.8, 10.8)], stroke);
            poly(
                painter,
                c,
                s,
                &[(5.3, 9.8), (5.3, 20.0), (9.6, 20.0), (9.6, 14.2), (14.4, 14.2), (14.4, 20.0), (18.7, 20.0), (18.7, 9.8)],
                stroke,
            );
        }
        Icon::Sun => {
            painter.circle_stroke(c, 4.1 * s, stroke);
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                let dir = vec2(a.cos(), a.sin());
                painter.line_segment([c + dir * 7.0 * s, c + dir * 9.6 * s], stroke);
            }
        }
        Icon::Doc => {
            painter.rect_stroke(
                Rect::from_min_max(p(c, s, 5.5, 3.2), p(c, s, 18.5, 20.8)),
                egui::CornerRadius::same((2.2 * s).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            line(painter, c, s, (8.8, 8.4), (15.2, 8.4), stroke);
            line(painter, c, s, (8.8, 12.0), (15.2, 12.0), stroke);
            line(painter, c, s, (8.8, 15.6), (13.2, 15.6), stroke);
        }
        Icon::Note => {
            painter.rect_stroke(
                Rect::from_min_max(p(c, s, 4.8, 4.0), p(c, s, 19.2, 20.0)),
                egui::CornerRadius::same((2.6 * s).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            poly(painter, c, s, &[(13.4, 4.0), (13.4, 9.3), (19.2, 9.3)], stroke);
            line(painter, c, s, (8.2, 13.2), (15.0, 13.2), stroke);
            line(painter, c, s, (8.2, 16.3), (12.8, 16.3), stroke);
        }
        Icon::Code => {
            poly(painter, c, s, &[(8.0, 7.0), (3.0, 12.0), (8.0, 17.0)], stroke);
            poly(painter, c, s, &[(16.0, 7.0), (21.0, 12.0), (16.0, 17.0)], stroke);
            line(painter, c, s, (13.8, 5.0), (10.2, 19.0), stroke);
        }
        Icon::Search => {
            painter.circle_stroke(p(c, s, 10.6, 10.6), 6.1 * s, stroke);
            line(painter, c, s, (15.2, 15.2), (20.0, 20.0), stroke);
        }
        Icon::Plus => {
            line(painter, c, s, (12.0, 5.0), (12.0, 19.0), stroke);
            line(painter, c, s, (5.0, 12.0), (19.0, 12.0), stroke);
        }
        Icon::Check => {
            poly(painter, c, s, &[(5.0, 12.6), (9.8, 17.3), (19.0, 7.2)], stroke);
        }
        Icon::ArrowLeft => {
            line(painter, c, s, (19.5, 12.0), (4.8, 12.0), stroke);
            poly(painter, c, s, &[(10.4, 6.0), (4.8, 12.0), (10.4, 18.0)], stroke);
        }
        Icon::ArrowRight => {
            line(painter, c, s, (4.5, 12.0), (19.2, 12.0), stroke);
            poly(painter, c, s, &[(13.6, 6.0), (19.2, 12.0), (13.6, 18.0)], stroke);
        }
        Icon::ChevronDown => poly(painter, c, s, &[(6.0, 9.2), (12.0, 15.2), (18.0, 9.2)], stroke),
        Icon::ChevronLeft => poly(painter, c, s, &[(14.8, 5.5), (8.3, 12.0), (14.8, 18.5)], stroke),
        Icon::ChevronRight => poly(painter, c, s, &[(9.2, 5.5), (15.7, 12.0), (9.2, 18.5)], stroke),
        Icon::Star => {
            let pts = star_points(p(c, s, 12.0, 12.4), 9.0 * s, 4.1 * s);
            let mut line_pts = pts.clone();
            line_pts.push(pts[0]);
            painter.add(Shape::line(line_pts, stroke));
        }
        Icon::StarFilled => {
            let pts = star_points(p(c, s, 12.0, 12.4), 9.0 * s, 4.1 * s);
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Play => {
            let pts = vec![p(c, s, 8.2, 4.8), p(c, s, 19.3, 12.0), p(c, s, 8.2, 19.2)];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Stop => {
            let r = Rect::from_center_size(c, vec2(9.0 * s, 9.0 * s));
            painter.rect_filled(r, egui::CornerRadius::same((1.8 * s) as u8), color);
        }
        Icon::Trash => {
            line(painter, c, s, (4.0, 7.0), (20.0, 7.0), stroke);
            poly(painter, c, s, &[(9.2, 7.0), (9.2, 4.6), (14.8, 4.6), (14.8, 7.0)], stroke);
            poly(painter, c, s, &[(6.4, 7.0), (7.4, 20.0), (16.6, 20.0), (17.6, 7.0)], stroke);
            line(painter, c, s, (10.3, 10.6), (10.7, 16.6), stroke);
            line(painter, c, s, (13.7, 10.6), (13.3, 16.6), stroke);
        }
        Icon::Folder => {
            closed_poly(
                painter,
                c,
                s,
                &[(3.0, 6.8), (9.2, 6.8), (11.3, 9.1), (21.0, 9.1), (21.0, 19.2), (3.0, 19.2)],
                stroke,
            );
        }
        Icon::Close => {
            line(painter, c, s, (6.0, 6.0), (18.0, 18.0), stroke);
            line(painter, c, s, (18.0, 6.0), (6.0, 18.0), stroke);
        }
        Icon::Calendar => {
            painter.rect_stroke(
                Rect::from_min_max(p(c, s, 4.0, 5.2), p(c, s, 20.0, 20.0)),
                egui::CornerRadius::same((2.8 * s).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            line(painter, c, s, (4.0, 10.0), (20.0, 10.0), stroke);
            line(painter, c, s, (8.2, 3.0), (8.2, 7.0), stroke);
            line(painter, c, s, (15.8, 3.0), (15.8, 7.0), stroke);
            painter.circle_filled(p(c, s, 9.0, 14.4), 1.1 * s, color);
            painter.circle_filled(p(c, s, 13.0, 14.4), 1.1 * s, color);
        }
        Icon::Sparkle => {
            let pts = star_points(p(c, s, 10.2, 10.0), 7.6 * s, 2.3 * s);
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
            let pts2 = star_points(p(c, s, 18.2, 17.4), 4.0 * s, 1.25 * s);
            painter.add(Shape::convex_polygon(pts2, color, Stroke::NONE));
        }
        Icon::Leaf => {
            paint_leaf(painter, p(c, s, 12.0, 12.2), 18.5 * s, 11.0 * s, -PI * 0.28, color);
            let vein = Stroke::new((stroke_width * 0.72).max(1.0), mix_to_bg(color));
            painter.line_segment([p(c, s, 5.4, 18.6), p(c, s, 15.5, 8.5)], vein);
        }
        Icon::Clock => {
            painter.circle_stroke(c, 8.3 * s, stroke);
            poly(painter, c, s, &[(12.0, 6.8), (12.0, 12.2), (15.8, 14.5)], stroke);
        }
        Icon::Export => {
            line(painter, c, s, (12.0, 15.2), (12.0, 3.8), stroke);
            poly(painter, c, s, &[(7.6, 8.0), (12.0, 3.8), (16.4, 8.0)], stroke);
            poly(painter, c, s, &[(4.8, 13.4), (4.8, 20.0), (19.2, 20.0), (19.2, 13.4)], stroke);
        }
        Icon::Terminal => {
            painter.rect_stroke(
                Rect::from_min_max(p(c, s, 2.8, 4.4), p(c, s, 21.2, 19.6)),
                egui::CornerRadius::same((2.6 * s).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            poly(painter, c, s, &[(6.8, 9.0), (10.4, 12.2), (6.8, 15.4)], stroke);
            line(painter, c, s, (12.6, 15.6), (17.0, 15.6), stroke);
        }
        Icon::Edit => {
            poly(
                painter,
                c,
                s,
                &[(4.0, 20.0), (5.0, 15.4), (16.4, 4.0), (20.0, 7.6), (8.6, 19.0), (4.0, 20.0)],
                stroke,
            );
            line(painter, c, s, (14.0, 6.4), (17.6, 10.0), stroke);
        }
        Icon::Eye => {
            let top = arc_points(p(c, s, 12.0, 18.0), 9.0 * s, -2.05, -1.09, 12);
            let mut pts: Vec<Pos2> = top.into_iter().map(|q| q + vec2(0.0, 3.2 * s)).collect();
            let bottom = arc_points(p(c, s, 12.0, 6.0), 9.0 * s, 1.09, 2.05, 12);
            pts.extend(bottom.into_iter().map(|q| q + vec2(0.0, -3.2 * s)));
            painter.add(Shape::line(pts, stroke));
            painter.circle_stroke(c, 2.7 * s, stroke);
        }
        Icon::Refresh => {
            let radius = 7.2 * s;
            let end_angle = PI * 1.12;
            let pts = arc_points(c, radius, -PI * 0.35, end_angle, 28);
            painter.add(Shape::line(pts, stroke));
            let radial = vec2(end_angle.cos(), end_angle.sin());
            let tangent = vec2(-end_angle.sin(), end_angle.cos());
            let end = c + radial * radius;
            let tip = end + tangent * (2.6 * s);
            let wing_a = end - tangent * (2.4 * s) + radial * (2.6 * s);
            let wing_b = end - tangent * (2.4 * s) - radial * (2.6 * s);
            painter.add(Shape::line(vec![wing_a, tip, wing_b], stroke));
        }
        Icon::Info => {
            painter.circle_stroke(c, 8.6 * s, stroke);
            line(painter, c, s, (12.0, 11.0), (12.0, 16.6), stroke);
            painter.circle_filled(p(c, s, 12.0, 7.7), 1.1 * s, color);
        }
        Icon::Bolt => {
            let pts = vec![
                p(c, s, 13.2, 2.4),
                p(c, s, 5.2, 13.0),
                p(c, s, 11.0, 13.0),
                p(c, s, 9.8, 21.6),
                p(c, s, 18.8, 10.4),
                p(c, s, 13.0, 10.4),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Lock => {
            painter.rect_stroke(
                Rect::from_min_max(p(c, s, 5.0, 10.4), p(c, s, 19.0, 20.2)),
                egui::CornerRadius::same((2.6 * s).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            let pts = arc_points(p(c, s, 12.0, 10.4), 4.4 * s, PI, 2.0 * PI, 14);
            painter.add(Shape::line(pts, stroke));
            painter.circle_filled(p(c, s, 12.0, 15.2), 1.2 * s, color);
        }
        Icon::Filter => {
            poly(painter, c, s, &[(4.0, 6.0), (20.0, 6.0), (14.0, 12.6), (14.0, 19.0), (10.0, 17.2), (10.0, 12.6), (4.0, 6.0)], stroke);
        }
    }
}

fn mix_to_bg(color: Color32) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 110)
}

/// Small animated loading arc.
pub fn paint_spinner(painter: &Painter, center: Pos2, radius: f32, time: f32, color: Color32, bg: Color32) {
    painter.circle_stroke(center, radius, Stroke::new(2.2, bg));
    let start = time * 3.2;
    let pts = arc_points(center, radius, start, start + PI * 1.25, 18);
    painter.add(Shape::line(pts, Stroke::new(2.2, color)));
}

pub fn vec2_len(v: Vec2) -> f32 {
    (v.x * v.x + v.y * v.y).sqrt()
}

/// A tiny leaf, useful as a decorative bullet or streak mark.
pub fn paint_spark(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let pts = star_points(center, radius, radius * 0.3);
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}
