use eframe::egui::{
    self, Align, Color32, CornerRadius, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2,
    ViewportBuilder, ViewportId,
};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, TRUE};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumThreadWindows, GetCursorPos, GetWindowTextW, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE,
    SWP_SHOWWINDOW,
};

use crate::adblock::{host_matches_rule, normalize_host, parse_host_list, ShieldsLevel};
use crate::app::{ActivePage, BrowserToolbarPopup, StreamDockApp};
use crate::models::{
    redact_sensitive_paths, AppModel, BrowserErrorState, BrowserExtensionModel, DownloadState,
};
use crate::services::{
    extension_icon_abs_path, open_file_default, open_in_default_browser, parse_extension_store_url,
    show_file_in_explorer, ExtensionStoreKind,
};
use crate::theme::{
    accent_color, card_fill, card_hover_fill, card_stroke, danger_text, primary_fill,
    secondary_text, toolbar_fill,
};
use crate::ui_home::render_waffle_tile;
use crate::ui_icons::{draw_icon, icon_button_sized, icon_pill_button, IconKind};
use crate::webview::BrowserShortcut;

const TOOLBAR_ICON_SIZE: f32 = 32.0;
const TOOLBAR_ROW_HEIGHT: f32 = 38.0;

/// Renders the Browser Workspace top chrome and returns the logical Y offset where WebView2 should begin.
pub fn render_browser(app: &mut StreamDockApp, ui: &mut egui::Ui) -> f32 {
    let ctx = ui.ctx().clone();
    let dark = app.is_dark;
    let active_tab = app.webview.active_tab();
    let mut launch_target: Option<AppModel> = None;
    let mut pending_ext_action: Option<(BrowserExtensionModel, Option<Rect>, bool)> = None;

    let pinned_exts: Vec<BrowserExtensionModel> = app
        .extensions
        .iter()
        .filter(|e| e.is_enabled && e.is_pinned)
        .take(app.max_pinned_extensions)
        .cloned()
        .collect();

    let mut waffle_toggle_rect = Rect::NOTHING;
    let mut obs_toggle_rect = Rect::NOTHING;
    let mut bookmark_toggle_rect = Rect::NOTHING;
    let mut shields_toggle_rect = Rect::NOTHING;
    let mut extensions_toggle_rect = Rect::NOTHING;
    let mut downloads_toggle_rect = Rect::NOTHING;
    let mut more_toggle_rect = Rect::NOTHING;

    // Unified Chrome-style keyboard shortcuts when focus is inside StreamDock UI chrome
    if !app.any_modal_or_overlay_open() {
        let cur_zoom = active_tab.as_ref().map(|t| t.zoom_factor).unwrap_or(1.0);
        let (zoom_in, zoom_out, zoom_reset) = ctx.input(|i| {
            let pure_ctrl = i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.shift;
            (
                pure_ctrl && (i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals)),
                pure_ctrl && i.key_pressed(egui::Key::Minus),
                pure_ctrl && i.key_pressed(egui::Key::Num0),
            )
        });
        if zoom_in {
            app.webview.set_zoom_active(cur_zoom + 0.1);
        } else if zoom_out {
            app.webview.set_zoom_active(cur_zoom - 0.1);
        } else if zoom_reset {
            app.webview.set_zoom_active(1.0);
        } else if let Some(shortcut) = detect_egui_browser_shortcut(&ctx) {
            app.execute_browser_shortcut(shortcut, &ctx);
        }
    }

    let streamer_mode = app.is_active_browser_streamer_mode();

    let mut top_y = 0.0f32;
    let active_dl = app.webview.active_download_count();
    let cur_tab_url = active_tab
        .as_ref()
        .map(|t| t.url.clone())
        .or_else(|| app.current_browser_app.as_ref().map(|a| a.original_url.clone()))
        .unwrap_or_default();
    let cur_host = normalize_host(&cur_tab_url);
    let blocked_count = active_tab.as_ref().map(|t| t.blocked_ads_count).unwrap_or(0);
    let shields_cfg = app.settings.to_shields_config();
    let site_allowlisted = !cur_host.is_empty() && shields_cfg.is_host_allowlisted(&cur_host);
    let shields_up = shields_cfg.is_active() && !site_allowlisted;
    let shields_badge_text = if shields_up {
        blocked_count.to_string()
    } else {
        "Off".to_string()
    };
    let apps_open = app.active_browser_popup == Some(BrowserToolbarPopup::Apps);
    let obs_open = app.active_browser_popup == Some(BrowserToolbarPopup::ObsHelp);
    let bookmark_open = app.active_browser_popup == Some(BrowserToolbarPopup::Bookmark);
    let shields_open = app.active_browser_popup == Some(BrowserToolbarPopup::Shields);
    let extensions_open = app.active_browser_popup == Some(BrowserToolbarPopup::Extensions);
    let downloads_open = app.active_browser_popup == Some(BrowserToolbarPopup::Downloads);
    let more_open = app.active_browser_popup == Some(BrowserToolbarPopup::More);

    if !app.is_fullscreen {
        // Top Navigation Toolbar — unified single horizontal row with uniform vertical centering
        let toolbar_resp = egui::Frame::NONE
            .fill(toolbar_fill(dark))
            .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
            .inner_margin(egui::Margin::symmetric(12, 7))
            .show(ui, |ui| {
                let row_w = ui.available_width();
                let (row_rect, _) =
                    ui.allocate_exact_size(Vec2::new(row_w, TOOLBAR_ROW_HEIGHT), Sense::hover());

                ui.allocate_new_ui(
                    egui::UiBuilder::new()
                        .max_rect(row_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);

                        if icon_button_sized(
                            ui,
                            IconKind::Home,
                            true,
                            None,
                            "Home Workspace (Ctrl+Shift+H)",
                            TOOLBAR_ICON_SIZE,
                        )
                        .clicked()
                        {
                            app.close_browser_popup();
                            app.browser_address_open = false;
                            app.active_page = ActivePage::Home;
                        }

                        let waffle_resp = toolbar_pill_button(
                            ui,
                            IconKind::Waffle,
                            "Apps",
                            TOOLBAR_ICON_SIZE,
                            if apps_open {
                                Some(card_hover_fill(dark))
                            } else {
                                None
                            },
                            None,
                            if apps_open {
                                Some(accent_color(dark))
                            } else {
                                None
                            },
                        )
                        .on_hover_text("Switch App / Site (Ctrl+K)");
                        waffle_toggle_rect = waffle_resp.rect;
                        if waffle_resp.clicked() {
                            app.toggle_browser_popup(BrowserToolbarPopup::Apps);
                        }

                        // Centered hairline vertical divider
                        let (div_r, _) =
                            ui.allocate_exact_size(Vec2::new(6.0, TOOLBAR_ICON_SIZE), Sense::hover());
                        ui.painter().line_segment(
                            [
                                Pos2::new(div_r.center().x, div_r.center().y - 8.0),
                                Pos2::new(div_r.center().x, div_r.center().y + 8.0),
                            ],
                            Stroke::new(1.0_f32, card_stroke(dark)),
                        );

                        let can_back = active_tab.as_ref().map(|t| t.can_go_back).unwrap_or(false);
                        let can_fwd = active_tab.as_ref().map(|t| t.can_go_forward).unwrap_or(false);
                        let is_loading = active_tab.as_ref().map(|t| t.is_loading).unwrap_or(false);

                        if icon_button_sized(
                            ui,
                            IconKind::Back,
                            can_back,
                            None,
                            "Back (Alt+Left / Mouse 4)",
                            TOOLBAR_ICON_SIZE,
                        )
                        .clicked()
                        {
                            app.webview.go_back_active();
                        }
                        if icon_button_sized(
                            ui,
                            IconKind::Forward,
                            can_fwd,
                            None,
                            "Forward (Alt+Right / Mouse 5)",
                            TOOLBAR_ICON_SIZE,
                        )
                        .clicked()
                        {
                            app.webview.go_forward_active();
                        }
                        if is_loading {
                            if icon_button_sized(
                                ui,
                                IconKind::Close,
                                true,
                                None,
                                "Stop Loading (Esc)",
                                TOOLBAR_ICON_SIZE,
                            )
                            .clicked()
                            {
                                app.webview.stop_active();
                            }
                        } else if icon_button_sized(
                            ui,
                            IconKind::Reload,
                            true,
                            None,
                            "Reload (Ctrl+R / F5, Shift+F5 hard)",
                            TOOLBAR_ICON_SIZE,
                        )
                        .clicked()
                        {
                            if ctx.input(|i| i.modifiers.shift) {
                                app.webview.hard_reload_active();
                            } else {
                                app.webview.reload_active();
                            }
                        }
                        if icon_button_sized(
                            ui,
                            IconKind::Plus,
                            true,
                            None,
                            "New Tab (Ctrl+T)",
                            TOOLBAR_ICON_SIZE,
                        )
                        .clicked()
                        {
                            app.open_browser_new_tab("");
                        }
                        if app.settings.show_obs_streamer_toast {
                            let obs_resp = icon_button_sized(
                                ui,
                                IconKind::ObsCapture,
                                true,
                                if obs_open {
                                    Some(accent_color(dark))
                                } else {
                                    None
                                },
                                "OBS Window Capture Setup (Windows 10 1903+)",
                                TOOLBAR_ICON_SIZE,
                            );
                            obs_toggle_rect = obs_resp.rect;
                            if obs_resp.clicked() {
                                app.toggle_browser_popup(BrowserToolbarPopup::ObsHelp);
                            }
                        } else if obs_open {
                            app.close_browser_popup();
                        }

                        // Compute centered Address / Search pill bounds accurately from actual right cluster width
                        let dl_w = if active_dl > 0 { 54.0 } else { TOOLBAR_ICON_SIZE };
                        let sm_label = if streamer_mode { "Safe: ON" } else { "Safe: OFF" };
                        let sm_w = measure_toolbar_pill_width(ui, sm_label, TOOLBAR_ICON_SIZE);
                        let pinned_w = pinned_exts.len() as f32 * (TOOLBAR_ICON_SIZE + 6.0);
                        let right_cluster_w = TOOLBAR_ICON_SIZE
                            + 6.0
                            + sm_w
                            + 6.0
                            + pinned_w
                            + TOOLBAR_ICON_SIZE
                            + 6.0
                            + dl_w
                            + 6.0
                            + TOOLBAR_ICON_SIZE;
                        let left_edge = ui.cursor().left() + 8.0;
                        let right_edge =
                            (row_rect.right() - right_cluster_w - 8.0).max(left_edge + 160.0);
                        let gap_w = (right_edge - left_edge).max(160.0);
                        let center_w = gap_w.min(600.0);
                        let ideal_left = (row_rect.center().x - center_w * 0.5)
                            .clamp(left_edge, (right_edge - center_w).max(left_edge));
                        let lead_space = (ideal_left - ui.cursor().left()).max(0.0);
                        ui.add_space(lead_space);

                        let cur_url = active_tab.as_ref().map(|t| t.url.as_str()).unwrap_or("");
                        let is_https = cur_url.starts_with("https://");
                        let has_cert_err = active_tab
                            .as_ref()
                            .map(|t| t.error_state == BrowserErrorState::CertificateError)
                            .unwrap_or(false);

                        // Single crisp Address / Search Pill (`center_w x 34.0`, single clean outline — no double border)
                        let focus_t = ctx.animate_bool_with_time(
                            egui::Id::new("browser_addr_anim"),
                            app.browser_address_open,
                            0.15,
                        );
                        let (pill_rect, pill_hover_resp) =
                            ui.allocate_exact_size(Vec2::new(center_w, 34.0), Sense::hover());
                        let url_hidden = streamer_mode && !app.browser_url_revealed;
                        if url_hidden {
                            app.browser_address_open = false;
                        }
                        let hovered = pill_hover_resp.hovered() || app.browser_address_open;

                        let idle_stroke = card_stroke(dark);
                        let ac = accent_color(dark);
                        let t_blend = focus_t.max(if hovered { 0.65 } else { 0.0 });
                        let border_col = Color32::from_rgb(
                            (idle_stroke.r() as f32 + (ac.r() as f32 - idle_stroke.r() as f32) * t_blend)
                                as u8,
                            (idle_stroke.g() as f32 + (ac.g() as f32 - idle_stroke.g() as f32) * t_blend)
                                as u8,
                            (idle_stroke.b() as f32 + (ac.b() as f32 - idle_stroke.b() as f32) * t_blend)
                                as u8,
                        );
                        ui.painter().rect(
                            pill_rect,
                            CornerRadius::same(8),
                            if app.browser_address_open || pill_hover_resp.hovered() {
                                card_hover_fill(dark)
                            } else {
                                card_fill(dark)
                            },
                            Stroke::new(1.0_f32, border_col),
                            egui::StrokeKind::Inside,
                        );

                        let inline_sh_w = measure_inline_shields_width(ui, &shields_badge_text);
                        if app.browser_address_open && !url_hidden {
                            // Inset content cleanly inside the rounded outline with matching concentric corner radius (`8 - 4 = 4`)
                            let inner_pill = Rect::from_min_max(
                                Pos2::new(pill_rect.left() + 10.0, pill_rect.top() + 4.0),
                                Pos2::new(pill_rect.right() - 4.0, pill_rect.bottom() - 4.0),
                            );
                            let mut go_hovered = false;
                            let mut eye_edit_hovered = false;
                            let mut shields_edit_hovered = false;
                            let mut text_lost_focus = false;

                            ui.allocate_new_ui(
                                egui::UiBuilder::new()
                                    .max_rect(inner_pill)
                                    .layout(Layout::left_to_right(Align::Center)),
                                |ui| {
                                    ui.set_clip_rect(pill_rect.shrink(1.0));
                                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 0.0);

                                    let (ir, _) =
                                        ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                                    draw_icon(ui.painter(), ir, IconKind::Search, ac);

                                    let go_w = 38.0_f32;
                                    let eye_reserve = if streamer_mode { 29.0 } else { 0.0 };
                                    let edit_w = (inner_pill.width()
                                        - 14.0
                                        - 5.0
                                        - 5.0
                                        - eye_reserve
                                        - go_w
                                        - 5.0
                                        - inline_sh_w)
                                        .max(60.0);

                                    let resp = ui.add_sized(
                                        Vec2::new(edit_w, 24.0),
                                        egui::TextEdit::singleline(&mut app.browser_address_input)
                                            .frame(false)
                                            .hint_text("Search or enter web address..."),
                                    );
                                    if app.focus_browser_address {
                                        resp.request_focus();
                                        if let Some(mut state) =
                                            egui::TextEdit::load_state(&ctx, resp.id)
                                        {
                                            let len = app.browser_address_input.chars().count();
                                            state.cursor.set_char_range(Some(
                                                egui::text::CCursorRange::two(
                                                    egui::text::CCursor::new(0),
                                                    egui::text::CCursor::new(len),
                                                ),
                                            ));
                                            state.store(&ctx, resp.id);
                                        }
                                        app.focus_browser_address = false;
                                        app.browser_address_just_focused = true;
                                    }
                                    if resp.lost_focus() {
                                        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                            let target = app.browser_address_input.clone();
                                            app.navigate_browser_input(&target);
                                        } else {
                                            text_lost_focus = true;
                                        }
                                    }

                                    if streamer_mode {
                                        let eye_r = icon_button_sized(
                                            ui,
                                            IconKind::EyeOff,
                                            true,
                                            Some(ac),
                                            "Hide URL (Streamer Mode stays ON)",
                                            24.0,
                                        );
                                        eye_edit_hovered = eye_r.hovered();
                                        if eye_r.clicked() {
                                            app.browser_url_revealed = false;
                                            app.browser_address_open = false;
                                        }
                                    }

                                    let (go_rect, go_resp) = ui.allocate_exact_size(
                                        Vec2::new(go_w, inner_pill.height()),
                                        Sense::click(),
                                    );
                                    go_hovered = go_resp.hovered();
                                    let go_bg = if go_resp.hovered() {
                                        primary_fill(dark).gamma_multiply(1.12)
                                    } else {
                                        primary_fill(dark)
                                    };
                                    ui.painter().rect_filled(go_rect, CornerRadius::same(5), go_bg);
                                    ui.painter().text(
                                        go_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "Go",
                                        egui::FontId::proportional(12.0),
                                        Color32::WHITE,
                                    );
                                    if go_resp
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        let target = app.browser_address_input.clone();
                                        app.navigate_browser_input(&target);
                                    }

                                    let sh_resp = draw_inline_shields_button(
                                        ui,
                                        inline_sh_w,
                                        inner_pill.height(),
                                        dark,
                                        shields_up,
                                        shields_open,
                                        blocked_count,
                                        &shields_badge_text,
                                    );
                                    shields_toggle_rect = sh_resp.rect;
                                    shields_edit_hovered = sh_resp.hovered();
                                    if sh_resp.clicked() {
                                        app.toggle_browser_popup(BrowserToolbarPopup::Shields);
                                    }
                                },
                            );

                            let just_focused =
                                std::mem::replace(&mut app.browser_address_just_focused, false);
                            let any_pressed = ctx.input(|i| i.pointer.any_pressed());
                            let outside_press = any_pressed
                                && ctx
                                    .input(|i| i.pointer.interact_pos())
                                    .map(|p| !pill_rect.contains(p))
                                    .unwrap_or(true);
                            let latest_in_pill = ctx
                                .input(|i| i.pointer.latest_pos())
                                .map(|p| pill_rect.contains(p))
                                .unwrap_or(false);
                            let window_blurred = app.active_browser_popup.is_none()
                                && ctx.input(|i| i.viewport().focused == Some(false));

                            if !just_focused
                                && (outside_press
                                    || window_blurred
                                    || (text_lost_focus
                                        && !go_hovered
                                        && !eye_edit_hovered
                                        && !shields_edit_hovered
                                        && !latest_in_pill))
                            {
                                app.browser_address_open = false;
                            }
                        } else {
                            let title = active_tab
                                .as_ref()
                                .map(|t| t.title.clone())
                                .or_else(|| {
                                    app.current_browser_app
                                        .as_ref()
                                        .map(|a| a.display_name.clone())
                                })
                                .unwrap_or_else(|| "StreamDock".to_string());
                            let host_preview = url::Url::parse(cur_url)
                                .ok()
                                .and_then(|u| {
                                    u.host_str()
                                        .map(|h| h.strip_prefix("www.").unwrap_or(h).to_string())
                                })
                                .unwrap_or_default();

                            let (sec_kind, sec_col) = if has_cert_err {
                                (IconKind::Warning, danger_text())
                            } else if is_https {
                                (
                                    IconKind::Lock,
                                    if dark {
                                        Color32::from_rgb(95, 210, 140)
                                    } else {
                                        Color32::from_rgb(20, 135, 70)
                                    },
                                )
                            } else {
                                (IconKind::Unlock, secondary_text(dark))
                            };
                            let sec_rect = Rect::from_center_size(
                                Pos2::new(pill_rect.left() + 17.0, pill_rect.center().y),
                                Vec2::splat(14.0),
                            );
                            draw_icon(ui.painter(), sec_rect, sec_kind, sec_col);

                            let display_text = if url_hidden {
                                let app_name = app
                                    .current_browser_app
                                    .as_ref()
                                    .map(|a| a.display_name.clone())
                                    .unwrap_or_else(|| "StreamDock".to_string());
                                format!("{}   •   Streamer Safe", truncate_str(&app_name, 30))
                            } else if !host_preview.is_empty() && title != host_preview {
                                format!("{}   •   {}", truncate_str(&title, 28), host_preview)
                            } else {
                                truncate_str(&title, 44)
                            };

                            // Brave Shields inside the right end of the Search/Address pill
                            let sh_rect = Rect::from_min_size(
                                Pos2::new(
                                    pill_rect.right() - 4.0 - inline_sh_w,
                                    pill_rect.center().y - 13.0,
                                ),
                                Vec2::new(inline_sh_w, 26.0),
                            );
                            let sh_resp = paint_inline_shields_button_at(
                                ui,
                                sh_rect,
                                dark,
                                shields_up,
                                shields_open,
                                blocked_count,
                                &shields_badge_text,
                            );
                            shields_toggle_rect = sh_resp.rect;
                            if sh_resp.clicked() {
                                app.toggle_browser_popup(BrowserToolbarPopup::Shields);
                            }

                            let text_right = if streamer_mode {
                                let eye_rect = Rect::from_center_size(
                                    Pos2::new(sh_rect.left() - 16.0, pill_rect.center().y),
                                    Vec2::splat(24.0),
                                );
                                let eye_resp = ui.interact(
                                    eye_rect,
                                    egui::Id::new("browser_addr_eye_btn"),
                                    Sense::click(),
                                );
                                if eye_resp.hovered() || app.browser_url_revealed {
                                    ui.painter().rect_filled(
                                        eye_rect,
                                        CornerRadius::same(5),
                                        if eye_resp.hovered() {
                                            Color32::from_rgba_unmultiplied(
                                                ac.r(),
                                                ac.g(),
                                                ac.b(),
                                                42,
                                            )
                                        } else {
                                            Color32::from_rgba_unmultiplied(
                                                ac.r(),
                                                ac.g(),
                                                ac.b(),
                                                24,
                                            )
                                        },
                                    );
                                }
                                let (eye_kind, eye_col, eye_tip) = if app.browser_url_revealed {
                                    (
                                        IconKind::EyeOff,
                                        ac,
                                        "Hide URL (Streamer Mode stays ON)",
                                    )
                                } else {
                                    (
                                        IconKind::Eye,
                                        secondary_text(dark),
                                        "Show URL in bar (without turning off Streamer Mode)",
                                    )
                                };
                                draw_icon(
                                    ui.painter(),
                                    Rect::from_center_size(eye_rect.center(), Vec2::splat(14.0)),
                                    eye_kind,
                                    eye_col,
                                );
                                if eye_resp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(eye_tip)
                                    .clicked()
                                {
                                    app.browser_url_revealed = !app.browser_url_revealed;
                                    if !app.browser_url_revealed {
                                        app.browser_address_open = false;
                                    }
                                }
                                eye_rect.left() - 6.0
                            } else {
                                sh_rect.left() - 6.0
                            };

                            let body_rect = Rect::from_min_max(
                                pill_rect.min,
                                Pos2::new(text_right, pill_rect.bottom()),
                            );
                            let body_resp = ui.interact(
                                body_rect,
                                egui::Id::new("browser_addr_body_btn"),
                                Sense::click(),
                            );
                            ui.painter()
                                .with_clip_rect(Rect::from_min_max(
                                    Pos2::new(sec_rect.right() + 6.0, pill_rect.top() + 2.0),
                                    Pos2::new(text_right, pill_rect.bottom() - 2.0),
                                ))
                                .text(
                                    Pos2::new(sec_rect.right() + 9.0, pill_rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    display_text,
                                    egui::FontId::proportional(13.0),
                                    ui.visuals().text_color(),
                                );

                            if url_hidden {
                                body_resp.on_hover_text(
                                    "Streamer Mode active — click the eye icon on the right to reveal URL",
                                );
                            } else if body_resp
                                .on_hover_cursor(egui::CursorIcon::Text)
                                .on_hover_text("Click to enter URL or search (Ctrl+L)")
                                .clicked()
                            {
                                app.close_browser_popup();
                                app.browser_address_input =
                                    active_tab.as_ref().map(|t| t.url.clone()).unwrap_or_default();
                                app.browser_address_open = true;
                                app.focus_browser_address = true;
                                app.focus_parent_window();
                            }
                        }

                        // Right Controls Cluster (all controls inside the same centered row)
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);

                            let more_resp = icon_button_sized(
                                ui,
                                IconKind::More,
                                true,
                                if more_open {
                                    Some(accent_color(dark))
                                } else {
                                    None
                                },
                                "More Options (Alt+E)",
                                TOOLBAR_ICON_SIZE,
                            );
                            more_toggle_rect = more_resp.rect;
                            if more_resp.clicked() {
                                app.toggle_browser_popup(BrowserToolbarPopup::More);
                            }

                            // Downloads button (`28x28` square or compact badge pill `52x28`)
                            let dl_resp = if active_dl > 0 {
                                toolbar_pill_button(
                                    ui,
                                    IconKind::Download,
                                    &active_dl.to_string(),
                                    TOOLBAR_ICON_SIZE,
                                    Some(Color32::from_rgba_unmultiplied(0, 120, 212, 36)),
                                    Some(accent_color(dark)),
                                    Some(accent_color(dark)),
                                )
                            } else {
                                icon_button_sized(
                                    ui,
                                    IconKind::Download,
                                    true,
                                    if downloads_open {
                                        Some(accent_color(dark))
                                    } else {
                                        None
                                    },
                                    "Downloads (Ctrl+J)",
                                    TOOLBAR_ICON_SIZE,
                                )
                            };
                            downloads_toggle_rect = dl_resp.rect;
                            if dl_resp.on_hover_text("Downloads (Ctrl+J)").clicked() {
                                app.toggle_browser_popup(BrowserToolbarPopup::Downloads);
                            }

                            // Extensions button (`28x28`), highlighted when popup open or on a store extension page
                            let on_ext_store = active_tab
                                .as_ref()
                                .and_then(|t| parse_extension_store_url(&t.url))
                                .is_some();
                            let ext_resp = icon_button_sized(
                                ui,
                                IconKind::Puzzle,
                                true,
                                if extensions_open || on_ext_store {
                                    Some(accent_color(dark))
                                } else {
                                    None
                                },
                                if on_ext_store {
                                    "Extensions — Store Extension Detected (Ctrl+Shift+E)"
                                } else {
                                    "Browser Extensions (Ctrl+Shift+E)"
                                },
                                TOOLBAR_ICON_SIZE,
                            );
                            extensions_toggle_rect = ext_resp.rect;
                            if ext_resp.clicked() {
                                app.toggle_browser_popup(BrowserToolbarPopup::Extensions);
                            }

                            // Pinned interactive Extension icon buttons (click to open popup, Ctrl+Click for tab)
                            for ext in &pinned_exts {
                                let icon_path = app
                                    .extension_ui(ext)
                                    .icon_rel_path
                                    .map(|rel| {
                                        extension_icon_abs_path(&ext.folder_path, &rel)
                                            .to_string_lossy()
                                            .to_string()
                                    })
                                    .unwrap_or_default();
                                let tex = app.get_icon_texture(&ctx, &icon_path);
                                let resp = toolbar_extension_icon_button(
                                    ui,
                                    ext,
                                    tex,
                                    dark,
                                    TOOLBAR_ICON_SIZE,
                                );
                                if resp.clicked() {
                                    let ctrl = ui.input(|i| i.modifiers.ctrl);
                                    pending_ext_action =
                                        Some((ext.clone(), Some(resp.rect), ctrl));
                                }
                            }

                            // Compact in-app Streamer Mode toggle pill (`Safe: ON` / `Safe: OFF`)
                            let (sm_icon, sm_fill, sm_fg, sm_stroke, sm_tip) = if streamer_mode {
                                (
                                    IconKind::Lock,
                                    Some(Color32::from_rgba_unmultiplied(32, 175, 110, 36)),
                                    Some(if dark {
                                        Color32::from_rgb(95, 220, 150)
                                    } else {
                                        Color32::from_rgb(18, 130, 72)
                                    }),
                                    Some(Color32::from_rgb(55, 185, 118)),
                                    "Streamer Mode is ON — Click to turn OFF (Ctrl+Shift+M)",
                                )
                            } else {
                                (
                                    IconKind::Unlock,
                                    None,
                                    Some(secondary_text(dark)),
                                    None,
                                    "Streamer Mode is OFF — Click to turn ON (Ctrl+Shift+M)",
                                )
                            };
                            if toolbar_pill_button(
                                ui,
                                sm_icon,
                                sm_label,
                                TOOLBAR_ICON_SIZE,
                                sm_fill,
                                sm_fg,
                                sm_stroke,
                            )
                            .on_hover_text(sm_tip)
                            .clicked()
                            {
                                app.toggle_active_streamer_mode(&ctx);
                            }

                            let existing_bm = active_tab
                                .as_ref()
                                .and_then(|t| app.bookmark_for_url(&t.url));
                            let is_bookmarked = existing_bm.is_some();
                            let bm_tint = if bookmark_open || is_bookmarked {
                                Some(accent_color(dark))
                            } else {
                                None
                            };
                            let bm_tip = if let Some(bm) = existing_bm {
                                format!("Bookmarked in \"{}\" — Edit (Ctrl+D)", bm.folder_name)
                            } else {
                                "Bookmark Page (Ctrl+D)".to_string()
                            };
                            let bm_resp = icon_button_sized(
                                ui,
                                if is_bookmarked {
                                    IconKind::BookmarkFilled
                                } else {
                                    IconKind::Bookmark
                                },
                                active_tab.is_some(),
                                bm_tint,
                                &bm_tip,
                                TOOLBAR_ICON_SIZE,
                            );
                            bookmark_toggle_rect = bm_resp.rect;
                            if bm_resp.clicked() {
                                app.open_or_toggle_bookmark_popup();
                            }
                        });
                    },
                );
            });

        top_y = toolbar_resp.response.rect.bottom();

        // Thin animated loading bar along toolbar bottom edge
        if active_tab.as_ref().map(|t| t.is_loading).unwrap_or(false) {
            let bar_rect =
                Rect::from_min_size(Pos2::new(0.0, top_y - 2.0), Vec2::new(ui.available_width(), 2.5));
            let t = ctx.input(|i| i.time) as f32;
            let x_frac = (t * 0.85) % 1.0;
            let seg_w = bar_rect.width() * 0.30;
            let seg_x = bar_rect.left() + x_frac * (bar_rect.width() + seg_w) - seg_w;
            let clipped = Rect::from_min_max(
                Pos2::new(seg_x.max(0.0), bar_rect.top()),
                Pos2::new((seg_x + seg_w).min(bar_rect.right()), bar_rect.bottom()),
            );
            ui.painter()
                .rect_filled(clipped, CornerRadius::ZERO, accent_color(dark));
        }

        // Tab Strip when >1 tab or pinned — single uniform 28px row with cohesive tab pills
        let tabs = app.webview.tabs_snapshot();
        if tabs.len() > 1 || app.browser_tab_bar_pinned {
            let active_id = app.webview.active_tab_id().map(|s| s.to_string());
            let mut select_tab_id: Option<String> = None;
            let mut close_tab_id: Option<String> = None;

            let tab_resp = egui::Frame::NONE
                .fill(if dark {
                    Color32::from_rgb(13, 17, 26)
                } else {
                    Color32::from_rgb(238, 241, 248)
                })
                .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                .inner_margin(egui::Margin::symmetric(12, 5))
                .show(ui, |ui| {
                    let row_w = ui.available_width();
                    let (row_rect, _) = ui.allocate_exact_size(
                        Vec2::new(row_w, TOOLBAR_ICON_SIZE),
                        Sense::hover(),
                    );
                    let count = tabs.len().max(1) as f32;
                    let gaps = (tabs.len() as f32 - 1.0).max(0.0) * 6.0;
                    let avail_for_tabs = (row_w - TOOLBAR_ICON_SIZE - 8.0 - gaps).max(96.0);
                    let max_tab_w = (avail_for_tabs / count).clamp(96.0, 184.0);

                    ui.allocate_new_ui(
                        egui::UiBuilder::new()
                            .max_rect(row_rect)
                            .layout(Layout::left_to_right(Align::Center)),
                        |ui| {
                            ui.set_clip_rect(row_rect);
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);

                            for tab in &tabs {
                                let is_active = active_id.as_deref() == Some(tab.id.as_str());
                                let label = truncate_str(&tab.title, 20);
                                let font = egui::FontId::proportional(12.5);
                                let fg = if is_active {
                                    ui.visuals().strong_text_color()
                                } else {
                                    secondary_text(dark)
                                };
                                let galley = ui.painter().layout_no_wrap(label, font.clone(), fg);
                                let desired_w = (12.0 + galley.size().x + 8.0 + 18.0 + 6.0)
                                    .clamp(112.0, max_tab_w.max(112.0));

                                let (tab_rect, tab_resp) = ui.allocate_exact_size(
                                    Vec2::new(desired_w, TOOLBAR_ICON_SIZE),
                                    Sense::click(),
                                );
                                let close_rect = Rect::from_center_size(
                                    Pos2::new(tab_rect.right() - 14.0, tab_rect.center().y),
                                    Vec2::splat(18.0),
                                );
                                let pointer_pos = ui.input(|i| i.pointer.hover_pos());
                                let hovering_close = pointer_pos
                                    .map(|p| close_rect.contains(p))
                                    .unwrap_or(false);
                                let hovered = tab_resp.hovered();

                                let bg = if is_active {
                                    card_hover_fill(dark)
                                } else if hovered {
                                    card_fill(dark)
                                } else {
                                    Color32::from_rgba_unmultiplied(
                                        card_fill(dark).r(),
                                        card_fill(dark).g(),
                                        card_fill(dark).b(),
                                        150,
                                    )
                                };
                                let stroke_col = if is_active {
                                    accent_color(dark)
                                } else if hovered {
                                    card_stroke(dark).gamma_multiply(1.25)
                                } else {
                                    card_stroke(dark)
                                };
                                ui.painter().rect(
                                    tab_rect,
                                    CornerRadius::same(7),
                                    bg,
                                    Stroke::new(1.0_f32, stroke_col),
                                    egui::StrokeKind::Inside,
                                );

                                // Title clipped cleanly before the close button
                                let text_clip = Rect::from_min_max(
                                    Pos2::new(tab_rect.left() + 10.0, tab_rect.top() + 2.0),
                                    Pos2::new(close_rect.left() - 4.0, tab_rect.bottom() - 2.0),
                                );
                                ui.painter().with_clip_rect(text_clip).galley(
                                    Pos2::new(
                                        tab_rect.left() + 11.0,
                                        tab_rect.center().y - galley.size().y * 0.5,
                                    ),
                                    galley,
                                    if hovered && !is_active {
                                        ui.visuals().text_color()
                                    } else {
                                        fg
                                    },
                                );

                                // Close button (`×`) nested cleanly inside the right edge of the tab pill
                                if hovering_close {
                                    ui.painter().rect_filled(
                                        close_rect,
                                        CornerRadius::same(4),
                                        Color32::from_rgba_unmultiplied(240, 88, 88, 36),
                                    );
                                }
                                draw_icon(
                                    ui.painter(),
                                    Rect::from_center_size(close_rect.center(), Vec2::splat(9.5)),
                                    IconKind::Close,
                                    if hovering_close {
                                        danger_text()
                                    } else {
                                        secondary_text(dark)
                                    },
                                );

                                if tab_resp.middle_clicked() {
                                    close_tab_id = Some(tab.id.clone());
                                } else if tab_resp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    if hovering_close {
                                        close_tab_id = Some(tab.id.clone());
                                    } else {
                                        select_tab_id = Some(tab.id.clone());
                                    }
                                }
                            }

                            if icon_button_sized(
                                ui,
                                IconKind::Plus,
                                true,
                                None,
                                "New Tab (Ctrl+T)",
                                TOOLBAR_ICON_SIZE,
                            )
                            .clicked()
                            {
                                app.open_browser_new_tab("");
                            }
                        },
                    );
                });
            top_y = tab_resp.response.rect.bottom();

            if let Some(id) = select_tab_id {
                app.webview.select_tab(&id);
            }
            if let Some(id) = close_tab_id {
                app.close_browser_tab(&id);
            }
        }

        // Find-in-Page Bar — uniform 28px centered row
        if app.browser_find_open {
            let find_resp = egui::Frame::NONE
                .fill(card_fill(dark))
                .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                .inner_margin(egui::Margin::symmetric(12, 5))
                .show(ui, |ui| {
                    let row_w = ui.available_width();
                    let (row_rect, _) = ui.allocate_exact_size(
                        Vec2::new(row_w, TOOLBAR_ICON_SIZE),
                        Sense::hover(),
                    );
                    ui.allocate_new_ui(
                        egui::UiBuilder::new()
                            .max_rect(row_rect)
                            .layout(Layout::left_to_right(Align::Center)),
                        |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                            let (ir, _) =
                                ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                            draw_icon(ui.painter(), ir, IconKind::Search, accent_color(dark));
                            ui.label(RichText::new("Find:").size(13.0));
                            let r = ui.add_sized(
                                Vec2::new(240.0, 24.0),
                                egui::TextEdit::singleline(&mut app.browser_find_query)
                                    .hint_text("Search page text..."),
                            );
                            if app.focus_browser_find {
                                r.request_focus();
                                app.focus_browser_find = false;
                            }
                            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                let forward = !ui.input(|i| i.modifiers.shift);
                                app.webview
                                    .find_in_page_active(&app.browser_find_query, forward);
                                r.request_focus();
                            }
                            if icon_button_sized(
                                ui,
                                IconKind::ChevronUp,
                                true,
                                None,
                                "Previous Match (Shift+F3 / Shift+Enter)",
                                TOOLBAR_ICON_SIZE,
                            )
                            .clicked()
                            {
                                app.webview.find_in_page_active(&app.browser_find_query, false);
                            }
                            if icon_button_sized(
                                ui,
                                IconKind::ChevronDown,
                                true,
                                None,
                                "Next Match (F3 / Enter)",
                                TOOLBAR_ICON_SIZE,
                            )
                            .clicked()
                            {
                                app.webview.find_in_page_active(&app.browser_find_query, true);
                            }
                            if icon_button_sized(
                                ui,
                                IconKind::Close,
                                true,
                                None,
                                "Close Find Bar",
                                TOOLBAR_ICON_SIZE,
                            )
                            .clicked()
                            {
                                app.browser_find_open = false;
                                app.webview.clear_find_active();
                            }
                        },
                    );
                });
            top_y = find_resp.response.rect.bottom();
        }
    }

    // Native OS-level floating popups (`show_viewport_immediate`) created hidden at the exact target
    // coordinates, painted first, and revealed synchronously in-place with DWM transitions disabled
    // so they appear in one stationary spot with zero CW_USEDEFAULT / right-to-left slide.
    let inner_rect = ctx.input(|i| i.viewport().inner_rect);
    let latest_pos = ctx.input(|i| i.pointer.latest_pos().or_else(|| i.pointer.interact_pos()));
    let over_any_toggle = latest_pos
        .map(|p| {
            waffle_toggle_rect.contains(p)
                || obs_toggle_rect.contains(p)
                || bookmark_toggle_rect.contains(p)
                || shields_toggle_rect.contains(p)
                || extensions_toggle_rect.contains(p)
                || downloads_toggle_rect.contains(p)
                || more_toggle_rect.contains(p)
        })
        .unwrap_or(false);

    if let (Some(which_popup), Some(vr)) = (app.active_browser_popup, inner_rect) {
        let (trigger_rect, left_align, size, id_str, title_str) = match which_popup {
            BrowserToolbarPopup::Apps => (
                waffle_toggle_rect,
                true,
                Vec2::new(376.0, 430.0),
                "sd_popup_apps",
                "StreamDockPopup_Apps",
            ),
            BrowserToolbarPopup::ObsHelp => (
                obs_toggle_rect,
                true,
                Vec2::new(428.0, 310.0),
                "sd_popup_obs_help",
                "StreamDockPopup_ObsHelp",
            ),
            BrowserToolbarPopup::Bookmark => (
                bookmark_toggle_rect,
                false,
                Vec2::new(336.0, 294.0),
                "sd_popup_bookmark",
                "StreamDockPopup_Bookmark",
            ),
            BrowserToolbarPopup::Shields => (
                shields_toggle_rect,
                false,
                Vec2::new(372.0, 444.0),
                "sd_popup_shields",
                "StreamDockPopup_Shields",
            ),
            BrowserToolbarPopup::Extensions => (
                extensions_toggle_rect,
                false,
                Vec2::new(432.0, 456.0),
                "sd_popup_extensions",
                "StreamDockPopup_Extensions",
            ),
            BrowserToolbarPopup::Downloads => (
                downloads_toggle_rect,
                false,
                Vec2::new(360.0, 396.0),
                "sd_popup_downloads",
                "StreamDockPopup_Downloads",
            ),
            BrowserToolbarPopup::More => (
                more_toggle_rect,
                false,
                Vec2::new(248.0, 422.0),
                "sd_popup_more",
                "StreamDockPopup_More",
            ),
        };

        // Guard against spawning before trigger button layout exists (never spawn at 0,0 / center)
        if trigger_rect.width() > 1.0 && trigger_rect.height() > 1.0 {
            let win_w = vr.width();
            let raw_rel_x = if left_align {
                trigger_rect.left()
            } else {
                trigger_rect.right() - size.x
            };
            let rel_x = raw_rel_x.clamp(8.0, (win_w - size.x - 8.0).max(8.0));
            let rel_y = trigger_rect.bottom() + 5.0;
            let pos = Pos2::new(vr.left() + rel_x, vr.top() + rel_y);
            let mut close_popup = false;

            ctx.show_viewport_immediate(
                ViewportId::from_hash_of(id_str),
                ViewportBuilder::default()
                    .with_title(title_str)
                    .with_visible(false)
                    .with_decorations(false)
                    .with_resizable(false)
                    .with_always_on_top()
                    .with_taskbar(false)
                    .with_position(pos)
                    .with_inner_size(size),
                |pctx, _| {
                    if pctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                        close_popup = true;
                    }
                    if pctx.input(|i| i.viewport().focused == Some(true)) {
                        app.browser_popup_was_focused = true;
                    } else if app.browser_popup_was_focused
                        && pctx.input(|i| i.viewport().focused == Some(false))
                        && !over_any_toggle
                    {
                        close_popup = true;
                    }

                    egui::CentralPanel::default()
                        .frame(
                            egui::Frame::NONE
                                .fill(card_fill(dark))
                                .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                                .inner_margin(egui::Margin::same(14)),
                        )
                        .show(pctx, |ui| {
                            match which_popup {
                                BrowserToolbarPopup::ObsHelp => {
                                    match crate::ui_settings::render_obs_capture_guide_body(
                                        ui,
                                        pctx,
                                        dark,
                                        app.settings.show_obs_streamer_toast,
                                    ) {
                                        crate::ui_settings::ObsGuideAction::Dismiss => {
                                            close_popup = true;
                                        }
                                        crate::ui_settings::ObsGuideAction::DisableTips => {
                                            app.disable_obs_tips(&ctx);
                                            close_popup = true;
                                        }
                                        crate::ui_settings::ObsGuideAction::None => {}
                                    }
                                }
                                BrowserToolbarPopup::Apps => {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("Switch Site / Application")
                                                .size(15.0)
                                                .strong(),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if icon_button_sized(
                                                    ui,
                                                    IconKind::Close,
                                                    true,
                                                    None,
                                                    "Close",
                                                    26.0,
                                                )
                                                .clicked()
                                                {
                                                    close_popup = true;
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(6.0);
                                    egui::Frame::NONE
                                        .fill(toolbar_fill(dark))
                                        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(egui::Margin::symmetric(8, 4))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let (ir, _) = ui.allocate_exact_size(
                                                    Vec2::splat(13.0),
                                                    Sense::hover(),
                                                );
                                                draw_icon(
                                                    ui.painter(),
                                                    ir,
                                                    IconKind::Search,
                                                    secondary_text(dark),
                                                );
                                                ui.add_sized(
                                                    Vec2::new(310.0, 22.0),
                                                    egui::TextEdit::singleline(
                                                        &mut app.browser_waffle_search,
                                                    )
                                                    .frame(false)
                                                    .hint_text("Filter saved apps..."),
                                                );
                                            });
                                        });
                                    ui.add_space(8.0);
                                    let items = app.launcher_apps(&app.browser_waffle_search);
                                    egui::ScrollArea::vertical()
                                        .max_height(332.0)
                                        .show(ui, |ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                                                for item in items {
                                                    let tex = app
                                                        .get_icon_texture(pctx, &item.icon_path);
                                                    if render_waffle_tile(ui, &item, tex, dark)
                                                        .clicked()
                                                    {
                                                        close_popup = true;
                                                        app.browser_waffle_search.clear();
                                                        launch_target = Some(item);
                                                    }
                                                }
                                            });
                                        });
                                }
                                BrowserToolbarPopup::Bookmark => {
                                    ui.horizontal(|ui| {
                                        let (bm_r, _) = ui.allocate_exact_size(
                                            Vec2::splat(18.0),
                                            Sense::hover(),
                                        );
                                        draw_icon(
                                            ui.painter(),
                                            bm_r,
                                            IconKind::BookmarkFilled,
                                            accent_color(dark),
                                        );
                                        ui.label(
                                            RichText::new("Bookmark Added")
                                                .size(14.5)
                                                .strong(),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if icon_button_sized(
                                                    ui,
                                                    IconKind::Close,
                                                    true,
                                                    None,
                                                    "Close",
                                                    26.0,
                                                )
                                                .clicked()
                                                {
                                                    close_popup = true;
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new("Name")
                                            .size(11.5)
                                            .color(secondary_text(dark)),
                                    );
                                    let title_edit = ui.add_sized(
                                        Vec2::new(ui.available_width(), 26.0),
                                        egui::TextEdit::singleline(&mut app.bookmark_popup_title)
                                            .hint_text("Bookmark title..."),
                                    );
                                    if title_edit.lost_focus()
                                        && pctx.input(|i| i.key_pressed(egui::Key::Enter))
                                    {
                                        app.save_bookmark_popup();
                                        close_popup = true;
                                    }
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new("Folder")
                                            .size(11.5)
                                            .color(secondary_text(dark)),
                                    );
                                    egui::Frame::NONE
                                        .fill(toolbar_fill(dark))
                                        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(egui::Margin::same(6))
                                        .show(ui, |ui| {
                                            egui::ScrollArea::vertical()
                                                .id_salt("sd_bm_popup_folders")
                                                .max_height(82.0)
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    let folders = app.bookmark_folders.clone();
                                                    for folder in folders {
                                                        let selected = app
                                                            .bookmark_popup_folder
                                                            .eq_ignore_ascii_case(&folder);
                                                        let row_resp = ui.add_sized(
                                                            Vec2::new(ui.available_width(), 24.0),
                                                            egui::Button::new(
                                                                RichText::new(if selected {
                                                                    format!("●  {folder}")
                                                                } else {
                                                                    format!("○  {folder}")
                                                                })
                                                                .size(12.5)
                                                                .color(if selected {
                                                                    accent_color(dark)
                                                                } else {
                                                                    ui.visuals().text_color()
                                                                }),
                                                            )
                                                            .fill(if selected {
                                                                accent_color(dark)
                                                                    .linear_multiply(0.16)
                                                            } else {
                                                                Color32::TRANSPARENT
                                                            })
                                                            .stroke(Stroke::NONE),
                                                        );
                                                        if row_resp.clicked() {
                                                            app.bookmark_popup_folder = folder;
                                                            app.save_bookmark_popup();
                                                        }
                                                    }
                                                });
                                        });
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        let nf_w = (ui.available_width() - 78.0).max(120.0);
                                        let nf_edit = ui.add_sized(
                                            Vec2::new(nf_w, 26.0),
                                            egui::TextEdit::singleline(
                                                &mut app.bookmark_popup_new_folder,
                                            )
                                            .hint_text("New folder name..."),
                                        );
                                        let enter_nf = nf_edit.lost_focus()
                                            && pctx.input(|i| i.key_pressed(egui::Key::Enter));
                                        let can_add_nf =
                                            !app.bookmark_popup_new_folder.trim().is_empty();
                                        if (ui
                                            .add_enabled(
                                                can_add_nf,
                                                egui::Button::new("+ Folder")
                                                    .min_size(Vec2::new(72.0, 26.0)),
                                            )
                                            .clicked()
                                            || enter_nf)
                                            && can_add_nf
                                        {
                                            let raw = app.bookmark_popup_new_folder.clone();
                                            if let Some(created) = app.create_bookmark_folder(&raw) {
                                                app.bookmark_popup_folder = created;
                                                app.bookmark_popup_new_folder.clear();
                                                app.save_bookmark_popup();
                                            }
                                        }
                                    });
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new("Remove").color(Color32::from_rgb(
                                                        239, 68, 68,
                                                    )),
                                                )
                                                .min_size(Vec2::new(76.0, 28.0)),
                                            )
                                            .clicked()
                                        {
                                            app.remove_active_bookmark_popup();
                                            close_popup = true;
                                        }
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new("Done")
                                                                .color(Color32::WHITE)
                                                                .strong(),
                                                        )
                                                        .fill(accent_color(dark))
                                                        .min_size(Vec2::new(82.0, 28.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    app.save_bookmark_popup();
                                                    close_popup = true;
                                                }
                                            },
                                        );
                                    });
                                }
                                BrowserToolbarPopup::Shields => {
                                    let brave_orange = Color32::from_rgb(251, 84, 43);
                                    let host_display = if cur_host.is_empty() {
                                        "Current Site".to_string()
                                    } else {
                                        cur_host.clone()
                                    };
                                    ui.horizontal(|ui| {
                                        let (sh_r, _) = ui.allocate_exact_size(
                                            Vec2::splat(20.0),
                                            Sense::hover(),
                                        );
                                        draw_icon(
                                            ui.painter(),
                                            sh_r,
                                            IconKind::Shield,
                                            if shields_up {
                                                brave_orange
                                            } else {
                                                secondary_text(dark)
                                            },
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new("StreamDock Shields")
                                                    .size(14.5)
                                                    .strong(),
                                            );
                                            ui.label(
                                                RichText::new(&host_display)
                                                    .size(11.5)
                                                    .color(secondary_text(dark)),
                                            );
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if icon_button_sized(
                                                    ui,
                                                    IconKind::Close,
                                                    true,
                                                    None,
                                                    "Close",
                                                    26.0,
                                                )
                                                .clicked()
                                                {
                                                    close_popup = true;
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(8.0);

                                    // Master Site Shields UP / DOWN Toggle Card
                                    egui::Frame::NONE
                                        .fill(if shields_up {
                                            Color32::from_rgba_unmultiplied(251, 84, 43, 24)
                                        } else {
                                            toolbar_fill(dark)
                                        })
                                        .stroke(Stroke::new(
                                            1.0_f32,
                                            if shields_up {
                                                brave_orange
                                            } else {
                                                card_stroke(dark)
                                            },
                                        ))
                                        .corner_radius(CornerRadius::same(8))
                                        .inner_margin(egui::Margin::symmetric(10, 8))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                ui.vertical(|ui| {
                                                    ui.label(
                                                        RichText::new(if shields_up {
                                                            "Shields are UP"
                                                        } else {
                                                            "Shields are DOWN"
                                                        })
                                                        .strong()
                                                        .color(if shields_up {
                                                            if dark {
                                                                Color32::from_rgb(255, 138, 98)
                                                            } else {
                                                                Color32::from_rgb(200, 56, 20)
                                                            }
                                                        } else {
                                                            secondary_text(dark)
                                                        }),
                                                    );
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{blocked_count} trackers & ads blocked"
                                                        ))
                                                        .size(12.0)
                                                        .color(secondary_text(dark)),
                                                    );
                                                });
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        let btn_label = if shields_up {
                                                            "Turn Off"
                                                        } else {
                                                            "Turn On"
                                                        };
                                                        if ui
                                                            .add(
                                                                egui::Button::new(
                                                                    RichText::new(btn_label)
                                                                        .color(if shields_up {
                                                                            ui.visuals()
                                                                                .text_color()
                                                                        } else {
                                                                            Color32::WHITE
                                                                        }),
                                                                )
                                                                .fill(if shields_up {
                                                                    card_hover_fill(dark)
                                                                } else {
                                                                    brave_orange
                                                                }),
                                                            )
                                                            .clicked()
                                                        {
                                                            if !app.settings.shields_enabled
                                                                && !shields_up
                                                            {
                                                                app.settings.shields_enabled = true;
                                                                if app.settings.shields_level
                                                                    == "Off"
                                                                {
                                                                    app.settings.shields_level =
                                                                        "Standard".to_string();
                                                                }
                                                                let mut allow = parse_host_list(
                                                                    &app.settings
                                                                        .shields_allowlisted_hosts,
                                                                );
                                                                allow.retain(|h| {
                                                                    !host_matches_rule(
                                                                        &cur_host, h,
                                                                    )
                                                                });
                                                                app.settings
                                                                    .shields_allowlisted_hosts =
                                                                    allow.join(", ");
                                                                app.save_settings(&ctx);
                                                                app.webview.reload_active();
                                                            } else {
                                                                app.toggle_shields_for_host(
                                                                    &cur_host, &ctx,
                                                                );
                                                            }
                                                        }
                                                    },
                                                );
                                            });
                                        });

                                    ui.add_space(8.0);
                                    let mut shields_changed = false;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Blocking Level:").size(12.5));
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                for (lvl, label) in [
                                                    (ShieldsLevel::Aggressive, "Aggressive"),
                                                    (ShieldsLevel::Standard, "Standard"),
                                                    (ShieldsLevel::Off, "Off"),
                                                ] {
                                                    let cur_lvl = ShieldsLevel::from_str_lossy(
                                                        &app.settings.shields_level,
                                                    );
                                                    if ui
                                                        .selectable_label(cur_lvl == lvl, label)
                                                        .clicked()
                                                    {
                                                        app.settings.shields_level =
                                                            lvl.as_str().to_string();
                                                        if lvl != ShieldsLevel::Off {
                                                            app.settings.shields_enabled = true;
                                                        }
                                                        shields_changed = true;
                                                    }
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(4.0);
                                    if ui
                                        .checkbox(
                                            &mut app.settings.shields_cosmetic_filtering,
                                            "Hide ad elements & YouTube ad cleanup",
                                        )
                                        .changed()
                                    {
                                        shields_changed = true;
                                    }
                                    if ui
                                        .checkbox(
                                            &mut app.settings.shields_strip_tracking_params,
                                            "Strip tracking params (utm_*, fbclid, gclid)",
                                        )
                                        .changed()
                                    {
                                        shields_changed = true;
                                    }
                                    if ui
                                        .checkbox(
                                            &mut app.settings.shields_block_annoyances,
                                            "Block cookie & promo annoyance banners",
                                        )
                                        .changed()
                                    {
                                        shields_changed = true;
                                    }
                                    if shields_changed {
                                        app.save_settings(&ctx);
                                        app.webview.reload_active();
                                    }

                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new("Blocked Domains on This Page")
                                            .size(12.0)
                                            .strong()
                                            .color(secondary_text(dark)),
                                    );
                                    ui.add_space(4.0);

                                    let blocked_hosts = active_tab
                                        .as_ref()
                                        .map(|t| t.blocked_domains.clone())
                                        .unwrap_or_default();
                                    egui::ScrollArea::vertical()
                                        .id_salt("shields_blocked_domains_scroll")
                                        .max_height(116.0)
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            if blocked_hosts.is_empty() {
                                                ui.label(
                                                    RichText::new(
                                                        "No ads or trackers detected on this page yet.",
                                                    )
                                                    .size(11.5)
                                                    .color(secondary_text(dark)),
                                                );
                                            } else {
                                                for (host, hits) in blocked_hosts {
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            RichText::new(&host)
                                                                .monospace()
                                                                .size(11.5),
                                                        );
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                ui.label(
                                                                    RichText::new(format!(
                                                                        "×{hits}"
                                                                    ))
                                                                    .size(11.0)
                                                                    .color(brave_orange),
                                                                );
                                                            },
                                                        );
                                                    });
                                                }
                                            }
                                        });
                                }
                                BrowserToolbarPopup::Extensions => {
                                    let enabled_cnt =
                                        app.extensions.iter().filter(|e| e.is_enabled).count();
                                    let pinned_cnt =
                                        app.extensions.iter().filter(|e| e.is_pinned).count();
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "Extensions ({enabled_cnt}  •  {pinned_cnt}/{} pinned)",
                                                app.max_pinned_extensions
                                            ))
                                            .size(14.5)
                                            .strong(),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if icon_button_sized(
                                                    ui,
                                                    IconKind::Close,
                                                    true,
                                                    None,
                                                    "Close",
                                                    26.0,
                                                )
                                                .clicked()
                                                {
                                                    close_popup = true;
                                                }
                                                if ui
                                                    .button("Web Store")
                                                    .on_hover_text(
                                                        "Open Chrome Web Store in a new tab",
                                                    )
                                                    .clicked()
                                                {
                                                    close_popup = true;
                                                    app.open_browser_new_tab(
                                                        "https://chromewebstore.google.com/",
                                                    );
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(6.0);

                                    // Auto-detect extension store page on the active tab
                                    let active_store = active_tab.as_ref().and_then(|t| {
                                        parse_extension_store_url(&t.url)
                                            .map(|info| (t.url.clone(), info))
                                    });
                                    if let Some((store_url, (kind, ext_id, slug))) = active_store {
                                        let store_label = match kind {
                                            ExtensionStoreKind::ChromeWebStore => "Chrome Web Store",
                                            ExtensionStoreKind::EdgeAddons => "Edge Add-ons",
                                        };
                                        let ext_label = slug.unwrap_or_else(|| ext_id.clone());
                                        egui::Frame::NONE
                                            .fill(Color32::from_rgba_unmultiplied(
                                                0, 120, 212, 28,
                                            ))
                                            .stroke(Stroke::new(1.0_f32, accent_color(dark)))
                                            .corner_radius(CornerRadius::same(8))
                                            .inner_margin(egui::Margin::symmetric(10, 8))
                                            .show(ui, |ui| {
                                                ui.set_width(322.0);
                                                ui.horizontal(|ui| {
                                                    ui.vertical(|ui| {
                                                        ui.label(
                                                            RichText::new(truncate_str(
                                                                &ext_label, 24,
                                                            ))
                                                            .strong(),
                                                        );
                                                        ui.label(
                                                            RichText::new(store_label)
                                                                .size(11.0)
                                                                .color(secondary_text(dark)),
                                                        );
                                                    });
                                                    ui.with_layout(
                                                        Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            let btn_label =
                                                                if app.is_installing_extension {
                                                                    "Installing..."
                                                                } else {
                                                                    "Install"
                                                                };
                                                            if ui
                                                                .add_enabled(
                                                                    !app.is_installing_extension,
                                                                    egui::Button::new(
                                                                        RichText::new(btn_label)
                                                                            .color(Color32::WHITE),
                                                                    )
                                                                    .fill(primary_fill(dark)),
                                                                )
                                                                .clicked()
                                                            {
                                                                app.start_install_extension_from_store(
                                                                    &store_url,
                                                                );
                                                            }
                                                        },
                                                    );
                                                });
                                            });
                                        ui.add_space(6.0);
                                    }

                                    // Store URL / Extension ID input
                                    ui.horizontal(|ui| {
                                        let btn_w = 64.0_f32;
                                        let edit_w = (ui.available_width() - btn_w - 8.0).max(160.0);
                                        let resp = ui.add_sized(
                                            Vec2::new(edit_w, 28.0),
                                            egui::TextEdit::singleline(
                                                &mut app.extension_store_input,
                                            )
                                            .hint_text("Paste store URL or extension ID..."),
                                        );
                                        let enter_install = resp.lost_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                        let install_clicked = ui
                                            .add_enabled_ui(
                                                !app.is_installing_extension
                                                    && !app.extension_store_input.trim().is_empty(),
                                                |ui| {
                                                    ui.add_sized(
                                                        Vec2::new(btn_w, 28.0),
                                                        egui::Button::new(if app.is_installing_extension {
                                                            "..."
                                                        } else {
                                                            "Install"
                                                        }),
                                                    )
                                                },
                                            )
                                            .inner
                                            .clicked();
                                        if enter_install || install_clicked {
                                            let url = app.extension_store_input.clone();
                                            app.start_install_extension_from_store(&url);
                                        }
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if ui.button("Add Folder...").clicked() {
                                            app.install_extension_from_folder_picker();
                                        }
                                        if ui.button("Add .crx / .zip...").clicked() {
                                            app.install_extension_from_archive_picker();
                                        }
                                    });

                                    if !app.extension_dialog_error.is_empty() {
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(&app.extension_dialog_error)
                                                .size(11.5)
                                                .color(danger_text()),
                                        );
                                    } else if !app.extension_dialog_message.is_empty()
                                        && !app.is_installing_extension
                                        && app.extension_activating_until.is_none()
                                    {
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(&app.extension_dialog_message)
                                                .size(11.5)
                                                .color(Color32::from_rgb(95, 210, 140)),
                                        );
                                    }

                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.add_space(4.0);

                                    let busy_loading = app.is_installing_extension
                                        || app.extension_activating_until.is_some();
                                    if busy_loading {
                                        let stage = if app.is_installing_extension {
                                            app.extension_install_stage.as_str()
                                        } else {
                                            "Activating extension in browser profile..."
                                        };
                                        render_extension_loading_screen(
                                            ui,
                                            stage,
                                            dark,
                                            ui.available_width(),
                                            258.0,
                                        );
                                    } else {
                                        egui::ScrollArea::vertical()
                                            .id_salt("ext_popup_scroll")
                                            .max_height(262.0)
                                            .show(ui, |ui| {
                                            if app.extensions.is_empty() {
                                                ui.add_space(12.0);
                                                ui.label(
                                                    RichText::new(
                                                        "No extensions installed. Open a Chrome Web Store / Edge Add-ons extension page or add one above.",
                                                    )
                                                    .size(12.0)
                                                    .color(secondary_text(dark)),
                                                );
                                            } else {
                                                let exts = app.extensions.clone();
                                                for ext in exts {
                                                    let mut enabled = ext.is_enabled;
                                                    let meta = app.extension_ui(&ext);
                                                    let has_popup = meta.popup_path.is_some();
                                                    let has_ui =
                                                        has_popup || meta.options_path.is_some();
                                                    let is_loaded = !ext.runtime_id.trim().is_empty()
                                                        || app
                                                            .webview
                                                            .runtime_extension_id(&ext.name)
                                                            .is_some();
                                                    let icon_path = meta
                                                        .icon_rel_path
                                                        .map(|rel| {
                                                            extension_icon_abs_path(
                                                                &ext.folder_path,
                                                                &rel,
                                                            )
                                                            .to_string_lossy()
                                                            .to_string()
                                                        })
                                                        .unwrap_or_default();
                                                    let ext_tex =
                                                        app.get_icon_texture(ui.ctx(), &icon_path);
                                                    egui::Frame::NONE
                                                        .fill(toolbar_fill(dark))
                                                        .stroke(Stroke::new(
                                                            1.0_f32,
                                                            card_stroke(dark),
                                                        ))
                                                        .corner_radius(CornerRadius::same(7))
                                                        .inner_margin(egui::Margin::symmetric(10, 8))
                                                        .show(ui, |ui| {
                                                            let card_w = ui.available_width();
                                                            let (row_rect, _) = ui.allocate_exact_size(
                                                                Vec2::new(card_w, 36.0),
                                                                Sense::hover(),
                                                            );
                                                            let controls_w = if has_ui {
                                                                48.0 + 4.0 + 24.0 + 4.0 + 24.0 + 4.0 + 24.0
                                                            } else {
                                                                24.0 + 4.0 + 24.0
                                                            };
                                                            let left_rect = Rect::from_min_max(
                                                                row_rect.min,
                                                                Pos2::new(
                                                                    (row_rect.right() - controls_w - 8.0)
                                                                        .max(row_rect.left() + 60.0),
                                                                    row_rect.bottom(),
                                                                ),
                                                            );
                                                            let right_rect = Rect::from_min_max(
                                                                Pos2::new(
                                                                    row_rect.right() - controls_w,
                                                                    row_rect.top(),
                                                                ),
                                                                row_rect.max,
                                                            );

                                                            ui.allocate_new_ui(
                                                                egui::UiBuilder::new()
                                                                    .max_rect(left_rect)
                                                                    .layout(Layout::left_to_right(
                                                                        Align::Center,
                                                                    )),
                                                                |ui| {
                                                                    ui.set_clip_rect(left_rect);
                                                                    ui.spacing_mut().item_spacing.x =
                                                                        8.0;
                                                                    if ui
                                                                        .checkbox(&mut enabled, "")
                                                                        .changed()
                                                                    {
                                                                        if let Err(e) = app
                                                                            .db
                                                                            .toggle_extension(
                                                                                &ext.id, enabled,
                                                                            )
                                                                        {
                                                                            app.extension_dialog_error =
                                                                                e;
                                                                        } else {
                                                                            if !enabled {
                                                                                app.webview.invalidate_extension_popup(&ext.id);
                                                                            }
                                                                            app.reload_library();
                                                                            app.apply_extensions_to_open_tabs();
                                                                        }
                                                                    }
                                                                    paint_small_ext_icon(
                                                                        ui, &ext.name, ext_tex,
                                                                        dark, 22.0,
                                                                    );
                                                                    ui.vertical(|ui| {
                                                                        ui.spacing_mut()
                                                                            .item_spacing
                                                                            .y = 1.0;
                                                                        ui.add(
                                                                            egui::Label::new(
                                                                                RichText::new(&ext.name)
                                                                                    .size(13.0)
                                                                                    .strong(),
                                                                            )
                                                                            .truncate(),
                                                                        );
                                                                        let status_lbl =
                                                                            if !ext.is_enabled {
                                                                                "Disabled"
                                                                            } else if has_popup
                                                                                && is_loaded
                                                                            {
                                                                                "Popup ready"
                                                                            } else if is_loaded {
                                                                                "Active on pages"
                                                                            } else {
                                                                                "Ready on next tab"
                                                                            };
                                                                        let has_desc = !ext
                                                                            .description
                                                                            .trim()
                                                                            .is_empty();
                                                                        let is_expanded = app
                                                                            .expanded_extension_ids
                                                                            .contains(&ext.id);
                                                                        ui.horizontal(|ui| {
                                                                            ui.spacing_mut()
                                                                                .item_spacing
                                                                                .x = 6.0;
                                                                            let sub_txt = format!(
                                                                                "v{}  •  {}",
                                                                                ext.version,
                                                                                status_lbl
                                                                            );
                                                                            if has_desc {
                                                                                let toggle_w = 60.0_f32;
                                                                                let max_sub_w = (ui
                                                                                    .available_width()
                                                                                    - toggle_w
                                                                                    - 6.0)
                                                                                    .max(40.0);
                                                                                ui.allocate_ui(
                                                                                    Vec2::new(
                                                                                        max_sub_w,
                                                                                        15.0,
                                                                                    ),
                                                                                    |ui| {
                                                                                        ui.add(
                                                                                            egui::Label::new(
                                                                                                RichText::new(sub_txt)
                                                                                                    .size(11.0)
                                                                                                    .color(secondary_text(dark)),
                                                                                            )
                                                                                            .truncate(),
                                                                                        );
                                                                                    },
                                                                                );
                                                                                let lbl =
                                                                                    if is_expanded {
                                                                                        "Show less"
                                                                                    } else {
                                                                                        "Show more"
                                                                                    };
                                                                                if ui
                                                                                    .add(
                                                                                        egui::Link::new(
                                                                                            RichText::new(lbl)
                                                                                                .size(11.0)
                                                                                                .color(accent_color(dark)),
                                                                                        ),
                                                                                    )
                                                                                    .clicked()
                                                                                {
                                                                                    if is_expanded {
                                                                                        app.expanded_extension_ids.remove(&ext.id);
                                                                                    } else {
                                                                                        app.expanded_extension_ids.insert(ext.id.clone());
                                                                                    }
                                                                                }
                                                                            } else {
                                                                                ui.add(
                                                                                    egui::Label::new(
                                                                                        RichText::new(sub_txt)
                                                                                            .size(11.0)
                                                                                            .color(secondary_text(dark)),
                                                                                    )
                                                                                    .truncate(),
                                                                                );
                                                                            }
                                                                        });
                                                                    });
                                                                },
                                                            );

                                                            ui.allocate_new_ui(
                                                                egui::UiBuilder::new()
                                                                    .max_rect(right_rect)
                                                                    .layout(Layout::right_to_left(
                                                                        Align::Center,
                                                                    )),
                                                                |ui| {
                                                                    ui.spacing_mut().item_spacing.x =
                                                                        4.0;
                                                                    if icon_button_sized(
                                                                        ui,
                                                                        IconKind::Trash,
                                                                        true,
                                                                        None,
                                                                        "Remove extension",
                                                                        24.0,
                                                                    )
                                                                    .clicked()
                                                                    {
                                                                        app.remove_extension(
                                                                            &ext.id,
                                                                        );
                                                                    }
                                                                    if icon_button_sized(
                                                                        ui,
                                                                        IconKind::Pin,
                                                                        true,
                                                                        if ext.is_pinned {
                                                                            Some(accent_color(dark))
                                                                        } else {
                                                                            None
                                                                        },
                                                                        if ext.is_pinned {
                                                                            "Pinned to toolbar — Click to unpin"
                                                                        } else if pinned_cnt
                                                                            >= app.max_pinned_extensions
                                                                        {
                                                                            "Toolbar pin limit reached — Click for details"
                                                                        } else {
                                                                            "Pin to toolbar"
                                                                        },
                                                                        24.0,
                                                                    )
                                                                    .clicked()
                                                                    {
                                                                        app.try_toggle_extension_pin(
                                                                            &ext.id,
                                                                        );
                                                                    }
                                                                    if has_ui {
                                                                        if icon_button_sized(
                                                                            ui,
                                                                            IconKind::ExternalLink,
                                                                            ext.is_enabled,
                                                                            None,
                                                                            "Open in new tab",
                                                                            24.0,
                                                                        )
                                                                        .clicked()
                                                                        {
                                                                            close_popup = true;
                                                                            pending_ext_action =
                                                                                Some((
                                                                                    ext.clone(),
                                                                                    None,
                                                                                    true,
                                                                                ));
                                                                        }
                                                                        if ui
                                                                            .add_enabled_ui(
                                                                                ext.is_enabled,
                                                                                |ui| {
                                                                                    ui.add_sized(
                                                                                        Vec2::new(
                                                                                            48.0,
                                                                                            24.0,
                                                                                        ),
                                                                                        egui::Button::new(
                                                                                            RichText::new("Open")
                                                                                                .size(11.5)
                                                                                                .color(Color32::WHITE),
                                                                                        )
                                                                                        .fill(primary_fill(dark)),
                                                                                    )
                                                                                },
                                                                            )
                                                                            .inner
                                                                            .on_hover_text(
                                                                                "Open interactive extension popup",
                                                                            )
                                                                            .clicked()
                                                                        {
                                                                            close_popup = true;
                                                                            pending_ext_action =
                                                                                Some((
                                                                                    ext.clone(),
                                                                                    Some(extensions_toggle_rect),
                                                                                    false,
                                                                                ));
                                                                        }
                                                                    }
                                                                },
                                                            );
                                                            if app
                                                                .expanded_extension_ids
                                                                .contains(&ext.id)
                                                                && !ext
                                                                    .description
                                                                    .trim()
                                                                    .is_empty()
                                                            {
                                                                ui.add_space(6.0);
                                                                render_expanded_ext_description(
                                                                    ui,
                                                                    &ext.description,
                                                                    dark,
                                                                    card_fill(dark),
                                                                );
                                                            }
                                                        });
                                                    ui.add_space(5.0);
                                                }
                                            }
                                        });
                                    }
                                }
                                BrowserToolbarPopup::Downloads => {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Downloads").size(15.0).strong());
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if icon_button_sized(
                                                    ui,
                                                    IconKind::Close,
                                                    true,
                                                    None,
                                                    "Close",
                                                    26.0,
                                                )
                                                .clicked()
                                                {
                                                    close_popup = true;
                                                }
                                                if ui.button("Clear Completed").clicked() {
                                                    app.webview.clear_completed_downloads();
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.add_space(6.0);
                                    let dls = app.webview.downloads_snapshot();
                                    if dls.is_empty() {
                                        ui.label(
                                            RichText::new("No downloads yet.")
                                                .color(secondary_text(dark)),
                                        );
                                    } else {
                                        egui::ScrollArea::vertical()
                                            .max_height(316.0)
                                            .show(ui, |ui| {
                                                for dl in dls {
                                                    egui::Frame::NONE
                                                        .fill(toolbar_fill(dark))
                                                        .stroke(Stroke::new(
                                                            1.0_f32,
                                                            card_stroke(dark),
                                                        ))
                                                        .corner_radius(CornerRadius::same(8))
                                                        .inner_margin(egui::Margin::same(10))
                                                        .show(ui, |ui| {
                                                            ui.set_width(318.0);
                                                            ui.horizontal(|ui| {
                                                                ui.label(
                                                                    RichText::new(&dl.file_name)
                                                                        .strong(),
                                                                );
                                                                ui.with_layout(
                                                                    Layout::right_to_left(
                                                                        Align::Center,
                                                                    ),
                                                                    |ui| {
                                                                        if icon_button_sized(
                                                                            ui,
                                                                            IconKind::Folder,
                                                                            true,
                                                                            None,
                                                                            "Show in Folder",
                                                                            26.0,
                                                                        )
                                                                        .clicked()
                                                                        {
                                                                            show_file_in_explorer(
                                                                                std::path::Path::new(&dl.file_path),
                                                                            );
                                                                        }
                                                                        if dl.state
                                                                            == DownloadState::Completed
                                                                            && ui
                                                                                .button("Open")
                                                                                .clicked()
                                                                        {
                                                                            open_file_default(
                                                                                std::path::Path::new(&dl.file_path),
                                                                            );
                                                                        }
                                                                    },
                                                                );
                                                            });
                                                            if dl.state
                                                                == DownloadState::InProgress
                                                            {
                                                                ui.add(
                                                                    egui::ProgressBar::new(
                                                                        dl.progress(),
                                                                    )
                                                                    .show_percentage(),
                                                                );
                                                            }
                                                            ui.label(
                                                                RichText::new(dl.status_text())
                                                                    .size(11.5)
                                                                    .color(secondary_text(dark)),
                                                            );
                                                        });
                                                    ui.add_space(6.0);
                                                }
                                            });
                                    }
                                }
                                BrowserToolbarPopup::More => {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        if menu_row(ui, IconKind::Plus, "New Tab (Ctrl+T)") {
                                            close_popup = true;
                                            app.open_browser_new_tab("");
                                        }
                                        if menu_row(ui, IconKind::Tab, "Tab Strip (Ctrl+Shift+B)") {
                                            close_popup = true;
                                            app.browser_tab_bar_pinned =
                                                !app.browser_tab_bar_pinned;
                                        }
                                        ui.separator();
                                        let zoom = active_tab
                                            .as_ref()
                                            .map(|t| t.zoom_factor)
                                            .unwrap_or(1.0);
                                        ui.horizontal(|ui| {
                                            ui.set_height(30.0);
                                            ui.add_space(6.0);
                                            ui.label(RichText::new("Zoom").size(13.0));
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x = 2.0;
                                                    if icon_button_sized(
                                                        ui,
                                                        IconKind::Plus,
                                                        true,
                                                        None,
                                                        "Zoom In (Ctrl++)",
                                                        26.0,
                                                    )
                                                    .clicked()
                                                    {
                                                        app.webview.set_zoom_active(zoom + 0.1);
                                                    }
                                                    if ui
                                                        .add_sized(
                                                            Vec2::new(44.0, 26.0),
                                                            egui::Button::new(
                                                                RichText::new(format!(
                                                                    "{:.0}%",
                                                                    zoom * 100.0
                                                                ))
                                                                .size(12.0),
                                                            ),
                                                        )
                                                        .on_hover_text("Reset Zoom (Ctrl+0)")
                                                        .clicked()
                                                    {
                                                        app.webview.set_zoom_active(1.0);
                                                    }
                                                    if icon_button_sized(
                                                        ui,
                                                        IconKind::Minus,
                                                        true,
                                                        None,
                                                        "Zoom Out (Ctrl+-)",
                                                        26.0,
                                                    )
                                                    .clicked()
                                                    {
                                                        app.webview.set_zoom_active(zoom - 0.1);
                                                    }
                                                },
                                            );
                                        });
                                        ui.separator();
                                        if menu_row(
                                            ui,
                                            IconKind::Search,
                                            "Find in Page (Ctrl+F)",
                                        ) {
                                            close_popup = true;
                                            app.browser_find_open = true;
                                            app.focus_browser_find = true;
                                        }
                                        if menu_row(ui, IconKind::Copy, "Copy Current URL") {
                                            if let Some(t) = &active_tab {
                                                ctx.copy_text(t.url.clone());
                                            }
                                            close_popup = true;
                                        }
                                        let is_bookmarked = active_tab
                                            .as_ref()
                                            .map(|t| app.is_url_bookmarked(&t.url))
                                            .unwrap_or(false);
                                        if menu_row(
                                            ui,
                                            if is_bookmarked {
                                                IconKind::BookmarkFilled
                                            } else {
                                                IconKind::Bookmark
                                            },
                                            if is_bookmarked {
                                                "Edit Bookmark (Ctrl+D)"
                                            } else {
                                                "Bookmark Page (Ctrl+D)"
                                            },
                                        ) {
                                            app.open_or_toggle_bookmark_popup();
                                        }
                                        if menu_row(
                                            ui,
                                            IconKind::ExternalLink,
                                            "Open in Default Browser",
                                        ) {
                                            if let Some(t) = &active_tab {
                                                open_in_default_browser(&t.url);
                                            }
                                            close_popup = true;
                                        }
                                        if menu_row(
                                            ui,
                                            IconKind::Sort,
                                            if app.is_fullscreen {
                                                "Exit Fullscreen (F11)"
                                            } else {
                                                "Enter Fullscreen (F11)"
                                            },
                                        ) {
                                            close_popup = true;
                                            app.toggle_fullscreen();
                                        }
                                        ui.separator();
                                        if menu_row(
                                            ui,
                                            IconKind::DevTools,
                                            "Developer Tools (F12)",
                                        ) {
                                            close_popup = true;
                                            app.webview.open_devtools_active();
                                        }
                                        if menu_row(
                                            ui,
                                            IconKind::Puzzle,
                                            "Browser Extensions",
                                        ) {
                                            close_popup = true;
                                            app.extension_dialog_error.clear();
                                            app.extension_dialog_message.clear();
                                            app.extensions_dialog_open = true;
                                        }
                                        if menu_row(
                                            ui,
                                            IconKind::Warning,
                                            "Crash Logs & Diagnostics",
                                        ) {
                                            close_popup = true;
                                            app.refresh_diagnostics();
                                            app.scroll_to_crash_logs = true;
                                            app.active_page = ActivePage::Settings;
                                        }
                                        if menu_row(
                                            ui,
                                            IconKind::Settings,
                                            "Settings (Ctrl+,)",
                                        ) {
                                            close_popup = true;
                                            app.refresh_diagnostics();
                                            app.scroll_to_crash_logs = false;
                                            app.scroll_to_privacy = false;
                                            app.active_page = ActivePage::Settings;
                                        }
                                    });
                                }
                            }
                        });
                },
            );

            // Reveal at the exact stationary physical coordinates once the immediate viewport has
            // created its hidden HWND and painted Frame 0.
            if !app.browser_popup_revealed {
                if reveal_popup_window(
                    app.parent_hwnd,
                    title_str,
                    rel_x,
                    rel_y,
                    size.x,
                    size.y,
                    ctx.pixels_per_point(),
                ) {
                    app.browser_popup_revealed = true;
                } else {
                    ctx.request_repaint();
                }
            }

            // Outside click on main chrome (excluding the toggle buttons so their `.clicked()` toggles cleanly!)
            let outside_main_click = ctx.input(|i| i.pointer.any_pressed()) && !over_any_toggle;
            if close_popup || outside_main_click {
                app.close_browser_popup();
                if close_popup {
                    app.focus_parent_window();
                }
            }
        }
    }

    // Permission Prompt OS Popup (does not hide WebView2!)
    if let (Some((kind, uri)), Some(vr)) = (app.webview.pending_permission_info(), inner_rect) {
        let size = Vec2::new(360.0, 128.0);
        let rel_x = (vr.width() * 0.5 - size.x * 0.5).max(8.0);
        let rel_y = top_y + 8.0;
        let pos = Pos2::new(vr.left() + rel_x, vr.top() + rel_y);
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("sd_popup_permission"),
            ViewportBuilder::default()
                .with_title("StreamDockPopup_Permission")
                .with_visible(false)
                .with_decorations(false)
                .with_resizable(false)
                .with_always_on_top()
                .with_taskbar(false)
                .with_position(pos)
                .with_inner_size(size),
            |pctx, _| {
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::NONE
                            .fill(card_fill(dark))
                            .stroke(Stroke::new(1.0_f32, accent_color(dark)))
                            .inner_margin(egui::Margin::same(14)),
                    )
                    .show(pctx, |ui| {
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            draw_icon(ui.painter(), ir, IconKind::Lock, accent_color(dark));
                            ui.label(
                                RichText::new(format!("Site wants access to: {kind}")).strong(),
                            );
                        });
                        ui.add_space(4.0);
                        ui.label(RichText::new(&uri).size(12.0).color(secondary_text(dark)));
                        ui.add_space(12.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Allow").color(Color32::WHITE))
                                        .fill(primary_fill(dark)),
                                )
                                .clicked()
                            {
                                app.webview.resolve_permission(true);
                            }
                            if ui.button("Deny").clicked() {
                                app.webview.resolve_permission(false);
                            }
                        });
                    });
            },
        );
        if !reveal_popup_window(
            app.parent_hwnd,
            "StreamDockPopup_Permission",
            rel_x,
            rel_y,
            size.x,
            size.y,
            ctx.pixels_per_point(),
        ) {
            ctx.request_repaint();
        }
    }

    // Floating top-center Exit Fullscreen pill (`StreamDockPopup_Fullscreen`) when in fullscreen:
    // Visible for 3.5s on entry AND whenever the pointer approaches the top edge (`<= 48px`)
    // so users always have a clear click exit even when WebView2 covers 100% of the screen.
    if app.is_fullscreen {
        if let Some(vr) = inner_rect {
            let ppp = ctx.pixels_per_point();
            let top_band_px = if app.fullscreen_pill_revealed { 58.0 } else { 44.0 };
            let hover_top_edge = app
                .parent_hwnd
                .map(|hwnd| unsafe {
                    let mut origin = POINT { x: 0, y: 0 };
                    let _ = ClientToScreen(hwnd, &mut origin);
                    let mut cursor = POINT { x: 0, y: 0 };
                    if GetCursorPos(&mut cursor).is_ok() {
                        cursor.x >= origin.x
                            && cursor.x <= origin.x + (vr.width() * ppp).round() as i32
                            && cursor.y >= origin.y
                            && cursor.y <= origin.y + (top_band_px * ppp).round() as i32
                    } else {
                        false
                    }
                })
                .unwrap_or(false);

            let initial_banner = app
                .fullscreen_entered_at
                .map(|t| t.elapsed().as_secs_f32() < 3.5)
                .unwrap_or(false);

            if hover_top_edge || initial_banner {
                let pill_w = 244.0_f32;
                let pill_h = 36.0_f32;
                let rel_x = (vr.width() * 0.5 - pill_w * 0.5).max(8.0);
                let rel_y = 10.0_f32;
                let pos = Pos2::new(vr.left() + rel_x, vr.top() + rel_y);
                let mut exit_fs = false;

                ctx.show_viewport_immediate(
                    ViewportId::from_hash_of("sd_popup_fullscreen_exit"),
                    ViewportBuilder::default()
                        .with_title("StreamDockPopup_Fullscreen")
                        .with_visible(false)
                        .with_decorations(false)
                        .with_resizable(false)
                        .with_always_on_top()
                        .with_taskbar(false)
                        .with_position(pos)
                        .with_inner_size(Vec2::new(pill_w, pill_h)),
                    |pctx, _| {
                        if pctx.input(|i| {
                            i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::F11)
                        }) {
                            exit_fs = true;
                        }
                        egui::CentralPanel::default()
                            .frame(
                                egui::Frame::NONE
                                    .fill(card_fill(dark))
                                    .stroke(Stroke::new(1.0_f32, accent_color(dark)))
                                    .inner_margin(egui::Margin::symmetric(10, 4)),
                            )
                            .show(pctx, |ui| {
                                ui.horizontal_centered(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                                    ui.label(
                                        RichText::new("Fullscreen")
                                            .size(12.0)
                                            .color(secondary_text(dark)),
                                    );
                                    let btn = ui.add_sized(
                                        Vec2::new(150.0, 26.0),
                                        egui::Button::new(
                                            RichText::new("Exit Fullscreen (F11)")
                                                .size(12.0)
                                                .color(Color32::WHITE),
                                        )
                                        .fill(primary_fill(dark))
                                        .corner_radius(CornerRadius::same(6)),
                                    );
                                    if btn
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        exit_fs = true;
                                    }
                                });
                            });
                    },
                );

                if !app.fullscreen_pill_revealed {
                    if reveal_popup_window(
                        app.parent_hwnd,
                        "StreamDockPopup_Fullscreen",
                        rel_x,
                        rel_y,
                        pill_w,
                        pill_h,
                        ppp,
                    ) {
                        app.fullscreen_pill_revealed = true;
                    } else {
                        ctx.request_repaint();
                    }
                }

                if exit_fs {
                    app.set_fullscreen(false);
                }
            } else {
                app.fullscreen_pill_revealed = false;
            }
        }
    }

    // Native Error / Crash Recovery Screen
    if let Some(tab) = &active_tab {
        if tab.error_state != BrowserErrorState::None {
            ui.add_space(68.0);
            ui.vertical_centered(|ui| {
                egui::Frame::NONE
                    .fill(card_fill(dark))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(215, 75, 75)))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(28))
                    .show(ui, |ui| {
                        ui.set_max_width(510.0);
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                            draw_icon(ui.painter(), ir, IconKind::Warning, danger_text());
                            ui.label(
                                RichText::new(tab.error_state.title())
                                    .size(20.0)
                                    .strong()
                                    .color(danger_text()),
                            );
                        });
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(tab.error_state.description())
                                .color(secondary_text(dark)),
                        );
                        if let Some(details) = &tab.error_details {
                            ui.add_space(8.0);
                            egui::Frame::NONE
                                .fill(toolbar_fill(dark))
                                .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    let safe_details = if streamer_mode {
                                        redact_sensitive_paths(details)
                                    } else {
                                        details.clone()
                                    };
                                    ui.monospace(safe_details);
                                });
                        }
                        ui.add_space(16.0);
                        ui.horizontal_wrapped(|ui| {
                            if icon_pill_button(
                                ui,
                                IconKind::Reload,
                                "Try Again",
                                Some(primary_fill(dark)),
                                Some(Color32::WHITE),
                                Some(primary_fill(dark)),
                            )
                            .clicked()
                            {
                                app.webview.retry_active_tab();
                            }
                            if icon_pill_button(ui, IconKind::Home, "Return Home", None, None, None)
                                .clicked()
                            {
                                app.active_page = ActivePage::Home;
                            }
                            if icon_pill_button(
                                ui,
                                IconKind::ExternalLink,
                                "Open in Browser",
                                None,
                                None,
                                None,
                            )
                            .clicked()
                            {
                                open_in_default_browser(&tab.url);
                            }
                            if icon_pill_button(
                                ui,
                                IconKind::Copy,
                                "Copy Diagnostics",
                                None,
                                None,
                                None,
                            )
                            .clicked()
                            {
                                let info = format!(
                                    "URL: {}\nError: {}\nDetails: {}",
                                    tab.url,
                                    tab.error_state.title(),
                                    tab.error_details.as_deref().unwrap_or("")
                                );
                                ctx.copy_text(info);
                            }
                            if icon_pill_button(
                                ui,
                                IconKind::Warning,
                                "Crash Logs",
                                None,
                                Some(danger_text()),
                                None,
                            )
                            .clicked()
                            {
                                app.refresh_diagnostics();
                                app.scroll_to_crash_logs = true;
                                app.active_page = ActivePage::Settings;
                            }
                        });
                    });
            });
        }
    }

    if let Some(target) = launch_target {
        app.launch_app(target);
    }
    if let Some((ext, anchor_rect, open_in_tab)) = pending_ext_action {
        app.open_extension_action(&ctx, &ext, anchor_rect, open_in_tab);
    }

    top_y
}

