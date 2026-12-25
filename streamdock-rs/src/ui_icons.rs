use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Response, Sense, Stroke, Vec2};

#[derive(Debug, Clone, Copy)]
pub enum IconKind {
    Home,
    Waffle,
    Search,
    Plus,
    Minus,
    Close,
    Folder,
    Pin,
    Settings,
    Download,
    Warning,
    Back,
    Forward,
    Reload,
    More,
    Lock,
    Unlock,
    ChevronUp,
    ChevronDown,
    ExternalLink,
    Copy,
    Trash,
    Edit,
    Sort,
    Tab,
    DevTools,
    Refresh,
    Puzzle,
    Shield,
    Eye,
    EyeOff,
    Bookmark,
    BookmarkFilled,
    ObsCapture,
}

pub fn draw_icon(painter: &egui::Painter, rect: Rect, kind: IconKind, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new((s * 0.20).clamp(1.25, 2.0), color);

    match kind {
        IconKind::Home => {
            // Roof
            let top = Pos2::new(c.x, c.y - s * 0.78);
            let left = Pos2::new(c.x - s * 0.82, c.y - s * 0.05);
            let right = Pos2::new(c.x + s * 0.82, c.y - s * 0.05);
            painter.line_segment([left, top], stroke);
            painter.line_segment([top, right], stroke);
            // Body
            let bl = Pos2::new(c.x - s * 0.56, c.y + s * 0.72);
            let br = Pos2::new(c.x + s * 0.56, c.y + s * 0.72);
            let tl = Pos2::new(c.x - s * 0.56, c.y - s * 0.20);
            let tr = Pos2::new(c.x + s * 0.56, c.y - s * 0.20);
            painter.line_segment([tl, bl], stroke);
            painter.line_segment([bl, br], stroke);
            painter.line_segment([br, tr], stroke);
        }
        IconKind::Waffle => {
            let dot = (s * 0.24).max(1.5);
            for gy in -1..=1 {
                for gx in -1..=1 {
                    let p = Pos2::new(c.x + gx as f32 * s * 0.54, c.y + gy as f32 * s * 0.54);
                    painter.rect_filled(Rect::from_center_size(p, Vec2::splat(dot * 1.4)), CornerRadius::same(1), color);
                }
            }
        }
        IconKind::Search => {
            let center = Pos2::new(c.x - s * 0.14, c.y - s * 0.14);
            let r = s * 0.52;
            painter.circle_stroke(center, r, stroke);
            let handle_start = Pos2::new(center.x + r * 0.70, center.y + r * 0.70);
            let handle_end = Pos2::new(c.x + s * 0.78, c.y + s * 0.78);
            painter.line_segment([handle_start, handle_end], stroke);
        }
        IconKind::Plus => {
            painter.line_segment([Pos2::new(c.x - s * 0.65, c.y), Pos2::new(c.x + s * 0.65, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.65), Pos2::new(c.x, c.y + s * 0.65)], stroke);
        }
        IconKind::Minus => {
            painter.line_segment([Pos2::new(c.x - s * 0.65, c.y), Pos2::new(c.x + s * 0.65, c.y)], stroke);
        }
        IconKind::Close => {
            let d = s * 0.55;
            painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], stroke);
            painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], stroke);
        }
        IconKind::Folder => {
            let body = Rect::from_min_max(
                Pos2::new(c.x - s * 0.82, c.y - s * 0.35),
                Pos2::new(c.x + s * 0.82, c.y + s * 0.68),
            );
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            let tab_pts = [
                Pos2::new(c.x - s * 0.82, c.y - s * 0.32),
                Pos2::new(c.x - s * 0.82, c.y - s * 0.62),
                Pos2::new(c.x - s * 0.16, c.y - s * 0.62),
                Pos2::new(c.x + s * 0.04, c.y - s * 0.35),
            ];
            for w in tab_pts.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
        }
        IconKind::Pin => {
            painter.circle_filled(Pos2::new(c.x, c.y - s * 0.28), s * 0.32, color);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.45, c.y + s * 0.12), Pos2::new(c.x + s * 0.45, c.y + s * 0.12)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y + s * 0.12), Pos2::new(c.x, c.y + s * 0.78)],
                stroke,
            );
        }
        IconKind::Settings => {
            painter.circle_stroke(c, s * 0.36, stroke);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let p1 = Pos2::new(c.x + ang.cos() * s * 0.56, c.y + ang.sin() * s * 0.56);
                let p2 = Pos2::new(c.x + ang.cos() * s * 0.82, c.y + ang.sin() * s * 0.82);
                painter.line_segment([p1, p2], stroke);
            }
        }
        IconKind::Download => {
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.70), Pos2::new(c.x, c.y + s * 0.30)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.38, c.y - s * 0.05), Pos2::new(c.x, c.y + s * 0.34)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.38, c.y - s * 0.05), Pos2::new(c.x, c.y + s * 0.34)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.68, c.y + s * 0.68), Pos2::new(c.x + s * 0.68, c.y + s * 0.68)], stroke);
        }
        IconKind::Warning => {
            let p_top = Pos2::new(c.x, c.y - s * 0.76);
            let p_bl = Pos2::new(c.x - s * 0.82, c.y + s * 0.68);
            let p_br = Pos2::new(c.x + s * 0.82, c.y + s * 0.68);
            painter.line_segment([p_top, p_bl], stroke);
            painter.line_segment([p_bl, p_br], stroke);
            painter.line_segment([p_br, p_top], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.25), Pos2::new(c.x, c.y + s * 0.22)], stroke);
            painter.circle_filled(Pos2::new(c.x, c.y + s * 0.45), (s * 0.12).max(1.2), color);
        }
        IconKind::Back => {
            painter.line_segment([Pos2::new(c.x + s * 0.65, c.y), Pos2::new(c.x - s * 0.60, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.10, c.y - s * 0.50), Pos2::new(c.x - s * 0.62, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.10, c.y + s * 0.50), Pos2::new(c.x - s * 0.62, c.y)], stroke);
        }
        IconKind::Forward => {
            painter.line_segment([Pos2::new(c.x - s * 0.65, c.y), Pos2::new(c.x + s * 0.60, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.10, c.y - s * 0.50), Pos2::new(c.x + s * 0.62, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.10, c.y + s * 0.50), Pos2::new(c.x + s * 0.62, c.y)], stroke);
        }
        IconKind::Reload | IconKind::Refresh => {
            let r = s * 0.60;
            let pts: Vec<Pos2> = (0..=14)
                .map(|i| {
                    let a = -0.5 + (i as f32 / 14.0) * (std::f32::consts::TAU * 0.78);
                    Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r)
                })
                .collect();
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
            if let Some(&end) = pts.last() {
                painter.line_segment([end, Pos2::new(end.x + s * 0.35, end.y - s * 0.05)], stroke);
                painter.line_segment([end, Pos2::new(end.x - s * 0.05, end.y - s * 0.38)], stroke);
            }
        }
        IconKind::More => {
            let r = (s * 0.14).max(1.3);
            for dx in [-s * 0.52, 0.0, s * 0.52] {
                painter.circle_filled(Pos2::new(c.x + dx, c.y), r, color);
            }
        }
        IconKind::Lock => {
            let body = Rect::from_min_max(
                Pos2::new(c.x - s * 0.56, c.y - s * 0.12),
                Pos2::new(c.x + s * 0.56, c.y + s * 0.72),
            );
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            let arch = Rect::from_min_max(
                Pos2::new(c.x - s * 0.34, c.y - s * 0.70),
                Pos2::new(c.x + s * 0.34, c.y - s * 0.08),
            );
            painter.line_segment([arch.left_bottom(), arch.left_top()], stroke);
            painter.line_segment([arch.left_top(), arch.right_top()], stroke);
            painter.line_segment([arch.right_top(), arch.right_bottom()], stroke);
        }
        IconKind::Unlock => {
            let body = Rect::from_min_max(
                Pos2::new(c.x - s * 0.56, c.y - s * 0.12),
                Pos2::new(c.x + s * 0.56, c.y + s * 0.72),
            );
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.34, c.y - s * 0.12), Pos2::new(c.x - s * 0.34, c.y - s * 0.68)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.34, c.y - s * 0.68), Pos2::new(c.x + s * 0.25, c.y - s * 0.68)],
                stroke,
            );
        }
        IconKind::ChevronUp => {
            painter.line_segment([Pos2::new(c.x - s * 0.55, c.y + s * 0.25), Pos2::new(c.x, c.y - s * 0.35)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.35), Pos2::new(c.x + s * 0.55, c.y + s * 0.25)], stroke);
        }
        IconKind::ChevronDown => {
            painter.line_segment([Pos2::new(c.x - s * 0.55, c.y - s * 0.25), Pos2::new(c.x, c.y + s * 0.35)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y + s * 0.35), Pos2::new(c.x + s * 0.55, c.y - s * 0.25)], stroke);
        }
        IconKind::ExternalLink => {
            let b = Rect::from_min_max(
                Pos2::new(c.x - s * 0.68, c.y - s * 0.35),
                Pos2::new(c.x + s * 0.35, c.y + s * 0.68),
            );
            painter.line_segment([b.left_top(), b.left_bottom()], stroke);
            painter.line_segment([b.left_bottom(), b.right_bottom()], stroke);
            painter.line_segment([c, Pos2::new(c.x + s * 0.70, c.y - s * 0.70)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.22, c.y - s * 0.70), Pos2::new(c.x + s * 0.70, c.y - s * 0.70)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.70, c.y - s * 0.22), Pos2::new(c.x + s * 0.70, c.y - s * 0.70)], stroke);
        }
        IconKind::Copy => {
            let back = Rect::from_min_max(Pos2::new(c.x - s * 0.62, c.y - s * 0.68), Pos2::new(c.x + s * 0.26, c.y + s * 0.28));
            let front = Rect::from_min_max(Pos2::new(c.x - s * 0.26, c.y - s * 0.28), Pos2::new(c.x + s * 0.62, c.y + s * 0.68));
            painter.rect_stroke(back, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            painter.rect_stroke(front, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
        }
        IconKind::Trash => {
            painter.line_segment([Pos2::new(c.x - s * 0.65, c.y - s * 0.42), Pos2::new(c.x + s * 0.65, c.y - s * 0.42)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.25, c.y - s * 0.68), Pos2::new(c.x + s * 0.25, c.y - s * 0.68)], stroke);
            let body = Rect::from_min_max(Pos2::new(c.x - s * 0.48, c.y - s * 0.42), Pos2::new(c.x + s * 0.48, c.y + s * 0.70));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
        }
        IconKind::Edit => {
            painter.line_segment([Pos2::new(c.x - s * 0.56, c.y + s * 0.56), Pos2::new(c.x + s * 0.56, c.y - s * 0.56)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.64, c.y + s * 0.64), Pos2::new(c.x - s * 0.25, c.y + s * 0.52)], stroke);
        }
        IconKind::Sort => {
            painter.line_segment([Pos2::new(c.x - s * 0.68, c.y - s * 0.44), Pos2::new(c.x + s * 0.68, c.y - s * 0.44)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.44, c.y), Pos2::new(c.x + s * 0.44, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.20, c.y + s * 0.44), Pos2::new(c.x + s * 0.20, c.y + s * 0.44)], stroke);
        }
        IconKind::Tab => {
            let r = Rect::from_min_max(Pos2::new(c.x - s * 0.72, c.y - s * 0.52), Pos2::new(c.x + s * 0.72, c.y + s * 0.56));
            painter.rect_stroke(r, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(r.left(), r.top() + s * 0.36), Pos2::new(r.right(), r.top() + s * 0.36)], stroke);
        }
        IconKind::DevTools => {
            // < / >
            painter.line_segment([Pos2::new(c.x - s * 0.38, c.y - s * 0.42), Pos2::new(c.x - s * 0.78, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.78, c.y), Pos2::new(c.x - s * 0.38, c.y + s * 0.42)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.38, c.y - s * 0.42), Pos2::new(c.x + s * 0.78, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.78, c.y), Pos2::new(c.x + s * 0.38, c.y + s * 0.42)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.16, c.y - s * 0.52), Pos2::new(c.x - s * 0.16, c.y + s * 0.52)], stroke);
        }
        IconKind::Puzzle => {
            // Extension puzzle piece: square body + top & right interlocking tabs
            let body = Rect::from_min_max(
                Pos2::new(c.x - s * 0.62, c.y - s * 0.34),
                Pos2::new(c.x + s * 0.34, c.y + s * 0.62),
            );
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            painter.circle_stroke(Pos2::new(c.x - s * 0.14, c.y - s * 0.52), s * 0.22, stroke);
            painter.circle_stroke(Pos2::new(c.x + s * 0.52, c.y + s * 0.14), s * 0.22, stroke);
        }
        IconKind::Shield => {
            let pts = vec![
                Pos2::new(c.x, c.y - s * 0.78),
                Pos2::new(c.x + s * 0.68, c.y - s * 0.48),
                Pos2::new(c.x + s * 0.58, c.y + s * 0.18),
                Pos2::new(c.x, c.y + s * 0.78),
                Pos2::new(c.x - s * 0.58, c.y + s * 0.18),
                Pos2::new(c.x - s * 0.68, c.y - s * 0.48),
            ];
            painter.add(egui::Shape::closed_line(pts, stroke));
            painter.line_segment(
                [Pos2::new(c.x, c.y - s * 0.42), Pos2::new(c.x, c.y + s * 0.40)],
                Stroke::new(stroke.width * 0.85, color),
            );
        }
        IconKind::Eye => {
            // Smooth upper & lower eye arcs + center pupil
            let pts_top = [
                Pos2::new(c.x - s * 0.82, c.y),
                Pos2::new(c.x - s * 0.42, c.y - s * 0.42),
                Pos2::new(c.x, c.y - s * 0.54),
                Pos2::new(c.x + s * 0.42, c.y - s * 0.42),
                Pos2::new(c.x + s * 0.82, c.y),
            ];
            let pts_bot = [
                Pos2::new(c.x - s * 0.82, c.y),
                Pos2::new(c.x - s * 0.42, c.y + s * 0.42),
                Pos2::new(c.x, c.y + s * 0.54),
                Pos2::new(c.x + s * 0.42, c.y + s * 0.42),
                Pos2::new(c.x + s * 0.82, c.y),
            ];
            for w in pts_top.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
            for w in pts_bot.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
            painter.circle_stroke(c, s * 0.24, stroke);
        }
        IconKind::EyeOff => {
            let pts_top = [
                Pos2::new(c.x - s * 0.82, c.y),
                Pos2::new(c.x - s * 0.42, c.y - s * 0.42),
                Pos2::new(c.x, c.y - s * 0.54),
                Pos2::new(c.x + s * 0.42, c.y - s * 0.42),
                Pos2::new(c.x + s * 0.82, c.y),
            ];
            let pts_bot = [
                Pos2::new(c.x - s * 0.82, c.y),
                Pos2::new(c.x - s * 0.42, c.y + s * 0.42),
                Pos2::new(c.x, c.y + s * 0.54),
                Pos2::new(c.x + s * 0.42, c.y + s * 0.42),
                Pos2::new(c.x + s * 0.82, c.y),
            ];
            for w in pts_top.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
            for w in pts_bot.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
            painter.circle_stroke(c, s * 0.24, stroke);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.68, c.y + s * 0.62), Pos2::new(c.x + s * 0.68, c.y - s * 0.62)],
                stroke,
            );
        }
        IconKind::Bookmark => {
            let pts = vec![
                Pos2::new(c.x - s * 0.50, c.y - s * 0.72),
                Pos2::new(c.x + s * 0.50, c.y - s * 0.72),
                Pos2::new(c.x + s * 0.50, c.y + s * 0.74),
                Pos2::new(c.x, c.y + s * 0.34),
                Pos2::new(c.x - s * 0.50, c.y + s * 0.74),
            ];
            painter.add(egui::Shape::closed_line(pts, stroke));
        }
        IconKind::BookmarkFilled => {
            let tl = Pos2::new(c.x - s * 0.50, c.y - s * 0.72);
            let tr = Pos2::new(c.x + s * 0.50, c.y - s * 0.72);
            let br = Pos2::new(c.x + s * 0.50, c.y + s * 0.74);
            let notch = Pos2::new(c.x, c.y + s * 0.34);
            let bl = Pos2::new(c.x - s * 0.50, c.y + s * 0.74);
            let mut mesh = egui::epaint::Mesh::default();
            for p in [tl, tr, br, notch, bl] {
                mesh.colored_vertex(p, color);
            }
            mesh.indices.extend_from_slice(&[0, 1, 3, 1, 2, 3, 0, 3, 4]);
            painter.add(egui::Shape::mesh(mesh));
            painter.add(egui::Shape::closed_line(vec![tl, tr, br, notch, bl], stroke));
        }
        IconKind::ObsCapture => {
            // Clean monitor frame + capture lens dot + stand
            let screen = Rect::from_min_max(
                Pos2::new(c.x - s * 0.84, c.y - s * 0.66),
                Pos2::new(c.x + s * 0.84, c.y + s * 0.36),
            );
            painter.rect_stroke(screen, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            let sc = screen.center();
            painter.circle_stroke(sc, s * 0.28, Stroke::new((s * 0.16).clamp(1.1, 1.7), color));
            painter.circle_filled(sc, s * 0.12, color);
            painter.line_segment(
                [Pos2::new(c.x, screen.bottom()), Pos2::new(c.x, c.y + s * 0.68)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.42, c.y + s * 0.68), Pos2::new(c.x + s * 0.42, c.y + s * 0.68)],
                stroke,
            );
        }
    }
}

