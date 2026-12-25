use std::sync::Arc;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use windows::Win32::Foundation::{BOOL, HWND};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};

/// Installs native Windows Segoe UI / Segoe UI Symbol / Consolas fonts so typography matches WinUI 3 / Fluent 11.
pub fn install_windows_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let candidates = [
        ("segoe_ui", r"C:\Windows\Fonts\segoeui.ttf"),
        ("segoe_symbol", r"C:\Windows\Fonts\seguisym.ttf"),
        ("segoe_emoji", r"C:\Windows\Fonts\seguiemj.ttf"),
        ("consolas", r"C:\Windows\Fonts\consola.ttf"),
    ];

    for (name, path) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
        }
    }

    if fonts.font_data.contains_key("segoe_ui") {
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
            fam.insert(0, "segoe_ui".to_string());
            if fonts.font_data.contains_key("segoe_symbol") {
                fam.insert(1, "segoe_symbol".to_string());
            }
            if fonts.font_data.contains_key("segoe_emoji") {
                fam.insert(2, "segoe_emoji".to_string());
            }
        }
    }
    if fonts.font_data.contains_key("consolas") {
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Monospace) {
            fam.insert(0, "consolas".to_string());
        }
    }

    ctx.set_fonts(fonts);
}

pub fn resolve_is_dark(theme_setting: &str) -> bool {
    match theme_setting {
        "Dark" => true,
        "Light" => false,
        _ => is_windows_dark_mode(),
    }
}

pub fn is_windows_dark_mode() -> bool {
    let output = std::process::Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "AppsUseLightTheme",
        ])
        .output();
    if let Ok(out) = output {
        let text = String::from_utf8_lossy(&out.stdout);
        if text.contains("0x0") {
            return true;
        }
        if text.contains("0x1") {
            return false;
        }
    }
    true
}

pub fn apply_dwm_dark_mode(hwnd: HWND, dark: bool) {
    let val = BOOL::from(dark);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &val as *const BOOL as *const _,
            std::mem::size_of::<BOOL>() as u32,
        );
    }
}

pub fn apply_fluent_theme(ctx: &egui::Context, dark: bool) {
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    let (bg, panel, card, card_hover, stroke_col, accent) = if dark {
        (
            Color32::from_rgb(13, 16, 24),
            Color32::from_rgb(17, 21, 31),
            Color32::from_rgb(24, 29, 41),
            Color32::from_rgb(33, 40, 56),
            Color32::from_rgb(44, 52, 70),
            Color32::from_rgb(66, 178, 255),
        )
    } else {
        (
            Color32::from_rgb(242, 244, 248),
            Color32::from_rgb(250, 251, 254),
            Color32::from_rgb(255, 255, 255),
            Color32::from_rgb(244, 246, 252),
            Color32::from_rgb(222, 225, 234),
            Color32::from_rgb(0, 120, 212),
        )
    };

    visuals.window_fill = bg;
    visuals.panel_fill = bg;
    visuals.extreme_bg_color = panel;
    visuals.faint_bg_color = card;
    visuals.window_stroke = Stroke::new(1.0_f32, stroke_col);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.widgets.noninteractive.bg_fill = card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, stroke_col);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = card;
    visuals.widgets.inactive.weak_bg_fill = card;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, stroke_col);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(7);

    visuals.widgets.hovered.bg_fill = card_hover;
    visuals.widgets.hovered.weak_bg_fill = card_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(7);

    visuals.widgets.active.bg_fill = card_hover;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(7);

    visuals.selection.bg_fill = if dark {
        Color32::from_rgb(0, 103, 192)
    } else {
        Color32::from_rgb(0, 120, 212)
    };

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.text_edit_width = 240.0;
    ctx.set_style(style);
}

pub fn parse_hex_color(hex: &str) -> Option<Color32> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
        let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
        let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
        return Some(Color32::from_rgb(r, g, b));
    }
    None
}

pub fn card_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(24, 29, 41)
    } else {
        Color32::from_rgb(255, 255, 255)
    }
}

pub fn card_hover_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(33, 40, 56)
    } else {
        Color32::from_rgb(245, 247, 252)
    }
}

pub fn toolbar_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(16, 20, 30)
    } else {
        Color32::from_rgb(250, 251, 254)
    }
}

pub fn card_stroke(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(44, 52, 70)
    } else {
        Color32::from_rgb(222, 225, 234)
    }
}

pub fn accent_color(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(66, 178, 255)
    } else {
        Color32::from_rgb(0, 120, 212)
    }
}

pub fn primary_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(29, 125, 216)
    } else {
        Color32::from_rgb(0, 120, 212)
    }
}

pub fn danger_text() -> Color32 {
    Color32::from_rgb(240, 88, 88)
}

pub fn secondary_text(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(164, 168, 182)
    } else {
        Color32::from_rgb(96, 100, 114)
    }
}