pub fn render_extension_loading_screen(
    ui: &mut egui::Ui,
    stage: &str,
    dark: bool,
    width: f32,
    height: f32,
) {
    egui::Frame::NONE
        .fill(toolbar_fill(dark))
        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_size(Vec2::new(width, height));
            ui.vertical_centered(|ui| {
                ui.add_space((height * 0.20).max(16.0));
                let (sr, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                let t = ui.ctx().input(|i| i.time) as f32;
                let center = sr.center();
                let r = 14.0_f32;
                ui.painter().circle_stroke(
                    center,
                    r,
                    Stroke::new(2.5_f32, card_stroke(dark)),
                );
                let a0 = t * 6.5;
                let sweep = std::f32::consts::TAU * 0.65;
                let arc_stroke = Stroke::new(2.8_f32, accent_color(dark));
                let pts: Vec<Pos2> = (0..=18)
                    .map(|k| {
                        let a = a0 + (k as f32 / 18.0) * sweep;
                        Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r)
                    })
                    .collect();
                for seg in pts.windows(2) {
                    ui.painter().line_segment([seg[0], seg[1]], arc_stroke);
                }
                ui.ctx().request_repaint();

                ui.add_space(12.0);
                ui.label(RichText::new("Adding Extension...").size(14.5).strong());
                ui.add_space(4.0);
                ui.label(
                    RichText::new(if stage.trim().is_empty() {
                        "Preparing extension package..."
                    } else {
                        stage
                    })
                    .size(12.0)
                    .color(secondary_text(dark)),
                );
            });
        });
}