/// Compact square icon button matching Fluent subtle toolbar buttons.
pub fn icon_button(ui: &mut egui::Ui, kind: IconKind, enabled: bool, tooltip: &str) -> Response {
    icon_button_tinted(ui, kind, enabled, None, tooltip)
}

pub fn icon_button_tinted(
    ui: &mut egui::Ui,
    kind: IconKind,
    enabled: bool,
    active_tint: Option<Color32>,
    tooltip: &str,
) -> Response {
    icon_button_sized(ui, kind, enabled, active_tint, tooltip, 30.0)
}

/// Square toolbar icon button with configurable exact bounding size and centered glyph.
pub fn icon_button_sized(
    ui: &mut egui::Ui,
    kind: IconKind,
    enabled: bool,
    active_tint: Option<Color32>,
    tooltip: &str,
    size: f32,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), sense);

    if ui.is_rect_visible(rect) {
        let hovered = enabled && resp.hovered();
        let bg = if let Some(t) = active_tint {
            Color32::from_rgba_unmultiplied(t.r(), t.g(), t.b(), if hovered { 48 } else { 32 })
        } else if hovered {
            ui.visuals().widgets.hovered.bg_fill
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if let Some(t) = active_tint {
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(t.r(), t.g(), t.b(), 140))
        } else if hovered {
            ui.visuals().widgets.hovered.bg_stroke
        } else {
            Stroke::NONE
        };
        ui.painter()
            .rect(rect, CornerRadius::same(7), bg, stroke, egui::StrokeKind::Inside);

        let icon_col = if !enabled {
            ui.visuals().text_color().gamma_multiply(0.35)
        } else if let Some(t) = active_tint {
            t
        } else {
            ui.visuals().text_color()
        };
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat((size * 0.50).clamp(11.0, 16.0)));
        draw_icon(ui.painter(), icon_rect, kind, icon_col);
    }

    if enabled {
        resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tooltip)
    } else {
        resp.on_hover_text(tooltip)
    }
}

