use gpui::{Hsla, PathBuilder, Window, point, px, size};

pub fn paint_play(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let mut b = PathBuilder::fill();
    b.move_to(point(px(x), px(y)));
    b.line_to(point(px(x + s), px(y + s * 0.5)));
    b.line_to(point(px(x), px(y + s)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

pub fn paint_pause(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let bar = s * 0.28;
    let gap = s * 0.18;
    window.paint_quad(gpui::fill(
        gpui::Bounds::new(point(px(x), px(y)), size(px(bar), px(s))),
        color,
    ));
    window.paint_quad(gpui::fill(
        gpui::Bounds::new(point(px(x + bar + gap), px(y)), size(px(bar), px(s))),
        color,
    ));
}

pub fn paint_skip_back(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let bar = s * 0.16;
    window.paint_quad(gpui::fill(
        gpui::Bounds::new(point(px(x), px(y)), size(px(bar), px(s))),
        color,
    ));
    let mut b = PathBuilder::fill();
    let tx = x + bar + s * 0.08;
    b.move_to(point(px(tx), px(y)));
    b.line_to(point(px(tx), px(y + s)));
    b.line_to(point(px(x + s), px(y + s * 0.5)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

pub fn paint_chevron_down(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px(1.5));
    b.move_to(point(px(x), px(y)));
    b.line_to(point(px(x + s * 0.5), px(y + s * 0.6)));
    b.line_to(point(px(x + s), px(y)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

pub fn paint_chevron_up(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px(1.5));
    b.move_to(point(px(x), px(y + s * 0.6)));
    b.line_to(point(px(x + s * 0.5), px(y)));
    b.line_to(point(px(x + s), px(y + s * 0.6)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

pub fn paint_plus(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let t = (s * 0.14).max(1.0);
    window.paint_quad(gpui::fill(
        gpui::Bounds::new(point(px(x), px(y + s / 2.0 - t / 2.0)), size(px(s), px(t))),
        color,
    ));
    window.paint_quad(gpui::fill(
        gpui::Bounds::new(point(px(x + s / 2.0 - t / 2.0), px(y)), size(px(t), px(s))),
        color,
    ));
}

pub fn paint_close_x(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px(1.4));
    b.move_to(point(px(x), px(y)));
    b.line_to(point(px(x + s), px(y + s)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
    let mut b = PathBuilder::stroke(px(1.4));
    b.move_to(point(px(x + s), px(y)));
    b.line_to(point(px(x), px(y + s)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

pub fn paint_pencil(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px(1.4));
    b.move_to(point(px(x + s * 0.15), px(y + s * 0.85)));
    b.line_to(point(px(x + s * 0.85), px(y + s * 0.15)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
    let mut b = PathBuilder::stroke(px(1.2));
    b.move_to(point(px(x + s * 0.15), px(y + s * 0.85)));
    b.line_to(point(px(x + s * 0.28), px(y + s * 0.88)));
    b.line_to(point(px(x + s * 0.12), px(y + s * 0.98)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

pub fn paint_wave(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let t = (s * 0.14).max(1.0);
    let heights = [0.4, 0.7, 1.0, 0.65, 0.35];
    let n = heights.len() as f32;
    let gap = s * 0.08;
    let bw = (s - gap * (n - 1.0)) / n;
    for (i, &hh) in heights.iter().enumerate() {
        let h = s * hh;
        let bx = x + i as f32 * (bw + gap);
        window.paint_quad(gpui::fill(
            gpui::Bounds::new(
                point(px(bx), px(y + (s - h) / 2.0)),
                size(px(bw.max(1.0)), px(h)),
            ),
            color,
        ));
    }
    let _ = t;
}

pub fn paint_copy(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px(1.3));
    b.move_to(point(px(x + s * 0.35), px(y + s * 0.05)));
    b.line_to(point(px(x + s * 0.95), px(y + s * 0.05)));
    b.line_to(point(px(x + s * 0.95), px(y + s * 0.65)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
    let mut b = PathBuilder::stroke(px(1.3));
    b.move_to(point(px(x + s * 0.05), px(y + s * 0.35)));
    b.line_to(point(px(x + s * 0.65), px(y + s * 0.35)));
    b.line_to(point(px(x + s * 0.65), px(y + s * 0.95)));
    b.line_to(point(px(x + s * 0.05), px(y + s * 0.95)));
    b.line_to(point(px(x + s * 0.05), px(y + s * 0.35)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

pub fn paint_check(window: &mut Window, x: f32, y: f32, s: f32, color: Hsla) {
    let mut b = PathBuilder::stroke(px(1.6));
    b.move_to(point(px(x + s * 0.1), px(y + s * 0.55)));
    b.line_to(point(px(x + s * 0.4), px(y + s * 0.85)));
    b.line_to(point(px(x + s * 0.92), px(y + s * 0.15)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}