pub fn render_expanded_ext_description(
    ui: &mut egui::Ui,
    description: &str,
    dark: bool,
    bg_fill: Color32,
) {
    egui::Frame::NONE
        .fill(bg_fill)
        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(
                egui::Label::new(
                    RichText::new(description.trim())
                        .size(12.0)
                        .color(ui.visuals().text_color().gamma_multiply(0.92)),
                )
                .wrap(),
            );
        });
}

pub fn paint_small_ext_icon(
    ui: &mut egui::Ui,
    name: &str,
    tex: Option<egui::TextureHandle>,
    dark: bool,
    size: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if let Some(t) = tex {
        ui.painter().image(
            t.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(4), accent_color(dark).gamma_multiply(0.25));
        let letter = name.chars().next().unwrap_or('E').to_uppercase().to_string();
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            letter,
            egui::FontId::proportional(size * 0.56),
            accent_color(dark),
        );
    }
}

fn toolbar_extension_icon_button(
    ui: &mut egui::Ui,
    ext: &BrowserExtensionModel,
    tex: Option<egui::TextureHandle>,
    dark: bool,
    size: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect(
                rect,
                CornerRadius::same(7),
                ui.visuals().widgets.hovered.bg_fill,
                ui.visuals().widgets.hovered.bg_stroke,
                egui::StrokeKind::Inside,
            );
        }
        let inner = rect.shrink(5.0);
        if let Some(t) = tex {
            ui.painter().image(
                t.id(),
                inner,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            ui.painter().rect_filled(
                inner,
                CornerRadius::same(4),
                accent_color(dark).gamma_multiply(0.28),
            );
            let ch = ext.name.chars().next().unwrap_or('E').to_uppercase().to_string();
            ui.painter().text(
                inner.center(),
                egui::Align2::CENTER_CENTER,
                ch,
                egui::FontId::proportional(11.5),
                accent_color(dark),
            );
        }
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{} — Click to open (Ctrl+Click for Tab)", ext.name))
}