/// Crisp Fluent pill button containing a vector icon + label (with optional active or primary styling).
pub fn icon_pill_button(
    ui: &mut egui::Ui,
    kind: IconKind,
    label: &str,
    fill_override: Option<Color32>,
    text_override: Option<Color32>,
    stroke_override: Option<Color32>,
) -> Response {
    let font = egui::FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        font.clone(),
        text_override.unwrap_or_else(|| ui.visuals().text_color()),
    );
    let desired_w = if label.is_empty() {
        32.0
    } else {
        12.0 + 15.0 + 7.0 + galley.size().x + 12.0
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(desired_w, 30.0), Sense::click());

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let bg = match fill_override {
            Some(c) if hovered => c.gamma_multiply(1.08),
            Some(c) => c,
            None if hovered => ui.visuals().widgets.hovered.bg_fill,
            None => ui.visuals().widgets.inactive.bg_fill,
        };
        let stroke = match stroke_override {
            Some(sc) => Stroke::new(1.0_f32, sc),
            None if hovered => ui.visuals().widgets.hovered.bg_stroke,
            None => ui.visuals().widgets.inactive.bg_stroke,
        };
        ui.painter()
            .rect(rect, CornerRadius::same(7), bg, stroke, egui::StrokeKind::Inside);

        let fg = text_override.unwrap_or_else(|| ui.visuals().text_color());
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 18.0, rect.center().y),
            Vec2::splat(14.0),
        );
        draw_icon(ui.painter(), icon_rect, kind, fg);

        if !label.is_empty() {
            ui.painter().galley(
                Pos2::new(icon_rect.right() + 7.0, rect.center().y - galley.size().y * 0.5),
                galley,
                fg,
            );
        }
    }

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Draws a dashed rounded rectangle border cleanly without corner artifacts.
pub fn draw_dashed_rounded_rect(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    stroke: Stroke,
) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let inner = rect.shrink(r);
    let mut pts: Vec<Pos2> = Vec::with_capacity(64);
    let corners = [
        (inner.right_top(), -std::f32::consts::FRAC_PI_2, 0.0),
        (inner.right_bottom(), 0.0, std::f32::consts::FRAC_PI_2),
        (inner.left_bottom(), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (inner.left_top(), std::f32::consts::PI, std::f32::consts::TAU * 0.75),
    ];
    for (center, a0, a1) in corners {
        for step in 0..=5 {
            let a = a0 + (a1 - a0) * (step as f32 / 5.0);
            pts.push(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r));
        }
    }
    if let Some(&first) = pts.first() {
        pts.push(first);
    }

    let dash = 5.0_f32;
    let gap = 4.0_f32;
    let mut draw_on = true;
    let mut rem = dash;

    for seg in pts.windows(2) {
        let mut p0 = seg[0];
        let p1 = seg[1];
        let dir = p1 - p0;
        let mut len = dir.length();
        if len <= 0.001 {
            continue;
        }
        let unit = dir / len;
        while len > 0.001 {
            let take = rem.min(len);
            let next = p0 + unit * take;
            if draw_on {
                painter.line_segment([p0, next], stroke);
            }
            p0 = next;
            len -= take;
            rem -= take;
            if rem <= 0.001 {
                draw_on = !draw_on;
                rem = if draw_on { dash } else { gap };
            }
        }
    }
}