fn measure_toolbar_pill_width(ui: &egui::Ui, label: &str, height: f32) -> f32 {
    let font = egui::FontId::proportional(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, Color32::WHITE);
    (height * 0.5 + 14.0 + 6.0 + galley.size().x + 10.0).ceil()
}

fn toolbar_pill_button(
    ui: &mut egui::Ui,
    kind: IconKind,
    label: &str,
    height: f32,
    fill_override: Option<Color32>,
    text_override: Option<Color32>,
    stroke_override: Option<Color32>,
) -> egui::Response {
    let font = egui::FontId::proportional(13.0);
    let fg = text_override.unwrap_or_else(|| ui.visuals().text_color());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, fg);
    let desired_w = (height * 0.5 + 14.0 + 6.0 + galley.size().x + 10.0).ceil();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(desired_w, height), Sense::click());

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

        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + height * 0.5, rect.center().y),
            Vec2::splat((height * 0.50).clamp(11.0, 15.0)),
        );
        draw_icon(ui.painter(), icon_rect, kind, fg);
        ui.painter().galley(
            Pos2::new(icon_rect.right() + 6.0, rect.center().y - galley.size().y * 0.5),
            galley,
            fg,
        );
    }

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn measure_inline_shields_width(ui: &egui::Ui, badge_text: &str) -> f32 {
    let font = egui::FontId::proportional(11.5);
    let galley = ui
        .painter()
        .layout_no_wrap(badge_text.to_string(), font, Color32::WHITE);
    (8.0 + 13.0 + 4.0 + galley.size().x + 8.0).ceil().max(40.0)
}

fn draw_inline_shields_button(
    ui: &mut egui::Ui,
    w: f32,
    h: f32,
    dark: bool,
    shields_up: bool,
    shields_open: bool,
    blocked_count: usize,
    badge_text: &str,
) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    paint_inline_shields_button_at(
        ui,
        rect,
        dark,
        shields_up,
        shields_open,
        blocked_count,
        badge_text,
    )
}

fn paint_inline_shields_button_at(
    ui: &mut egui::Ui,
    rect: Rect,
    dark: bool,
    shields_up: bool,
    shields_open: bool,
    blocked_count: usize,
    badge_text: &str,
) -> egui::Response {
    let resp = ui.interact(rect, egui::Id::new("browser_inline_shields_btn"), Sense::click());
    let hovered = resp.hovered();
    let brave_orange = Color32::from_rgb(251, 84, 43);

    let (bg, fg, stroke) = if shields_up {
        let alpha = if shields_open {
            52
        } else if hovered {
            42
        } else {
            28
        };
        (
            Color32::from_rgba_unmultiplied(251, 84, 43, alpha),
            if dark {
                Color32::from_rgb(255, 138, 98)
            } else {
                Color32::from_rgb(208, 60, 22)
            },
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(251, 84, 43, 155)),
        )
    } else {
        (
            if hovered || shields_open {
                ui.visuals().widgets.hovered.bg_fill
            } else {
                Color32::from_rgba_unmultiplied(128, 136, 150, 24)
            },
            secondary_text(dark),
            if shields_open {
                Stroke::new(1.0_f32, accent_color(dark))
            } else {
                Stroke::new(1.0_f32, card_stroke(dark))
            },
        )
    };

    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect(rect, CornerRadius::same(6), bg, stroke, egui::StrokeKind::Inside);
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 13.0, rect.center().y),
            Vec2::splat(13.0),
        );
        draw_icon(
            ui.painter(),
            icon_rect,
            IconKind::Shield,
            if shields_up { brave_orange } else { fg },
        );
        ui.painter().text(
            Pos2::new(icon_rect.right() + 4.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            badge_text,
            egui::FontId::proportional(11.5),
            fg,
        );
    }

    let tip = if shields_up {
        format!("StreamDock Shields UP ({blocked_count} blocked) — Click to configure")
    } else {
        "StreamDock Shields DOWN for this site — Click to enable".to_string()
    };
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tip)
}

fn menu_row(ui: &mut egui::Ui, icon: IconKind, label: &str) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(6),
                ui.visuals().widgets.hovered.bg_fill,
            );
        }
        let icon_rect =
            Rect::from_center_size(Pos2::new(rect.left() + 14.0, rect.center().y), Vec2::splat(13.0));
        draw_icon(ui.painter(), icon_rect, icon, ui.visuals().text_color());
        ui.painter().text(
            Pos2::new(icon_rect.right() + 9.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.0),
            ui.visuals().text_color(),
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = chars[..max_chars.saturating_sub(1)].iter().collect();
        out.push('…');
        out
    }
}

/// Disables DWM open transitions and positions & reveals a newly painted popup HWND directly at its
/// stationary physical screen coordinates so it never flashes or slides from CW_USEDEFAULT.
fn reveal_popup_window(
    parent_hwnd: Option<HWND>,
    target_title: &str,
    rel_x: f32,
    rel_y: f32,
    w: f32,
    h: f32,
    ppp: f32,
) -> bool {
    let Some(parent) = parent_hwnd else {
        return false;
    };
    struct Search<'a> {
        title: &'a str,
        found: Option<HWND>,
    }
    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut Search<'_>);
        let mut buf = [0u16; 128];
        let len = GetWindowTextW(hwnd, &mut buf);
        if len > 0 {
            let t = String::from_utf16_lossy(&buf[..len as usize]);
            if t == state.title {
                state.found = Some(hwnd);
                return BOOL(0);
            }
        }
        BOOL(1)
    }

    let mut state = Search {
        title: target_title,
        found: None,
    };
    unsafe {
        let _ = EnumThreadWindows(
            GetCurrentThreadId(),
            Some(enum_cb),
            LPARAM(&mut state as *mut _ as isize),
        );
        if let Some(popup_hwnd) = state.found {
            let disable_transitions = TRUE;
            let _ = DwmSetWindowAttribute(
                popup_hwnd,
                DWMWA_TRANSITIONS_FORCEDISABLED,
                &disable_transitions as *const BOOL as *const _,
                std::mem::size_of::<BOOL>() as u32,
            );
            let mut origin = POINT { x: 0, y: 0 };
            let _ = ClientToScreen(parent, &mut origin);
            let px = origin.x + (rel_x * ppp).round() as i32;
            let py = origin.y + (rel_y * ppp).round() as i32;
            let pw = (w * ppp).round() as i32;
            let ph = (h * ppp).round() as i32;
            let _ = SetWindowPos(
                popup_hwnd,
                HWND_TOPMOST,
                px,
                py,
                pw,
                ph,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            return true;
        }
    }
    false
}

fn detect_egui_browser_shortcut(ctx: &egui::Context) -> Option<BrowserShortcut> {
    ctx.input(|i| {
        let ctrl = i.modifiers.ctrl;
        let shift = i.modifiers.shift;
        let alt = i.modifiers.alt;

        // Never treat AltGr (Ctrl+Alt together) as a browser shortcut
        if ctrl && alt {
            return None;
        }

        // Escape
        if i.key_pressed(egui::Key::Escape) {
            return Some(BrowserShortcut::StopOrDismiss);
        }

        // Tab management
        if ctrl && !shift && !alt && i.key_pressed(egui::Key::T) {
            return Some(BrowserShortcut::NewTab);
        }
        if ctrl && shift && !alt && i.key_pressed(egui::Key::T) {
            return Some(BrowserShortcut::ReopenClosedTab);
        }
        if ctrl
            && !shift
            && !alt
            && (i.key_pressed(egui::Key::W) || i.key_pressed(egui::Key::F4))
        {
            return Some(BrowserShortcut::CloseTab);
        }
        if ctrl
            && shift
            && !alt
            && (i.key_pressed(egui::Key::D) || i.key_pressed(egui::Key::K))
        {
            return Some(BrowserShortcut::DuplicateTab);
        }
        if ctrl
            && !shift
            && !alt
            && (i.key_pressed(egui::Key::Tab) || i.key_pressed(egui::Key::PageDown))
        {
            return Some(BrowserShortcut::NextTab);
        }
        if ctrl
            && shift
            && !alt
            && (i.key_pressed(egui::Key::Tab) || i.key_pressed(egui::Key::PageUp))
        {
            return Some(BrowserShortcut::PrevTab);
        }
        if ctrl && !shift && !alt {
            let num_keys = [
                egui::Key::Num1,
                egui::Key::Num2,
                egui::Key::Num3,
                egui::Key::Num4,
                egui::Key::Num5,
                egui::Key::Num6,
                egui::Key::Num7,
                egui::Key::Num8,
            ];
            for (idx, k) in num_keys.iter().enumerate() {
                if i.key_pressed(*k) {
                    return Some(BrowserShortcut::SelectTabIndex(idx));
                }
            }
            if i.key_pressed(egui::Key::Num9) {
                return Some(BrowserShortcut::SelectLastTab);
            }
        }
        if ctrl && shift && !alt && i.key_pressed(egui::Key::B) {
            return Some(BrowserShortcut::ToggleTabStrip);
        }

        // Navigation & Reload
        if alt && !ctrl && !shift && i.key_pressed(egui::Key::ArrowLeft) {
            return Some(BrowserShortcut::Back);
        }
        if alt && !ctrl && !shift && i.key_pressed(egui::Key::ArrowRight) {
            return Some(BrowserShortcut::Forward);
        }
        if alt && !ctrl && !shift && i.key_pressed(egui::Key::Home) {
            return Some(BrowserShortcut::HomeUrl);
        }
        if ((ctrl || shift) && !alt && i.key_pressed(egui::Key::F5))
            || (ctrl && shift && !alt && i.key_pressed(egui::Key::R))
        {
            return Some(BrowserShortcut::HardReload);
        }
        if (!ctrl && !shift && !alt && i.key_pressed(egui::Key::F5))
            || (ctrl && !shift && !alt && i.key_pressed(egui::Key::R))
        {
            return Some(BrowserShortcut::Reload);
        }

        // Address bar & App switcher
        if (ctrl && !shift && !alt && i.key_pressed(egui::Key::L))
            || (alt && !ctrl && !shift && i.key_pressed(egui::Key::D))
            || (!ctrl && !shift && !alt && i.key_pressed(egui::Key::F6))
        {
            return Some(BrowserShortcut::FocusAddressBar);
        }
        if ctrl
            && !shift
            && !alt
            && (i.key_pressed(egui::Key::K) || i.key_pressed(egui::Key::E))
        {
            return Some(BrowserShortcut::FocusAppSwitcher);
        }

        // Find in Page
        if ctrl && !shift && !alt && i.key_pressed(egui::Key::F) {
            return Some(BrowserShortcut::Find);
        }
        if (!ctrl && shift && !alt && i.key_pressed(egui::Key::F3))
            || (ctrl && shift && !alt && i.key_pressed(egui::Key::G))
        {
            return Some(BrowserShortcut::FindPrev);
        }
        if (!ctrl && !shift && !alt && i.key_pressed(egui::Key::F3))
            || (ctrl && !shift && !alt && i.key_pressed(egui::Key::G))
        {
            return Some(BrowserShortcut::FindNext);
        }

        // Fullscreen, Menus, Privacy & Tools
        if !ctrl && !shift && !alt && i.key_pressed(egui::Key::F11) {
            return Some(BrowserShortcut::ToggleFullscreen);
        }
        if ctrl && !shift && !alt && i.key_pressed(egui::Key::J) {
            return Some(BrowserShortcut::ToggleDownloads);
        }
        if ctrl
            && shift
            && !alt
            && (i.key_pressed(egui::Key::E) || i.key_pressed(egui::Key::X))
        {
            return Some(BrowserShortcut::ToggleExtensions);
        }
        if (alt
            && !ctrl
            && !shift
            && (i.key_pressed(egui::Key::E) || i.key_pressed(egui::Key::F)))
            || (!ctrl && !shift && !alt && i.key_pressed(egui::Key::F10))
        {
            return Some(BrowserShortcut::ToggleMoreMenu);
        }
        if ctrl && shift && !alt && i.key_pressed(egui::Key::M) {
            return Some(BrowserShortcut::ToggleStreamerMode);
        }
        if ctrl && shift && !alt && i.key_pressed(egui::Key::H) {
            return Some(BrowserShortcut::GoHomeWorkspace);
        }
        if ctrl && !shift && !alt && i.key_pressed(egui::Key::Comma) {
            return Some(BrowserShortcut::OpenSettings);
        }
        if ctrl && shift && !alt && i.key_pressed(egui::Key::Delete) {
            return Some(BrowserShortcut::OpenClearData);
        }
        if (!ctrl && !shift && !alt && i.key_pressed(egui::Key::F12))
            || (ctrl
                && shift
                && !alt
                && (i.key_pressed(egui::Key::I)
                    || i.key_pressed(egui::Key::J)
                    || i.key_pressed(egui::Key::C)))
        {
            return Some(BrowserShortcut::OpenDevTools);
        }
        if ctrl && !shift && !alt && i.key_pressed(egui::Key::U) {
            return Some(BrowserShortcut::ViewPageSource);
        }
        if ctrl && !shift && !alt && i.key_pressed(egui::Key::P) {
            return Some(BrowserShortcut::PrintPage);
        }
        if ctrl && !shift && !alt && i.key_pressed(egui::Key::D) {
            return Some(BrowserShortcut::BookmarkPage);
        }

        None
    })
}
