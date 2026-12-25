use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use crate::adblock::filter_list_cache_path;
use crate::app::{ActivePage, ConfirmAction, SettingsTab, StreamDockApp};
use crate::crash_log::{streamdock_base_dir, CrashLogService};
use crate::models::{format_bytes, resolve_safe_maps_url, CrashSeverity};
use crate::services::open_folder_in_explorer;
use crate::theme::{
    accent_color, card_fill, card_hover_fill, card_stroke, danger_text, parse_hex_color,
    primary_fill, secondary_text, toolbar_fill,
};
use crate::ui_icons::{draw_icon, icon_button, icon_button_sized, icon_pill_button, IconKind};

fn settings_tab_title(tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::General => "General & Home",
        SettingsTab::Browser => "Browser & Extensions",
        SettingsTab::Privacy => "Privacy & OBS",
        SettingsTab::Shields => "Ad & Tracker Shields",
        SettingsTab::Bookmarks => "Bookmarks",
        SettingsTab::Diagnostics => "Developer & Crash Logs",
        SettingsTab::About => "About & Shortcuts",
    }
}

fn settings_nav_row(
    ui: &mut egui::Ui,
    icon: IconKind,
    label: &str,
    badge: Option<(&str, Color32)>,
    selected: bool,
    dark: bool,
) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let ac = accent_color(dark);
        let bg = if selected {
            Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 36)
        } else if hovered {
            card_hover_fill(dark)
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if selected {
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 145))
        } else {
            Stroke::NONE
        };
        ui.painter()
            .rect(rect, CornerRadius::same(7), bg, stroke, egui::StrokeKind::Inside);

        let icon_col = if selected {
            ac
        } else {
            secondary_text(dark)
        };
        let ir = Rect::from_center_size(Pos2::new(rect.left() + 18.0, rect.center().y), Vec2::splat(14.0));
        draw_icon(ui.painter(), ir, icon, icon_col);

        let fg = if selected {
            ui.visuals().strong_text_color()
        } else {
            ui.visuals().text_color()
        };
        ui.painter().text(
            Pos2::new(ir.right() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.0),
            fg,
        );

        if let Some((btxt, bcol)) = badge {
            let font = egui::FontId::proportional(10.5);
            let galley = ui.painter().layout_no_wrap(btxt.to_string(), font, bcol);
            let bw = (galley.size().x + 12.0).max(22.0);
            let brect = Rect::from_center_size(
                Pos2::new(rect.right() - bw * 0.5 - 8.0, rect.center().y),
                Vec2::new(bw, 18.0),
            );
            ui.painter().rect_filled(
                brect,
                CornerRadius::same(9),
                Color32::from_rgba_unmultiplied(bcol.r(), bcol.g(), bcol.b(), 32),
            );
            ui.painter().galley(
                Pos2::new(brect.center().x - galley.size().x * 0.5, brect.center().y - galley.size().y * 0.5),
                galley,
                bcol,
            );
        }
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn format_filter_updated_at(ts: Option<&str>) -> String {
    match ts.and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()) {
        Some(dt) => dt
            .with_timezone(&chrono::Local)
            .format("Updated %Y-%m-%d %H:%M")
            .to_string(),
        None => "Not downloaded yet".to_string(),
    }
}

pub fn render_settings(app: &mut StreamDockApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let dark = app.is_dark;
    let mut changed = false;

    if app.scroll_to_crash_logs {
        app.settings_tab = SettingsTab::Diagnostics;
        app.scroll_to_crash_logs = false;
    } else if app.scroll_to_privacy {
        app.settings_tab = SettingsTab::Privacy;
        app.scroll_to_privacy = false;
    }

    if !app.any_modal_or_overlay_open() {
        let (go_home, toggle_sm, open_ext) = ctx.input(|i| {
            let ctrl = i.modifiers.ctrl && !i.modifiers.alt;
            (
                i.key_pressed(egui::Key::Escape)
                    || (ctrl && i.modifiers.shift && i.key_pressed(egui::Key::H))
                    || (i.modifiers.alt && !i.modifiers.ctrl && i.key_pressed(egui::Key::ArrowLeft)),
                ctrl && i.modifiers.shift && i.key_pressed(egui::Key::M),
                ctrl && i.modifiers.shift && (i.key_pressed(egui::Key::E) || i.key_pressed(egui::Key::X)),
            )
        });
        if go_home {
            app.active_page = ActivePage::Home;
        } else if toggle_sm {
            app.settings.global_streamer_mode = !app.settings.global_streamer_mode;
            changed = true;
        } else if open_ext {
            app.extension_dialog_error.clear();
            app.extension_dialog_message.clear();
            app.extensions_dialog_open = true;
        }
    }

    let (crashes, errors, _) = CrashLogService::shared().counts();
    let alert_count = crashes + errors;

    // Top Header
    egui::Frame::NONE
        .fill(toolbar_fill(dark))
        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
        .inner_margin(egui::Margin::symmetric(20, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if icon_pill_button(ui, IconKind::Back, "Back", None, None, None).clicked() {
                    app.active_page = ActivePage::Home;
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Settings").size(19.0).strong());
                ui.label(
                    RichText::new(format!("•   {}", settings_tab_title(app.settings_tab)))
                        .size(14.0)
                        .color(secondary_text(dark)),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let jump_label = if alert_count > 0 {
                        format!("Crash Logs ({alert_count})")
                    } else {
                        "Crash Logs".to_string()
                    };
                    if icon_pill_button(
                        ui,
                        IconKind::Warning,
                        &jump_label,
                        None,
                        if alert_count > 0 { Some(danger_text()) } else { None },
                        if alert_count > 0 {
                            Some(Color32::from_rgb(215, 70, 70))
                        } else {
                            None
                        },
                    )
                    .clicked()
                    {
                        app.refresh_diagnostics();
                        app.settings_tab = SettingsTab::Diagnostics;
                    }
                });
            });
        });

    let avail_rect = ui.available_rect_before_wrap();
    let sidebar_w = 224.0_f32.min((avail_rect.width() * 0.28).max(185.0));

    ui.allocate_ui_with_layout(
        avail_rect.size(),
        Layout::left_to_right(Align::Min),
        |ui| {
            // Left Sidebar Navigation (fixed height, easy 1-click categories)
            egui::Frame::NONE
                .fill(toolbar_fill(dark))
                .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                .inner_margin(egui::Margin::symmetric(12, 16))
                .show(ui, |ui| {
                    ui.set_width(sidebar_w - 24.0);
                    ui.set_min_height((avail_rect.height() - 32.0).max(200.0));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        if settings_nav_row(
                            ui,
                            IconKind::Settings,
                            "General & Home",
                            None,
                            app.settings_tab == SettingsTab::General,
                            dark,
                        ) {
                            app.settings_tab = SettingsTab::General;
                        }
                        if settings_nav_row(
                            ui,
                            IconKind::Tab,
                            "Browser & Hardware",
                            None,
                            app.settings_tab == SettingsTab::Browser,
                            dark,
                        ) {
                            app.settings_tab = SettingsTab::Browser;
                        }
                        if settings_nav_row(
                            ui,
                            IconKind::Lock,
                            "Privacy & OBS",
                            if app.settings.global_streamer_mode {
                                Some(("ON", Color32::from_rgb(55, 185, 118)))
                            } else {
                                None
                            },
                            app.settings_tab == SettingsTab::Privacy,
                            dark,
                        ) {
                            app.settings_tab = SettingsTab::Privacy;
                        }
                        if settings_nav_row(
                            ui,
                            IconKind::Shield,
                            "Ad & Tracker Shields",
                            if !app.settings.shields_enabled || app.settings.shields_level == "Off" {
                                Some(("OFF", secondary_text(dark)))
                            } else {
                                None
                            },
                            app.settings_tab == SettingsTab::Shields,
                            dark,
                        ) {
                            app.settings_tab = SettingsTab::Shields;
                        }
                        let bm_badge = format!("{}", app.bookmarks.len());
                        if settings_nav_row(
                            ui,
                            IconKind::Bookmark,
                            "Bookmarks",
                            if !app.bookmarks.is_empty() {
                                Some((bm_badge.as_str(), accent_color(dark)))
                            } else {
                                None
                            },
                            app.settings_tab == SettingsTab::Bookmarks,
                            dark,
                        ) {
                            app.settings_tab = SettingsTab::Bookmarks;
                        }
                        let diag_badge = format!("{alert_count}");
                        if settings_nav_row(
                            ui,
                            IconKind::Warning,
                            "Developer & Crash Logs",
                            if alert_count > 0 {
                                Some((diag_badge.as_str(), danger_text()))
                            } else {
                                None
                            },
                            app.settings_tab == SettingsTab::Diagnostics,
                            dark,
                        ) {
                            app.refresh_diagnostics();
                            app.settings_tab = SettingsTab::Diagnostics;
                        }
                        if settings_nav_row(
                            ui,
                            IconKind::Waffle,
                            "About & Shortcuts",
                            None,
                            app.settings_tab == SettingsTab::About,
                            dark,
                        ) {
                            app.settings_tab = SettingsTab::About;
                        }

                        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "StreamDock v{}",
                                    env!("CARGO_PKG_VERSION")
                                ))
                                .size(11.0)
                                .color(secondary_text(dark)),
                            );
                            if app.dynamic_filter_rule_count > 0 {
                                ui.label(
                                    RichText::new(format!(
                                        "{} dynamic ad rules active",
                                        app.dynamic_filter_rule_count
                                    ))
                                    .size(11.0)
                                    .color(secondary_text(dark)),
                                );
                            }
                        });
                    });
                });

            // Right Content Scroll Pane (top_down layout inside remaining width so cards stack vertically)
            let right_w = (avail_rect.width() - sidebar_w).max(240.0);
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, avail_rect.height()),
                Layout::top_down(Align::LEFT),
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("settings_content_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            egui::Frame::NONE
                                .inner_margin(egui::Margin::symmetric(28, 22))
                                .show(ui, |ui| {
                                    let content_w = ui.available_width().min(900.0);
                                    ui.set_width(content_w);

                                    match app.settings_tab {
                                        SettingsTab::General => {
                                            if render_tab_general(app, ui, dark) {
                                                changed = true;
                                            }
                                        }
                                        SettingsTab::Browser => {
                                            if render_tab_browser(app, ui, &ctx, dark) {
                                                changed = true;
                                            }
                                        }
                                        SettingsTab::Privacy => {
                                            if render_tab_privacy(app, ui, dark) {
                                                changed = true;
                                            }
                                        }
                                        SettingsTab::Shields => {
                                            if render_tab_shields(app, ui, dark) {
                                                changed = true;
                                            }
                                        }
                                        SettingsTab::Bookmarks => {
                                            render_tab_bookmarks(app, ui, &ctx, dark);
                                        }
                                        SettingsTab::Diagnostics => {
                                            if render_tab_diagnostics(app, ui, &ctx, dark) {
                                                changed = true;
                                            }
                                        }
                                        SettingsTab::About => {
                                            if render_tab_about(app, ui, &ctx, dark) {
                                                changed = true;
                                            }
                                        }
                                    }
                                });
                        });
                },
            );
        },
    );

    if changed {
        app.save_settings(&ctx);
    }
}

fn render_tab_general(app: &mut StreamDockApp, ui: &mut egui::Ui, dark: bool) -> bool {
    let mut changed = false;

    // 1. Appearance
    section_heading(ui, IconKind::Settings, "Appearance", dark);
                    setting_card(ui, dark, |ui| {
                        let row_w = ui.available_width();
                        ui.allocate_ui_with_layout(
                            Vec2::new(row_w, 38.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new("App Theme").strong());
                                    ui.label(
                                        RichText::new("Match Windows system theme or force Light/Dark.")
                                            .size(12.0)
                                            .color(secondary_text(dark)),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(160.0, 26.0),
                                        Layout::centered_and_justified(egui::Direction::LeftToRight),
                                        |ui| {
                                            egui::ComboBox::from_id_salt("theme_combo")
                                                .selected_text(&app.settings.theme)
                                                .width(160.0)
                                                .show_ui(ui, |ui| {
                                                    for opt in ["System", "Dark", "Light"] {
                                                        if ui
                                                            .selectable_value(
                                                                &mut app.settings.theme,
                                                                opt.to_string(),
                                                                opt,
                                                            )
                                                            .changed()
                                                        {
                                                            changed = true;
                                                        }
                                                    }
                                                });
                                        },
                                    );
                                });
                            },
                        );
                    });

                    ui.add_space(20.0);

                    // 2. Home Workspace
                    section_heading(ui, IconKind::Home, "Home Workspace", dark);
                    setting_card(ui, dark, |ui| {
                        if ui
                            .checkbox(&mut app.settings.show_search_bar, "Show sticky search bar on Home")
                            .changed()
                        {
                            changed = true;
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui
                                .checkbox(&mut app.settings.show_recently_used, "Show Recently Used carousel")
                                .changed()
                            {
                                changed = true;
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                egui::ComboBox::from_id_salt("recent_limit_combo")
                                    .selected_text(format!("Max: {}", app.settings.recently_used_limit))
                                    .width(96.0)
                                    .show_ui(ui, |ui| {
                                        for n in [3, 5, 10] {
                                            if ui
                                                .selectable_value(
                                                    &mut app.settings.recently_used_limit,
                                                    n,
                                                    format!("{n}"),
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                            });
                        });
                        ui.separator();
                        if ui
                            .checkbox(&mut app.settings.show_pinned_apps, "Show Pinned Apps section")
                            .changed()
                        {
                            changed = true;
                        }
                        ui.separator();
                        if ui
                            .checkbox(&mut app.settings.show_app_names, "Show application labels on cards")
                            .changed()
                        {
                            changed = true;
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label("Card Size:");
                            egui::ComboBox::from_id_salt("card_size_combo")
                                .selected_text(&app.settings.card_size)
                                .width(120.0)
                                .show_ui(ui, |ui| {
                                    for sz in ["Small", "Medium", "Large"] {
                                        if ui
                                            .selectable_value(
                                                &mut app.settings.card_size,
                                                sz.to_string(),
                                                sz,
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_pill_button(
                                    ui,
                                    IconKind::Refresh,
                                    "Reset Home Layout",
                                    None,
                                    None,
                                    None,
                                )
                                .clicked()
                                {
                                    app.confirm_action = Some(ConfirmAction::ResetHomeLayout);
                                }
                            });
                        });
                    });

    ui.add_space(20.0);
    render_storage_section(app, ui, dark);
    changed
}

fn render_tab_browser(
    app: &mut StreamDockApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    dark: bool,
) -> bool {
    let mut changed = false;

    // 3. Browser
    section_heading(ui, IconKind::Tab, "Browser & Performance", dark);
                    setting_card(ui, dark, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Address Bar Search Engine:");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                egui::ComboBox::from_id_salt("search_engine_combo")
                                    .selected_text(&app.settings.search_engine)
                                    .width(160.0)
                                    .show_ui(ui, |ui| {
                                        for eng in ["Google", "Brave", "DuckDuckGo", "Bing"] {
                                            if ui
                                                .selectable_value(
                                                    &mut app.settings.search_engine,
                                                    eng.to_string(),
                                                    eng,
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                            });
                        });
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label("Default Zoom Level:");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                egui::ComboBox::from_id_salt("zoom_combo")
                                    .selected_text(format!("{:.0}%", app.settings.default_zoom_level * 100.0))
                                    .width(160.0)
                                    .show_ui(ui, |ui| {
                                        for z in [0.75, 1.0, 1.25, 1.5, 1.75, 2.0] {
                                            if ui
                                                .selectable_value(
                                                    &mut app.settings.default_zoom_level,
                                                    z,
                                                    format!("{:.0}%", z * 100.0),
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                            });
                        });
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui
                                .checkbox(
                                    &mut app.settings.hardware_acceleration,
                                    "Use hardware acceleration when available",
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            if app.settings.hardware_acceleration != app.startup_hardware_acceleration
                            {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("Restart Now")
                                                    .color(Color32::WHITE)
                                                    .strong(),
                                            )
                                            .fill(accent_color(dark))
                                            .min_size(Vec2::new(98.0, 26.0)),
                                        )
                                        .clicked()
                                    {
                                        app.save_settings(&ctx);
                                        if let Ok(exe) = std::env::current_exe() {
                                            let _ = std::process::Command::new(exe).spawn();
                                        }
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                    ui.label(
                                        RichText::new("Restart required to apply")
                                            .size(11.5)
                                            .color(Color32::from_rgb(240, 175, 65)),
                                    );
                                });
                            }
                        });
                        ui.label(
                            RichText::new(
                                "Uses GPU acceleration for smoother video and page rendering. Disable if you hit GPU driver crashes, black video, or capture issues (restart required).",
                            )
                            .size(12.0)
                            .color(secondary_text(dark)),
                        );
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label("Browser Extensions:");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_pill_button(
                                    ui,
                                    IconKind::Waffle,
                                    "Manage Extensions...",
                                    None,
                                    None,
                                    None,
                                )
                                .clicked()
                                {
                                    app.extension_dialog_error.clear();
                                    app.extension_dialog_message.clear();
                                    app.extensions_dialog_open = true;
                                }
                                if icon_pill_button(
                                    ui,
                                    IconKind::Plus,
                                    "Add .crx / .zip...",
                                    None,
                                    None,
                                    None,
                                )
                                .clicked()
                                {
                                    app.install_extension_from_archive_picker();
                                }
                                if icon_pill_button(
                                    ui,
                                    IconKind::Folder,
                                    "Add Unpacked Folder...",
                                    None,
                                    None,
                                    None,
                                )
                                .clicked()
                                {
                                    app.install_extension_from_folder_picker();
                                }
                            });
                        });
                        if !app.extensions.is_empty() {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} extension(s) installed  •  {} enabled  •  {} pinned",
                                    app.extensions.len(),
                                    app.extensions.iter().filter(|e| e.is_enabled).count(),
                                    app.extensions.iter().filter(|e| e.is_pinned).count()
                                ))
                                .size(12.0)
                                .color(secondary_text(dark)),
                            );
                        }
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add(
                                    egui::Button::new("Clear Browser Cache")
                                        .min_size(Vec2::new(0.0, 30.0)),
                                )
                                .clicked()
                            {
                                app.confirm_action = Some(ConfirmAction::ClearBrowserCache);
                            }
                            if ui
                                .add(
                                    egui::Button::new("Clear Cookies & Site Data")
                                        .min_size(Vec2::new(0.0, 30.0)),
                                )
                                .clicked()
                            {
                                app.confirm_action = Some(ConfirmAction::ClearCookies);
                            }
                            if icon_pill_button(
                                ui,
                                IconKind::Trash,
                                "Reset Browser Profiles",
                                None,
                                Some(danger_text()),
                                None,
                            )
                            .clicked()
                            {
                                app.confirm_action = Some(ConfirmAction::ResetProfiles);
                            }
                        });
                    });
    changed
}

fn render_tab_privacy(app: &mut StreamDockApp, ui: &mut egui::Ui, dark: bool) -> bool {
    let mut changed = false;

    // 3b. Anti-Doxing & Privacy (Streamer Mode)
    section_heading(ui, IconKind::Lock, "Privacy, Streamer Mode & OBS", dark);
                    setting_card(ui, dark, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .checkbox(
                                    &mut app.settings.global_streamer_mode,
                                    "Global Streamer Mode — enforce anti-doxing restrictions across all apps & profiles",
                                )
                                .changed()
                            {
                                changed = true;
                                if app.settings.global_streamer_mode {
                                    app.trigger_obs_tip_toast();
                                } else {
                                    app.obs_toast_message.clear();
                                    app.obs_toast_expires_at = None;
                                }
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_pill_button(
                                    ui,
                                    IconKind::Settings,
                                    "Manage Profiles & Proxies...",
                                    None,
                                    None,
                                    None,
                                )
                                .clicked()
                                {
                                    let target_id = app
                                        .profiles
                                        .iter()
                                        .find(|p| p.is_default)
                                        .or_else(|| app.profiles.first())
                                        .map(|p| p.id.clone());
                                    app.profile_dialog.is_open = true;
                                    if let Some(pid) = target_id {
                                        app.load_profile_into_dialog(&pid);
                                    }
                                }
                            });
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Blocks Geolocation, Notifications, Clipboard Reads, Autofill/Password saving & non-proxied WebRTC UDP; uses isolated per-profile storage, hides URLs by default (click the Eye icon in the bar to peek without disabling Streamer Mode), and shields map apps (Google Maps, Apple Maps, Waze, Mappls, HERE WeGo, OsmAnd).",
                            )
                            .size(12.0)
                            .color(secondary_text(dark)),
                        );
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui
                                .checkbox(
                                    &mut app.settings.show_obs_streamer_toast,
                                    "Show OBS capture tip toast & toolbar buttons (Main Menu and in-app)",
                                )
                                .changed()
                            {
                                changed = true;
                                if app.settings.show_obs_streamer_toast {
                                    if app.settings.global_streamer_mode {
                                        app.trigger_obs_tip_toast();
                                    }
                                } else {
                                    app.obs_toast_message.clear();
                                    app.obs_toast_expires_at = None;
                                    app.obs_help_dialog_open = false;
                                }
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_pill_button(
                                    ui,
                                    IconKind::ObsCapture,
                                    "OBS Capture Setup...",
                                    None,
                                    None,
                                    None,
                                )
                                .clicked()
                                {
                                    app.obs_help_dialog_open = true;
                                }
                            });
                        });
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label("Map Services Default Location:")
                                .on_hover_text("Applies safe landing coordinates & geo-shielding to Google Maps, Apple Maps, Waze, Mappls, HERE WeGo, and OsmAnd");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let mode_label = if app.settings.maps_location_mode == "Custom" {
                                    "Custom Coordinates"
                                } else {
                                    "World View"
                                };
                                egui::ComboBox::from_id_salt("maps_location_mode_combo")
                                    .selected_text(mode_label)
                                    .width(160.0)
                                    .show_ui(ui, |ui| {
                                        if ui
                                            .selectable_value(
                                                &mut app.settings.maps_location_mode,
                                                "WorldView".to_string(),
                                                "World View",
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                        if ui
                                            .selectable_value(
                                                &mut app.settings.maps_location_mode,
                                                "Custom".to_string(),
                                                "Custom Coordinates",
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    });
                            });
                        });
                        if app.settings.maps_location_mode == "Custom" {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label("Custom (lat,lng,zoom):");
                                if ui
                                    .add_sized(
                                        Vec2::new(220.0, 24.0),
                                        egui::TextEdit::singleline(&mut app.settings.maps_custom_coords)
                                            .hint_text("e.g. 20.0,0.0,2"),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                let preview = resolve_safe_maps_url(
                                    &app.settings.maps_location_mode,
                                    &app.settings.maps_custom_coords,
                                );
                                ui.label(
                                    RichText::new(format!("-> {preview}"))
                                        .size(11.5)
                                        .color(secondary_text(dark)),
                                );
                            });
                        }
                    });
    changed
}

fn render_tab_shields(app: &mut StreamDockApp, ui: &mut egui::Ui, dark: bool) -> bool {
    let mut changed = false;

    // 3c. StreamDock Shields (Brave-Style Ad & Tracker Blocker)
    section_heading(ui, IconKind::Shield, "StreamDock Shields (Ad & Tracker Blocker)", dark);
                    setting_card(ui, dark, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .checkbox(
                                    &mut app.settings.shields_enabled,
                                    "Enable Brave-style network ad & tracker blocking across all apps",
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                egui::ComboBox::from_id_salt("shields_level_combo")
                                    .selected_text(&app.settings.shields_level)
                                    .width(140.0)
                                    .show_ui(ui, |ui| {
                                        for opt in ["Standard", "Aggressive", "Off"] {
                                            if ui
                                                .selectable_value(
                                                    &mut app.settings.shields_level,
                                                    opt.to_string(),
                                                    opt,
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                            });
                        });
                        ui.separator();
                        if ui
                            .checkbox(
                                &mut app.settings.shields_cosmetic_filtering,
                                "Cosmetic Element Hiding & YouTube Ad Cleaner (collapses ad banners & skips promos)",
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        if ui
                            .checkbox(
                                &mut app.settings.shields_strip_tracking_params,
                                "Strip tracking URL parameters (utm_*, fbclid, gclid, msclkid, igshid)",
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        if ui
                            .checkbox(
                                &mut app.settings.shields_block_annoyances,
                                "Block cookie-consent & floating promo scripts",
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label("Allowlisted Sites (Shields Down):")
                                .on_hover_text("Comma-separated hostnames where Shields stay paused");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add_sized(
                                        Vec2::new(340.0, 24.0),
                                        egui::TextEdit::singleline(
                                            &mut app.settings.shields_allowlisted_hosts,
                                        )
                                        .hint_text("e.g. example.com, mysite.org"),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Custom Blocked Domains:")
                                .on_hover_text("Extra hostnames or domains to block unconditionally");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add_sized(
                                        Vec2::new(340.0, 24.0),
                                        egui::TextEdit::singleline(
                                            &mut app.settings.shields_custom_block_hosts,
                                        )
                                        .hint_text("e.g. ads.example.com, tracker.net"),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                        });
                    });

    ui.add_space(18.0);
    section_heading(ui, IconKind::Download, "Filter Lists & Auto-Updates", dark);
    setting_card(ui, dark, |ui| {
        ui.horizontal(|ui| {
            if ui
                .checkbox(
                    &mut app.settings.shields_auto_update_lists,
                    "Automatically update community blocklists",
                )
                .changed()
            {
                changed = true;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(
                        !app.is_updating_filters,
                        egui::Button::new(
                            RichText::new(if app.is_updating_filters {
                                "Updating..."
                            } else {
                                "Check for Updates"
                            })
                            .color(Color32::WHITE)
                            .strong(),
                        )
                        .fill(accent_color(dark))
                        .min_size(Vec2::new(136.0, 26.0)),
                    )
                    .clicked()
                {
                    app.start_filter_list_update(true);
                }

                let interval_label = match app.settings.shields_update_interval_hours {
                    72 => "Every 3 days",
                    168 => "Weekly",
                    _ => "Daily (24h)",
                };
                ui.allocate_ui_with_layout(
                    Vec2::new(130.0, 26.0),
                    Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        egui::ComboBox::from_id_salt("shields_update_interval_combo")
                            .width(130.0)
                            .selected_text(interval_label)
                            .show_ui(ui, |ui| {
                                for (hrs, lbl) in [
                                    (24, "Daily (24h)"),
                                    (72, "Every 3 days"),
                                    (168, "Weekly"),
                                ] {
                                    if ui
                                        .selectable_value(
                                            &mut app.settings.shields_update_interval_hours,
                                            hrs,
                                            lbl,
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            });
                    },
                );
            });
        });

        ui.add_space(4.0);
        let status_summary = if !app.filter_update_status.trim().is_empty() {
            app.filter_update_status.clone()
        } else {
            format!(
                "{} dynamic domain rule(s) loaded + built-in tracker & YouTube protections",
                app.dynamic_filter_rule_count
            )
        };
        ui.label(
            RichText::new(status_summary)
                .size(12.0)
                .color(if app.is_updating_filters {
                    accent_color(dark)
                } else {
                    secondary_text(dark)
                }),
        );

        ui.add_space(6.0);
        ui.separator();

        let lists = app.filter_lists.clone();
        let row_w = ui.available_width();
        for list in lists {
            ui.allocate_ui_with_layout(
                Vec2::new(row_w, 40.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    let mut enabled = list.is_enabled;
                    if ui.checkbox(&mut enabled, "").changed() {
                        app.toggle_filter_list(&list.id, enabled);
                    }
                    let left_w = (row_w - 320.0).max(160.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(left_w, 36.0),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.add(egui::Label::new(RichText::new(&list.name).strong()).truncate());
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&list.url)
                                        .size(11.0)
                                        .color(secondary_text(dark)),
                                )
                                .truncate(),
                            );
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !list.is_builtin
                            && icon_button_sized(
                                ui,
                                IconKind::Trash,
                                true,
                                None,
                                "Remove Custom Filter List",
                                26.0,
                            )
                            .clicked()
                        {
                            app.remove_custom_filter_list(&list.id);
                        }
                        let meta_text = if !list.last_error.trim().is_empty() {
                            format!("Error: {}", list.last_error)
                        } else if filter_list_cache_path(&list.id).exists() || list.rule_count > 0 {
                            format!(
                                "{} rules  •  {}",
                                list.rule_count,
                                format_filter_updated_at(list.last_updated.as_deref())
                            )
                        } else {
                            "Pending download".to_string()
                        };
                        ui.label(
                            RichText::new(meta_text)
                                .size(11.5)
                                .color(if !list.last_error.trim().is_empty() {
                                    danger_text()
                                } else {
                                    secondary_text(dark)
                                }),
                        );
                    });
                },
            );
            ui.separator();
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let add_row_w = ui.available_width();
            let name_w = 170.0_f32;
            let btn_w = 118.0_f32;
            let url_w = (add_row_w - name_w - btn_w - 16.0).clamp(180.0, 480.0);
            ui.add_sized(
                Vec2::new(name_w, 26.0),
                egui::TextEdit::singleline(&mut app.new_filter_list_name)
                    .hint_text("List name (optional)..."),
            );
            let url_edit = ui.add_sized(
                Vec2::new(url_w, 26.0),
                egui::TextEdit::singleline(&mut app.new_filter_list_url)
                    .hint_text("Add custom filter list URL (hosts / domains / EasyList .txt)..."),
            );
            let enter_add =
                url_edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let can_add = !app.new_filter_list_url.trim().is_empty();
            if (ui
                .add_enabled(
                    can_add,
                    egui::Button::new("+ Add List").min_size(Vec2::new(btn_w, 26.0)),
                )
                .clicked()
                || enter_add)
                && can_add
            {
                let n = app.new_filter_list_name.clone();
                let u = app.new_filter_list_url.clone();
                app.add_custom_filter_list(&n, &u);
            }
        });
    });

    changed
}

fn render_tab_bookmarks(
    app: &mut StreamDockApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    dark: bool,
) {
                    // 3d. Bookmarks (shown only here in Settings — never on Home menu)
                    section_heading(
                        ui,
                        IconKind::Bookmark,
                        &format!("Bookmarks ({})", app.bookmarks.len()),
                        dark,
                    );
                    setting_card(ui, dark, |ui| {
                        // Folder filter pills + create folder row
                        ui.horizontal(|ui| {
                            let row_w = ui.available_width();
                            let right_w = 236.0;
                            ui.allocate_ui_with_layout(
                                Vec2::new((row_w - right_w - 8.0).max(200.0), 26.0),
                                Layout::left_to_right(Align::Center).with_main_wrap(true),
                                |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                                    let all_selected = app.bookmark_folder_filter.is_none();
                                    let all_btn = egui::Button::new(
                                        RichText::new(format!("All ({})", app.bookmarks.len()))
                                            .size(12.0)
                                            .color(if all_selected {
                                                Color32::WHITE
                                            } else {
                                                ui.visuals().text_color()
                                            }),
                                    )
                                    .fill(if all_selected {
                                        accent_color(dark)
                                    } else {
                                        toolbar_fill(dark)
                                    })
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if all_selected {
                                            accent_color(dark)
                                        } else {
                                            card_stroke(dark)
                                        },
                                    ))
                                    .corner_radius(CornerRadius::same(6))
                                    .min_size(Vec2::new(0.0, 26.0));
                                    if ui.add(all_btn).clicked() {
                                        app.bookmark_folder_filter = None;
                                    }

                                    let folders = app.bookmark_folders.clone();
                                    for folder in folders {
                                        let count = app
                                            .bookmarks
                                            .iter()
                                            .filter(|b| b.folder_name.eq_ignore_ascii_case(&folder))
                                            .count();
                                        let selected = app
                                            .bookmark_folder_filter
                                            .as_deref()
                                            .map(|f| f.eq_ignore_ascii_case(&folder))
                                            .unwrap_or(false);
                                        let f_btn = egui::Button::new(
                                            RichText::new(format!("{folder} ({count})"))
                                                .size(12.0)
                                                .color(if selected {
                                                    Color32::WHITE
                                                } else {
                                                    ui.visuals().text_color()
                                                }),
                                        )
                                        .fill(if selected {
                                            accent_color(dark)
                                        } else {
                                            toolbar_fill(dark)
                                        })
                                        .stroke(Stroke::new(
                                            1.0_f32,
                                            if selected {
                                                accent_color(dark)
                                            } else {
                                                card_stroke(dark)
                                            },
                                        ))
                                        .corner_radius(CornerRadius::same(6))
                                        .min_size(Vec2::new(0.0, 26.0));
                                        if ui.add(f_btn).clicked() {
                                            app.bookmark_folder_filter = Some(folder.clone());
                                            app.bookmark_new_folder_target = folder.clone();
                                        }
                                        if !folder.eq_ignore_ascii_case("General")
                                            && ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new("×")
                                                            .size(12.0)
                                                            .color(secondary_text(dark)),
                                                    )
                                                    .fill(Color32::TRANSPARENT)
                                                    .stroke(Stroke::NONE)
                                                    .min_size(Vec2::new(18.0, 26.0)),
                                                )
                                                .on_hover_text(
                                                    "Delete folder (moves bookmarks to General)",
                                                )
                                                .clicked()
                                        {
                                            app.delete_bookmark_folder(&folder);
                                        }
                                    }
                                },
                            );

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let can_create = !app.bookmark_new_folder.trim().is_empty();
                                let btn = ui.add_enabled(
                                    can_create,
                                    egui::Button::new("+ Folder").min_size(Vec2::new(76.0, 26.0)),
                                );
                                let nf_edit = ui.add_sized(
                                    Vec2::new(146.0, 26.0),
                                    egui::TextEdit::singleline(&mut app.bookmark_new_folder)
                                        .hint_text("New folder..."),
                                );
                                let enter_nf = nf_edit.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if (btn.clicked() || enter_nf) && can_create {
                                    let raw = app.bookmark_new_folder.clone();
                                    if let Some(created) = app.create_bookmark_folder(&raw) {
                                        app.bookmark_folder_filter = Some(created.clone());
                                        app.bookmark_new_folder_target = created;
                                        app.bookmark_new_folder.clear();
                                    }
                                }
                            });
                        });

                        ui.add_space(6.0);

                        // Quick add row with Folder assignment
                        ui.horizontal(|ui| {
                            let row_w = ui.available_width();
                            let title_w = 170.0_f32;
                            let combo_w = 128.0_f32;
                            let add_w = 118.0_f32;
                            let url_w = (row_w - title_w - combo_w - add_w - 24.0).clamp(180.0, 420.0);
                            ui.add_sized(
                                Vec2::new(title_w, 26.0),
                                egui::TextEdit::singleline(&mut app.bookmark_new_title)
                                    .hint_text("Title (optional)..."),
                            );
                            let url_edit = ui.add_sized(
                                Vec2::new(url_w, 26.0),
                                egui::TextEdit::singleline(&mut app.bookmark_new_url)
                                    .hint_text("https://example.com"),
                            );
                            ui.allocate_ui_with_layout(
                                Vec2::new(combo_w, 26.0),
                                Layout::centered_and_justified(egui::Direction::LeftToRight),
                                |ui| {
                                    egui::ComboBox::from_id_salt("settings_bm_new_folder")
                                        .width(combo_w)
                                        .selected_text(app.bookmark_new_folder_target.as_str())
                                        .show_ui(ui, |ui| {
                                            for folder in &app.bookmark_folders {
                                                ui.selectable_value(
                                                    &mut app.bookmark_new_folder_target,
                                                    folder.clone(),
                                                    folder,
                                                );
                                            }
                                        });
                                },
                            );
                            let enter_add = url_edit.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if (ui
                                .add_enabled(
                                    !app.bookmark_new_url.trim().is_empty(),
                                    egui::Button::new("+ Add Bookmark")
                                        .min_size(Vec2::new(add_w, 26.0)),
                                )
                                .clicked()
                                || enter_add)
                                && !app.bookmark_new_url.trim().is_empty()
                            {
                                let t = app.bookmark_new_title.clone();
                                let u = app.bookmark_new_url.clone();
                                let f = app.bookmark_new_folder_target.clone();
                                app.add_manual_bookmark(&t, &u, &f);
                            }
                        });

                        ui.add_space(6.0);

                        // Filter + Sort controls
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                Vec2::new(220.0, 26.0),
                                egui::TextEdit::singleline(&mut app.bookmark_search_query)
                                    .hint_text("Filter bookmarks..."),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let sort_label = match app.bookmark_sort_mode.as_str() {
                                    "Alphabetical" => "Alphabetical (A-Z)",
                                    "Folder" => "By Folder",
                                    _ => "Newest First",
                                };
                                ui.allocate_ui_with_layout(
                                    Vec2::new(148.0, 26.0),
                                    Layout::centered_and_justified(egui::Direction::LeftToRight),
                                    |ui| {
                                        egui::ComboBox::from_id_salt("settings_bm_sort")
                                            .width(148.0)
                                            .selected_text(sort_label)
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(
                                                    &mut app.bookmark_sort_mode,
                                                    "Newest".to_string(),
                                                    "Newest First",
                                                );
                                                ui.selectable_value(
                                                    &mut app.bookmark_sort_mode,
                                                    "Alphabetical".to_string(),
                                                    "Alphabetical (A-Z)",
                                                );
                                                ui.selectable_value(
                                                    &mut app.bookmark_sort_mode,
                                                    "Folder".to_string(),
                                                    "By Folder",
                                                );
                                            });
                                    },
                                );
                                ui.label(
                                    RichText::new("Sort:")
                                        .size(12.0)
                                        .color(secondary_text(dark)),
                                );
                            });
                        });

                        ui.add_space(6.0);
                        ui.separator();

                        let q = app.bookmark_search_query.trim().to_ascii_lowercase();
                        let active_folder = app.bookmark_folder_filter.clone();
                        let mut filtered_bms: Vec<_> = app
                            .bookmarks
                            .iter()
                            .filter(|bm| {
                                let folder_ok = active_folder
                                    .as_deref()
                                    .map(|f| bm.folder_name.eq_ignore_ascii_case(f))
                                    .unwrap_or(true);
                                let query_ok = q.is_empty()
                                    || bm.title.to_ascii_lowercase().contains(&q)
                                    || bm.url.to_ascii_lowercase().contains(&q)
                                    || bm.folder_name.to_ascii_lowercase().contains(&q);
                                folder_ok && query_ok
                            })
                            .cloned()
                            .collect();

                        match app.bookmark_sort_mode.as_str() {
                            "Alphabetical" => {
                                filtered_bms.sort_by(|a, b| {
                                    a.title
                                        .to_ascii_lowercase()
                                        .cmp(&b.title.to_ascii_lowercase())
                                });
                            }
                            "Folder" => {
                                filtered_bms.sort_by(|a, b| {
                                    a.folder_name
                                        .to_ascii_lowercase()
                                        .cmp(&b.folder_name.to_ascii_lowercase())
                                        .then_with(|| {
                                            a.title
                                                .to_ascii_lowercase()
                                                .cmp(&b.title.to_ascii_lowercase())
                                        })
                                });
                            }
                            _ => {
                                // Already ordered newest-first from SQLite
                            }
                        }

                        if filtered_bms.is_empty() {
                            ui.label(
                                RichText::new(if app.bookmarks.is_empty() {
                                    "No bookmarks yet. Press Ctrl+D inside any app or add one above."
                                } else {
                                    "No bookmarks match your folder or search filter."
                                })
                                .size(12.0)
                                .color(secondary_text(dark)),
                            );
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("settings_bookmarks_scroll")
                                .max_height(240.0)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    let row_w = ui.available_width();
                                    let all_folders = app.bookmark_folders.clone();
                                    for bm in filtered_bms {
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(row_w, 40.0),
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                let text_w = (row_w - 270.0).max(160.0);
                                                ui.allocate_ui_with_layout(
                                                    Vec2::new(text_w, 36.0),
                                                    Layout::top_down(Align::LEFT),
                                                    |ui| {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(&bm.title).strong(),
                                                            )
                                                            .truncate(),
                                                        );
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(&bm.url)
                                                                    .size(11.5)
                                                                    .color(secondary_text(dark)),
                                                            )
                                                            .truncate(),
                                                        );
                                                    },
                                                );
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if icon_button_sized(
                                                            ui,
                                                            IconKind::Trash,
                                                            true,
                                                            None,
                                                            "Remove Bookmark",
                                                            26.0,
                                                        )
                                                        .clicked()
                                                        {
                                                            app.remove_bookmark(&bm.id);
                                                        }
                                                        if icon_button_sized(
                                                            ui,
                                                            IconKind::Copy,
                                                            true,
                                                            None,
                                                            "Copy URL",
                                                            26.0,
                                                        )
                                                        .clicked()
                                                        {
                                                            ctx.copy_text(bm.url.clone());
                                                            app.status_message =
                                                                "Copied bookmark URL.".to_string();
                                                        }
                                                        if ui
                                                            .add(
                                                                egui::Button::new("Open")
                                                                    .min_size(Vec2::new(58.0, 26.0)),
                                                            )
                                                            .clicked()
                                                        {
                                                            app.open_bookmark(&bm);
                                                        }
                                                        let mut chosen_folder =
                                                            bm.folder_name.clone();
                                                        ui.allocate_ui_with_layout(
                                                            Vec2::new(122.0, 26.0),
                                                            Layout::centered_and_justified(
                                                                egui::Direction::LeftToRight,
                                                            ),
                                                            |ui| {
                                                                egui::ComboBox::from_id_salt(
                                                                    format!("bm_folder_{}", bm.id),
                                                                )
                                                                .width(122.0)
                                                                .selected_text(
                                                                    chosen_folder.as_str(),
                                                                )
                                                                .show_ui(ui, |ui| {
                                                                    for folder in &all_folders {
                                                                        ui.selectable_value(
                                                                            &mut chosen_folder,
                                                                            folder.clone(),
                                                                            folder,
                                                                        );
                                                                    }
                                                                });
                                                            },
                                                        );
                                                        if chosen_folder != bm.folder_name {
                                                            app.update_bookmark_folder(
                                                                &bm.id,
                                                                &bm.title,
                                                                &chosen_folder,
                                                            );
                                                        }
                                                    },
                                                );
                                            },
                                        );
                                        ui.separator();
                                    }
                                });
                        }
                    });
}

fn render_storage_section(app: &mut StreamDockApp, ui: &mut egui::Ui, dark: bool) {
                    // 4. Storage & Backups (Responsive 4 equal-width metric cards)
                    section_heading(ui, IconKind::Folder, "Storage & Backups", dark);
                    ui.columns(4, |cols| {
                        metric_card(
                            &mut cols[0],
                            dark,
                            "Database",
                            &format_bytes(app.storage_sizes.database),
                        );
                        metric_card(
                            &mut cols[1],
                            dark,
                            "Image Cache",
                            &format_bytes(app.storage_sizes.image_cache),
                        );
                        metric_card(
                            &mut cols[2],
                            dark,
                            "Browser Profiles",
                            &format_bytes(app.storage_sizes.browser_profiles),
                        );
                        metric_card(
                            &mut cols[3],
                            dark,
                            "Logs & Crashes",
                            &format_bytes(app.storage_sizes.logs),
                        );
                    });
                    ui.add_space(8.0);
                    setting_card(ui, dark, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Total Local Storage: {}",
                                    format_bytes(app.storage_sizes.total)
                                ))
                                .strong(),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_pill_button(
                                    ui,
                                    IconKind::Download,
                                    "Restore Backup (.zip)",
                                    None,
                                    None,
                                    None,
                                )
                                .clicked()
                                {
                                    app.import_workspace();
                                }
                                if icon_pill_button(
                                    ui,
                                    IconKind::Copy,
                                    "Export Backup (.zip)",
                                    None,
                                    None,
                                    None,
                                )
                                .clicked()
                                {
                                    app.export_workspace();
                                }
                                if icon_pill_button(
                                    ui,
                                    IconKind::Download,
                                    "Import App (.streamdockapp)",
                                    None,
                                    None,
                                    None,
                                )
                                .clicked()
                                {
                                    app.import_app_from_picker();
                                }
                                if ui
                                    .add(
                                        egui::Button::new("Clean Up Storage")
                                            .min_size(Vec2::new(0.0, 30.0)),
                                    )
                                    .clicked()
                                {
                                    app.run_cleanup_storage();
                                }
                            });
                        });
                    });
}

fn render_tab_diagnostics(
    app: &mut StreamDockApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    dark: bool,
) -> bool {
    let mut changed = false;

                    // 5. Crash Logs & Error Diagnostics Section
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                        draw_icon(ui.painter(), ir, IconKind::Warning, danger_text());
                        ui.label(
                            RichText::new("Crash Logs & Error Diagnostics")
                                .size(18.0)
                                .strong(),
                        );
                        let (crashes, errors, warnings) = CrashLogService::shared().counts();
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            severity_pill(ui, dark, "Warnings", warnings, Color32::from_rgb(95, 160, 235));
                            severity_pill(ui, dark, "Errors", errors, Color32::from_rgb(240, 170, 60));
                            severity_pill(ui, dark, "Crashes", crashes, danger_text());
                        });
                    });

                    ui.add_space(6.0);
                    setting_card(ui, dark, |ui| {
                        if app.crash_logs.is_empty() {
                            ui.label(
                                RichText::new("All systems healthy — no crashes or errors recorded.")
                                    .color(Color32::from_rgb(90, 200, 125)),
                            );
                        } else {
                            let latest = &app.crash_logs[0];
                            ui.label(
                                RichText::new(format!(
                                    "{} total incident(s) recorded  •  Latest: {} ({})",
                                    app.crash_logs.len(),
                                    latest.short_time_text(),
                                    latest.source
                                ))
                                .color(secondary_text(dark)),
                            );
                        }

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            egui::Frame::NONE
                                .fill(toolbar_fill(dark))
                                .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                                .corner_radius(CornerRadius::same(7))
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (ir, _) =
                                            ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                        draw_icon(
                                            ui.painter(),
                                            ir,
                                            IconKind::Search,
                                            secondary_text(dark),
                                        );
                                        ui.add_sized(
                                            Vec2::new(280.0, 22.0),
                                            egui::TextEdit::singleline(&mut app.crash_search_query)
                                                .frame(false)
                                                .hint_text("Filter by source, message, or stack trace..."),
                                        );
                                    });
                                });
                            egui::ComboBox::from_id_salt("crash_filter_combo")
                                .selected_text(&app.crash_severity_filter)
                                .width(100.0)
                                .show_ui(ui, |ui| {
                                    for f in ["All", "Crash", "Error", "Warning"] {
                                        ui.selectable_value(
                                            &mut app.crash_severity_filter,
                                            f.to_string(),
                                            f,
                                        );
                                    }
                                });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add_enabled(
                                        !app.crash_logs.is_empty(),
                                        egui::Button::new(
                                            RichText::new("Clear").color(danger_text()),
                                        ),
                                    )
                                    .clicked()
                                {
                                    app.confirm_action = Some(ConfirmAction::ClearCrashLogs);
                                }
                                if ui.button("Export Report").clicked() {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .set_file_name(format!(
                                            "StreamDock_CrashReport_{}.txt",
                                            chrono::Local::now().format("%Y%m%d_%H%M%S")
                                        ))
                                        .add_filter("Text Report", &["txt"])
                                        .save_file()
                                    {
                                        match CrashLogService::shared().export_crash_report(&path) {
                                            Ok(()) => {
                                                app.status_message =
                                                    "Crash report exported.".to_string()
                                            }
                                            Err(e) => app.error_message = e,
                                        }
                                    }
                                }
                                if ui
                                    .add_enabled(
                                        !app.crash_logs.is_empty(),
                                        egui::Button::new("Copy All"),
                                    )
                                    .clicked()
                                {
                                    let mut all = String::new();
                                    for e in &app.crash_logs {
                                        all.push_str(&e.format_full_report());
                                        all.push_str("\n--------------------------------\n");
                                    }
                                    ctx.copy_text(all);
                                    app.status_message = "Copied all crash logs.".to_string();
                                }
                                if icon_button(ui, IconKind::Refresh, true, "Refresh Crash Logs")
                                    .clicked()
                                {
                                    app.refresh_diagnostics();
                                }
                            });
                        });

                        ui.add_space(10.0);

                        let q = app.crash_search_query.trim().to_lowercase();
                        let filtered: Vec<_> = app
                            .crash_logs
                            .iter()
                            .filter(|e| {
                                let sev_ok = match app.crash_severity_filter.as_str() {
                                    "Crash" => e.severity == CrashSeverity::Crash,
                                    "Error" => e.severity == CrashSeverity::Error,
                                    "Warning" => e.severity == CrashSeverity::Warning,
                                    _ => true,
                                };
                                let q_ok = q.is_empty()
                                    || e.source.to_lowercase().contains(&q)
                                    || e.message.to_lowercase().contains(&q)
                                    || e.exception_type
                                        .as_deref()
                                        .unwrap_or("")
                                        .to_lowercase()
                                        .contains(&q)
                                    || e.stack_trace
                                        .as_deref()
                                        .unwrap_or("")
                                        .to_lowercase()
                                        .contains(&q);
                                sev_ok && q_ok
                            })
                            .cloned()
                            .collect();

                        ui.columns(2, |cols| {
                            // Left: Incident list
                            egui::Frame::NONE
                                .fill(toolbar_fill(dark))
                                .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::same(8))
                                .show(&mut cols[0], |ui| {
                                    ui.set_min_height(276.0);
                                    egui::ScrollArea::vertical()
                                        .id_salt("crash_list_scroll")
                                        .max_height(280.0)
                                        .show(ui, |ui| {
                                            if filtered.is_empty() {
                                                ui.label(
                                                    RichText::new("No matching entries.")
                                                        .color(secondary_text(dark)),
                                                );
                                            }
                                            for entry in &filtered {
                                                let selected = app.selected_crash_id.as_deref()
                                                    == Some(entry.id.as_str());
                                                let sev_col = match entry.severity {
                                                    CrashSeverity::Crash => {
                                                        Color32::from_rgb(230, 72, 72)
                                                    }
                                                    CrashSeverity::Error => {
                                                        Color32::from_rgb(230, 155, 55)
                                                    }
                                                    CrashSeverity::Warning => {
                                                        Color32::from_rgb(95, 155, 235)
                                                    }
                                                };
                                                let resp = egui::Frame::NONE
                                                    .fill(if selected {
                                                        Color32::from_rgba_unmultiplied(0, 120, 212, 42)
                                                    } else {
                                                        Color32::TRANSPARENT
                                                    })
                                                    .stroke(if selected {
                                                        Stroke::new(1.0_f32, accent_color(dark))
                                                    } else {
                                                        Stroke::NONE
                                                    })
                                                    .corner_radius(CornerRadius::same(7))
                                                    .inner_margin(egui::Margin::same(8))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.label(
                                                                RichText::new(entry.severity.as_str())
                                                                    .size(10.5)
                                                                    .strong()
                                                                    .color(sev_col),
                                                            );
                                                            ui.label(RichText::new(&entry.source).strong());
                                                            ui.with_layout(
                                                                Layout::right_to_left(Align::Center),
                                                                |ui| {
                                                                    ui.label(
                                                                        RichText::new(
                                                                            entry.short_time_text(),
                                                                        )
                                                                        .size(10.5)
                                                                        .color(secondary_text(dark)),
                                                                    );
                                                                },
                                                            );
                                                        });
                                                        let preview: String =
                                                            entry.message.chars().take(90).collect();
                                                        ui.label(
                                                            RichText::new(preview)
                                                                .size(12.0)
                                                                .color(secondary_text(dark)),
                                                        );
                                                    });
                                                if resp
                                                    .response
                                                    .interact(Sense::click())
                                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                    .clicked()
                                                {
                                                    app.selected_crash_id = Some(entry.id.clone());
                                                }
                                            }
                                        });
                                });

                            // Right: Read-only Full Details Inspector (selectable & copyable)
                            egui::Frame::NONE
                                .fill(toolbar_fill(dark))
                                .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::same(10))
                                .show(&mut cols[1], |ui| {
                                    ui.set_min_height(276.0);
                                    let selected_entry = app
                                        .selected_crash_id
                                        .as_ref()
                                        .and_then(|id| filtered.iter().find(|e| &e.id == id))
                                        .or_else(|| filtered.first());

                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Full Diagnostic Details").strong());
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if let Some(entry) = selected_entry {
                                                if icon_pill_button(
                                                    ui,
                                                    IconKind::Copy,
                                                    "Copy Entry",
                                                    None,
                                                    None,
                                                    None,
                                                )
                                                .clicked()
                                                {
                                                    ctx.copy_text(entry.format_full_report());
                                                    app.status_message =
                                                        "Copied crash entry to clipboard."
                                                            .to_string();
                                                }
                                            }
                                        });
                                    });
                                    ui.separator();

                                    let report_txt = selected_entry
                                        .map(|e| e.format_full_report())
                                        .unwrap_or_else(|| {
                                            "Select an entry to inspect full stack trace and context."
                                                .to_string()
                                        });
                                    let mut readonly_slice = report_txt.as_str();
                                    egui::ScrollArea::both()
                                        .id_salt("crash_detail_scroll")
                                        .max_height(242.0)
                                        .show(ui, |ui| {
                                            ui.add(
                                                egui::TextEdit::multiline(&mut readonly_slice)
                                                    .font(egui::TextStyle::Monospace)
                                                    .desired_width(f32::INFINITY)
                                                    .frame(false),
                                            );
                                        });
                                });
                        });
                    });

                    ui.add_space(20.0);

                    // 6. Developer
                    section_heading(ui, IconKind::DevTools, "Developer", dark);
                    setting_card(ui, dark, |ui| {
                        if ui
                            .checkbox(
                                &mut app.settings.enable_debug_logging,
                                "Enable verbose debug logging (debug.log)",
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            let base = streamdock_base_dir();
                            if ui.button("Open Database Folder").clicked() {
                                open_folder_in_explorer(&app.db.db_dir());
                            }
                            if ui.button("Open Logs Folder").clicked() {
                                open_folder_in_explorer(&base);
                            }
                            if ui.button("Open Cache Folder").clicked() {
                                open_folder_in_explorer(&base.join("Cache"));
                            }
                            if ui.button("Open Profiles Folder").clicked() {
                                open_folder_in_explorer(&base.join("Profiles"));
                            }
                            if icon_pill_button(
                                ui,
                                IconKind::Download,
                                "Export Full Logs...",
                                None,
                                None,
                                None,
                            )
                            .clicked()
                            {
                                if let Some(path) = rfd::FileDialog::new()
                                    .set_file_name(format!(
                                        "StreamDock_Logs_{}.txt",
                                        chrono::Local::now().format("%Y%m%d_%H%M%S")
                                    ))
                                    .add_filter("Log File", &["txt"])
                                    .save_file()
                                {
                                    match CrashLogService::shared().export_full_logs(&path) {
                                        Ok(()) => {
                                            app.status_message =
                                                "Full diagnostic logs exported.".to_string()
                                        }
                                        Err(e) => app.error_message = e,
                                    }
                                }
                            }
                        });
                    });

    changed
}

fn render_tab_about(
    app: &mut StreamDockApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    dark: bool,
) -> bool {
    let mut changed = false;

    // 1. About (placed first so users see it before updates & shortcuts)
    section_heading(ui, IconKind::Waffle, "About", dark);
    setting_card(ui, dark, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("StreamDock").size(16.0).strong());
            ui.add_space(6.0);
            let badge_bg = if dark {
                Color32::from_rgb(36, 44, 58)
            } else {
                Color32::from_rgb(232, 238, 248)
            };
            egui::Frame::NONE
                .fill(badge_bg)
                .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(8, 2))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!(
                            "v{} ({})",
                            env!("CARGO_PKG_VERSION"),
                            std::env::consts::ARCH
                        ))
                        .size(11.5)
                        .strong(),
                    );
                });
            if app.settings.updater_include_beta {
                egui::Frame::NONE
                    .fill(Color32::from_rgba_unmultiplied(240, 175, 65, 28))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(240, 175, 65)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("BETA CHANNEL")
                                .size(11.0)
                                .strong()
                                .color(Color32::from_rgb(240, 175, 65)),
                        );
                    });
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Isolated web-app workspace with Streamer Mode anti-doxing safeguards, built-in ad & tracker blocking with updatable filter lists, and Chrome/Edge extensions.",
            )
            .color(secondary_text(dark)),
        );
    });

    ui.add_space(20.0);

    // 2. App Updates (GitHub Releases Stable & Beta)
    section_heading(ui, IconKind::Download, "App Updates", dark);
    setting_card(ui, dark, |ui| {
        if ui
            .checkbox(
                &mut app.settings.updater_check_on_startup,
                "Check for updates on startup",
            )
            .on_hover_text("Runs silently in the background without blocking app launch.")
            .changed()
        {
            changed = true;
        }
        if ui
            .checkbox(
                &mut app.settings.updater_include_beta,
                "Include Beta / Pre-release updates",
            )
            .on_hover_text(
                "Opt into early beta builds published as GitHub Pre-releases before they become stable.",
            )
            .changed()
        {
            changed = true;
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let check_btn = ui
                .add_enabled(
                    !app.is_checking_updates && !app.is_updating_app,
                    egui::Button::new("Check for Updates Now").min_size(Vec2::new(150.0, 28.0)),
                )
                .on_hover_text("Check GitHub Releases for a newer version of StreamDock");
            if check_btn.clicked() {
                app.start_check_for_updates(true);
            }
            if ui
                .add(egui::Button::new("View GitHub Releases").min_size(Vec2::new(140.0, 28.0)))
                .on_hover_text("Open GitHub Releases page in your default browser")
                .clicked()
            {
                ctx.open_url(egui::OpenUrl::new_tab(crate::updater::RELEASES_PAGE_URL));
            }
            if app.is_checking_updates {
                ui.spinner();
                ui.label(
                    RichText::new("Checking GitHub Releases...")
                        .size(12.0)
                        .color(secondary_text(dark)),
                );
            } else if let Some(res) = &app.update_check_status {
                match res {
                    Ok(Some(u)) => {
                        ui.label(
                            RichText::new(format!("Update v{} available", u.version))
                                .size(12.0)
                                .strong()
                                .color(accent_color(dark)),
                        );
                    }
                    Ok(None) => {
                        ui.label(
                            RichText::new("You are on the latest version")
                                .size(12.0)
                                .strong()
                                .color(Color32::from_rgb(55, 185, 118)),
                        );
                    }
                    Err(e) => {
                        ui.label(RichText::new(e).size(12.0).color(danger_text()));
                    }
                }
            }
        });

        if let Some(upd) = app.available_update.clone() {
            ui.add_space(10.0);
            egui::Frame::NONE
                .fill(if dark {
                    Color32::from_rgb(18, 28, 42)
                } else {
                    Color32::from_rgb(236, 245, 255)
                })
                .stroke(Stroke::new(1.0_f32, accent_color(dark)))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Version {} Available", upd.version))
                                .strong()
                                .size(13.5),
                        );
                        if upd.sha256.is_some() {
                            ui.label(
                                RichText::new("SHA-256 VERIFIED")
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::from_rgb(55, 185, 118)),
                            );
                        }
                    });
                    if !upd.notes.trim().is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&upd.notes)
                                .size(12.0)
                                .color(secondary_text(dark)),
                        );
                    }
                    ui.add_space(8.0);
                    if app.is_updating_app {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(
                                RichText::new(
                                    "Downloading and installing update — StreamDock will restart automatically...",
                                )
                                .size(12.0)
                                .color(secondary_text(dark)),
                            );
                        });
                    } else if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Update & Restart")
                                    .color(Color32::WHITE)
                                    .strong(),
                            )
                            .fill(accent_color(dark))
                            .min_size(Vec2::new(136.0, 28.0)),
                        )
                        .on_hover_text(
                            "Download update silently, verify SHA-256 checksum, apply, and relaunch StreamDock",
                        )
                        .clicked()
                    {
                        app.start_download_and_install_update(upd);
                    }
                });
        }

        ui.add_space(6.0);
        ui.collapsing(
            format!("What's New in v{}", env!("CARGO_PKG_VERSION")),
            |ui| {
                ui.label(
                    RichText::new(crate::updater::CURRENT_RELEASE_NOTES)
                        .size(12.0)
                        .color(secondary_text(dark)),
                );
            },
        );
    });

    ui.add_space(20.0);

    // 3. Keyboard Shortcuts Reference
    section_heading(ui, IconKind::Waffle, "Keyboard & Mouse Shortcuts", dark);
    setting_card(ui, dark, |ui| {
        let shortcut_groups: [(&str, &[(&str, &str)]); 4] = [
            (
                "Tabs & Windows",
                &[
                    ("Ctrl+T", "New Tab"),
                    ("Ctrl+W  /  Ctrl+F4", "Close Active Tab"),
                    ("Ctrl+Shift+T", "Reopen Last Closed Tab"),
                    ("Ctrl+Shift+D  /  Ctrl+Shift+K", "Duplicate Current Tab"),
                    ("Ctrl+Tab  /  Ctrl+PageDown", "Next Tab"),
                    ("Ctrl+Shift+Tab  /  Ctrl+PageUp", "Previous Tab"),
                    ("Ctrl+1 .. Ctrl+8", "Switch to Tab 1..8"),
                    ("Ctrl+9", "Switch to Last Tab"),
                    ("Ctrl+Shift+B", "Toggle Tab Strip"),
                ],
            ),
            (
                "Navigation & Search",
                &[
                    ("Alt+Left  /  Mouse Button 4", "Back"),
                    ("Alt+Right  /  Mouse Button 5", "Forward"),
                    ("Alt+Home", "Go to App Home URL"),
                    ("F5  /  Ctrl+R", "Reload Page"),
                    ("Ctrl+F5  /  Shift+F5  /  Ctrl+Shift+R", "Hard Reload (Bypass Cache)"),
                    ("Esc", "Stop Loading / Dismiss / Exit Fullscreen"),
                    ("Ctrl+L  /  Alt+D  /  F6", "Focus Address Bar"),
                    ("Ctrl+K  /  Ctrl+E", "App Switcher / Home Search"),
                ],
            ),
            (
                "Find, Zoom & Page",
                &[
                    ("Ctrl+F", "Find in Page"),
                    ("F3  /  Ctrl+G  /  Enter", "Find Next Match"),
                    ("Shift+F3  /  Ctrl+Shift+G  /  Shift+Enter", "Find Previous Match"),
                    ("Ctrl++  /  Ctrl+-  /  Ctrl+0", "Zoom In / Out / Reset (100%)"),
                    ("Ctrl+Mouse Wheel", "Smooth Zoom"),
                    ("F11", "Toggle Fullscreen"),
                    ("Ctrl+P", "Print Page"),
                    ("Ctrl+U", "View Page Source"),
                    ("Ctrl+D", "Bookmark Current Page"),
                ],
            ),
            (
                "Menus, Privacy & StreamDock",
                &[
                    ("Ctrl+J", "Downloads Popup"),
                    ("Ctrl+Shift+E  /  Ctrl+Shift+X", "Extensions Popup / Manager"),
                    ("Alt+E  /  Alt+F  /  F10", "More Options Menu"),
                    ("Ctrl+Shift+M", "Toggle Streamer Mode"),
                    ("Ctrl+Shift+H", "Return to Home Workspace"),
                    ("Ctrl+,", "Settings & Diagnostics"),
                    ("Ctrl+Shift+Delete", "Jump to Privacy & Clear Data"),
                    ("F12  /  Ctrl+Shift+I / J / C", "Developer Tools"),
                ],
            ),
        ];

        ui.columns(2, |cols| {
            for (idx, (group_title, rows)) in shortcut_groups.iter().enumerate() {
                let col = &mut cols[idx % 2];
                if idx >= 2 {
                    col.add_space(12.0);
                }
                col.label(RichText::new(*group_title).strong());
                col.add_space(4.0);
                for (keys, desc) in *rows {
                    col.horizontal(|ui| {
                        ui.label(
                            RichText::new(*keys)
                                .monospace()
                                .size(11.5)
                                .color(accent_color(dark)),
                        );
                        ui.with_layout(
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                ui.label(
                                    RichText::new(*desc)
                                        .size(12.0)
                                        .color(secondary_text(dark)),
                                );
                            },
                        );
                    });
                }
            }
        });
        ui.add_space(8.0);
        ui.separator();
        ui.label(
            RichText::new(
                "Tip: Click the Shields badge inside the address bar for per-site ad & tracker blocking, Zoom inside the More (...) menu, or the Eye icon inside the address bar to peek at a hidden URL while Streamer Mode stays ON.",
            )
            .size(11.5)
            .color(secondary_text(dark)),
        );
    });

    changed
}

pub fn render_modals(app: &mut StreamDockApp, ctx: &egui::Context) {
    let dark = app.is_dark;
    let esc_pressed = ctx.input(|i| i.key_pressed(egui::Key::Escape));

    // 1. Add / Edit Application Dialog — Pixel-Aligned Grid
    if app.app_dialog.is_open {
        let title = if app.app_dialog.is_edit_mode {
            "Edit Application"
        } else {
            "Add Application"
        };
        let mut keep_open = !esc_pressed;
        egui::Window::new(title)
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(520.0, 565.0))
            .show(ctx, |ui| {
                let btn_w = 92.0;
                let gap = 8.0;

                egui::ScrollArea::vertical()
                    .max_height(485.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let form_w = ui.available_width();
                        let input_with_btn_w = (form_w - btn_w - gap).max(160.0);

                        ui.label(RichText::new("Website URL").strong());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            let url_resp = ui.add_sized(
                                Vec2::new(input_with_btn_w, 28.0),
                                egui::TextEdit::singleline(&mut app.app_dialog.website_url)
                                    .hint_text("https://..."),
                            );
                            if url_resp.changed() && !app.app_dialog.is_edit_mode {
                                app.app_dialog.pending_debounce_url = Some((
                                    app.app_dialog.website_url.clone(),
                                    std::time::Instant::now(),
                                ));
                            }
                            if url_resp.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            {
                                let u = app.app_dialog.website_url.clone();
                                app.start_metadata_discovery(&u);
                            }
                            if ui
                                .add_sized(Vec2::new(btn_w, 28.0), egui::Button::new("Discover"))
                                .on_hover_text("Fetch title, icon & cover")
                                .clicked()
                            {
                                let u = app.app_dialog.website_url.clone();
                                app.start_metadata_discovery(&u);
                            }
                        });

                        if app.app_dialog.is_loading {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(&app.app_dialog.progress_text);
                            });
                        }
                        if !app.app_dialog.error_message.is_empty() {
                            ui.label(
                                RichText::new(&app.app_dialog.error_message).color(danger_text()),
                            );
                        }

                        ui.add_space(8.0);
                        ui.label(RichText::new("Application Name").strong());
                        ui.add_sized(
                            Vec2::new(form_w, 28.0),
                            egui::TextEdit::singleline(&mut app.app_dialog.display_name),
                        );

                        ui.add_space(8.0);
                        ui.label(RichText::new("Description").strong());
                        ui.add_sized(
                            Vec2::new(form_w, 64.0),
                            egui::TextEdit::multiline(&mut app.app_dialog.description),
                        );

                        ui.add_space(8.0);
                        ui.label(RichText::new("Icon URL or Local Path").strong());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            ui.add_sized(
                                Vec2::new(input_with_btn_w, 28.0),
                                egui::TextEdit::singleline(&mut app.app_dialog.icon_url),
                            );
                            if ui
                                .add_sized(Vec2::new(btn_w, 28.0), egui::Button::new("Browse..."))
                                .clicked()
                            {
                                app.pick_local_image_for_dialog(true);
                            }
                        });
                        if let Some(tex) =
                            app.get_icon_texture(ctx, &app.app_dialog.icon_url.clone())
                        {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Icon Preview:")
                                        .size(12.0)
                                        .color(secondary_text(dark)),
                                );
                                ui.image((tex.id(), Vec2::splat(34.0)));
                            });
                        }

                        ui.add_space(8.0);
                        ui.label(RichText::new("Cover Image URL or Local Path").strong());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            ui.add_sized(
                                Vec2::new(input_with_btn_w, 28.0),
                                egui::TextEdit::singleline(&mut app.app_dialog.cover_image_url),
                            );
                            if ui
                                .add_sized(Vec2::new(btn_w, 28.0), egui::Button::new("Browse..."))
                                .clicked()
                            {
                                app.pick_local_image_for_dialog(false);
                            }
                        });
                        if let Some(cov_tex) =
                            app.get_icon_texture(ctx, &app.app_dialog.cover_image_url.clone())
                        {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Cover Preview:")
                                        .size(12.0)
                                        .color(secondary_text(dark)),
                                );
                                ui.image((cov_tex.id(), Vec2::new(112.0, 34.0)));
                            });
                        }

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Accent Color:").strong());
                            ui.add_sized(
                                Vec2::new(100.0, 26.0),
                                egui::TextEdit::singleline(&mut app.app_dialog.accent_color_hex)
                                    .hint_text("#0078D4"),
                            );
                            if let Some(c) = parse_hex_color(&app.app_dialog.accent_color_hex) {
                                let (r, _) =
                                    ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                                ui.painter().rect(
                                    r,
                                    CornerRadius::same(5),
                                    c,
                                    Stroke::new(1.0_f32, card_stroke(dark)),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            for preset in ["#0078D4", "#E11D48", "#10B981", "#8B5CF6", "#F59E0B"] {
                                if let Some(col) = parse_hex_color(preset) {
                                    let (sr, s_resp) =
                                        ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                                    ui.painter().rect_filled(sr, CornerRadius::same(5), col);
                                    if s_resp
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .on_hover_text(preset)
                                        .clicked()
                                    {
                                        app.app_dialog.accent_color_hex = preset.to_string();
                                    }
                                }
                            }
                        });

                        ui.add_space(10.0);
                        ui.label(RichText::new("Browser Profile").strong());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            let current_prof_name = app
                                .profiles
                                .iter()
                                .find(|p| {
                                    p.id.eq_ignore_ascii_case(&app.app_dialog.selected_profile_id)
                                })
                                .map(|p| p.name.clone())
                                .unwrap_or_else(|| "Default".to_string());
                            egui::ComboBox::from_id_salt("app_dialog_profile_combo")
                                .selected_text(current_prof_name)
                                .width(input_with_btn_w)
                                .show_ui(ui, |ui| {
                                    for p in &app.profiles {
                                        ui.selectable_value(
                                            &mut app.app_dialog.selected_profile_id,
                                            p.id.clone(),
                                            &p.name,
                                        );
                                    }
                                });
                            if ui
                                .add_sized(Vec2::new(btn_w, 28.0), egui::Button::new("Manage..."))
                                .clicked()
                            {
                                let pid = app.app_dialog.selected_profile_id.clone();
                                app.profile_dialog.is_open = true;
                                app.load_profile_into_dialog(&pid);
                            }
                        });

                        if let Some(cache) = app.app_dialog.metadata_cache.clone() {
                            ui.add_space(8.0);
                            if ui.button("Reset to Discovered Defaults").clicked() {
                                app.app_dialog.display_name = cache.discovered_title;
                                app.app_dialog.description = cache.discovered_description;
                                app.app_dialog.icon_url = cache.discovered_icon_path;
                                app.app_dialog.cover_image_url = cache.discovered_cover_image_path;
                                app.app_dialog.accent_color_hex = cache.discovered_accent_color_hex;
                            }
                        }
                    });

                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_sized(
                            Vec2::new(88.0, 30.0),
                            egui::Button::new(RichText::new("Save").color(Color32::WHITE).strong())
                                .fill(primary_fill(dark)),
                        )
                        .clicked()
                    {
                        app.save_app_dialog();
                    }
                    if ui
                        .add_sized(Vec2::new(88.0, 30.0), egui::Button::new("Cancel"))
                        .clicked()
                    {
                        app.app_dialog.is_open = false;
                    }
                });
            });
        if !keep_open {
            app.app_dialog.is_open = false;
        }
    }

    // 2. Manage Browser Profiles & Privacy Dialog
    if app.profile_dialog.is_open {
        let mut keep_open = !esc_pressed;
        egui::Window::new("Manage Browser Profiles")
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(510.0, 580.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(545.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::NONE
                            .fill(toolbar_fill(dark))
                            .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .id_salt("profile_list_scroll")
                                    .max_height(130.0)
                                    .show(ui, |ui| {
                                        for p in app.profiles.clone() {
                                            let sel =
                                                app.profile_dialog.selected_profile_id.as_deref()
                                                    == Some(&p.id);
                                            let row_resp = egui::Frame::NONE
                                                .fill(if sel {
                                                    Color32::from_rgba_unmultiplied(0, 120, 212, 40)
                                                } else {
                                                    Color32::TRANSPARENT
                                                })
                                                .corner_radius(CornerRadius::same(6))
                                                .inner_margin(egui::Margin::symmetric(8, 5))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.label(RichText::new(&p.name).strong());
                                                        if p.is_default {
                                                            ui.label(
                                                                RichText::new("(Default)")
                                                                    .size(11.5)
                                                                    .color(accent_color(dark)),
                                                            );
                                                        }
                                                        if p.streamer_mode {
                                                            ui.label(
                                                                RichText::new("• Streamer")
                                                                    .size(11.0)
                                                                    .color(Color32::from_rgb(95, 210, 140)),
                                                            );
                                                        }
                                                        if let Some(px) = p.proxy_server_arg() {
                                                            ui.label(
                                                                RichText::new(format!("• {px}"))
                                                                    .size(11.0)
                                                                    .color(secondary_text(dark)),
                                                            );
                                                        }
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                ui.label(
                                                                    RichText::new(&p.profile_path)
                                                                        .size(10.5)
                                                                        .color(secondary_text(dark)),
                                                                );
                                                            },
                                                        );
                                                    });
                                                });
                                            if row_resp
                                                .response
                                                .interact(Sense::click())
                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                .clicked()
                                            {
                                                app.load_profile_into_dialog(&p.id);
                                            }
                                        }
                                    });
                            });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label("Name:");
                            ui.add_sized(
                                Vec2::new(415.0, 26.0),
                                egui::TextEdit::singleline(&mut app.profile_dialog.new_name),
                            );
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Create New").color(Color32::WHITE),
                                    )
                                    .fill(primary_fill(dark)),
                                )
                                .clicked()
                            {
                                match app.db.create_profile(&app.profile_dialog.new_name) {
                                    Ok(created) => {
                                        app.reload_library();
                                        app.load_profile_into_dialog(&created.id);
                                        app.profile_dialog.status_message =
                                            "Created isolated profile.".to_string();
                                    }
                                    Err(e) => app.profile_dialog.error_message = e,
                                }
                            }
                            if let Some(pid) = app.profile_dialog.selected_profile_id.clone() {
                                if ui.button("Rename").clicked() {
                                    match app.db.rename_profile(&pid, &app.profile_dialog.new_name)
                                    {
                                        Ok(()) => {
                                            app.profile_dialog.error_message.clear();
                                            app.reload_library();
                                        }
                                        Err(e) => app.profile_dialog.error_message = e,
                                    }
                                }
                                if ui.button("Duplicate").clicked() {
                                    if let Some(src) =
                                        app.profiles.iter().find(|p| p.id == pid).cloned()
                                    {
                                        match app
                                            .db
                                            .duplicate_profile(&src, &app.profile_dialog.new_name)
                                        {
                                            Ok(created) => {
                                                app.reload_library();
                                                app.load_profile_into_dialog(&created.id);
                                            }
                                            Err(e) => app.profile_dialog.error_message = e,
                                        }
                                    }
                                }
                                if ui
                                    .button(RichText::new("Delete").color(danger_text()))
                                    .clicked()
                                {
                                    match app.db.delete_profile(&pid) {
                                        Ok(()) => {
                                            app.profile_dialog.selected_profile_id = None;
                                            app.profile_dialog.error_message.clear();
                                            app.reload_library();
                                        }
                                        Err(e) => app.profile_dialog.error_message = e,
                                    }
                                }
                            }
                        });

                        if let Some(pid) = app.profile_dialog.selected_profile_id.clone() {
                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new("Privacy & Anti-Doxing Protection").strong(),
                            );
                            ui.add_space(4.0);
                            ui.checkbox(
                                &mut app.profile_dialog.streamer_mode,
                                "Streamer Mode (block geolocation/notifications/clipboard & hide URLs)",
                            );
                            ui.checkbox(
                                &mut app.profile_dialog.disable_autofill_and_passwords,
                                "Disable browser autofill, form history & saved passwords",
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label("Accept-Language:");
                                ui.add_sized(
                                    Vec2::new(110.0, 24.0),
                                    egui::TextEdit::singleline(
                                        &mut app.profile_dialog.accept_language,
                                    )
                                    .hint_text("en-US"),
                                );
                                ui.add_space(8.0);
                                ui.label("Timezone:");
                                ui.add_sized(
                                    Vec2::new(165.0, 24.0),
                                    egui::TextEdit::singleline(
                                        &mut app.profile_dialog.timezone_override,
                                    )
                                    .hint_text("Optional (e.g. UTC)"),
                                );
                            });

                            ui.add_space(10.0);
                            ui.label(RichText::new("Optional Proxy Routing").strong());
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label("Proxy Type:");
                                egui::ComboBox::from_id_salt("profile_proxy_type_combo")
                                    .selected_text(&app.profile_dialog.proxy_type)
                                    .width(110.0)
                                    .show_ui(ui, |ui| {
                                        for pt in ["None", "HTTP", "SOCKS5"] {
                                            ui.selectable_value(
                                                &mut app.profile_dialog.proxy_type,
                                                pt.to_string(),
                                                pt,
                                            );
                                        }
                                    });
                                ui.add_space(8.0);
                                let proxy_enabled = app.profile_dialog.proxy_type != "None";
                                ui.add_enabled_ui(proxy_enabled, |ui| {
                                    ui.label("Host:");
                                    ui.add_sized(
                                        Vec2::new(145.0, 24.0),
                                        egui::TextEdit::singleline(
                                            &mut app.profile_dialog.proxy_host,
                                        )
                                        .hint_text("127.0.0.1"),
                                    );
                                    ui.label("Port:");
                                    ui.add_sized(
                                        Vec2::new(62.0, 24.0),
                                        egui::TextEdit::singleline(
                                            &mut app.profile_dialog.proxy_port,
                                        )
                                        .hint_text("8080"),
                                    );
                                });
                            });
                            if app.profile_dialog.proxy_type != "None" {
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.label("Username:");
                                    ui.add_sized(
                                        Vec2::new(145.0, 24.0),
                                        egui::TextEdit::singleline(
                                            &mut app.profile_dialog.proxy_username,
                                        )
                                        .hint_text("Optional"),
                                    );
                                    ui.add_space(8.0);
                                    ui.label("Password:");
                                    ui.add_sized(
                                        Vec2::new(145.0, 24.0),
                                        egui::TextEdit::singleline(
                                            &mut app.profile_dialog.proxy_password,
                                        )
                                        .password(true)
                                        .hint_text("Optional"),
                                    );
                                });
                            }

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "Used by {} application(s) • Isolated storage folder",
                                        app.profile_dialog.linked_count
                                    ))
                                    .size(11.5)
                                    .color(secondary_text(dark)),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .add_sized(
                                            Vec2::new(148.0, 28.0),
                                            egui::Button::new(
                                                RichText::new("Save Profile Settings")
                                                    .color(Color32::WHITE)
                                                    .strong(),
                                            )
                                            .fill(primary_fill(dark)),
                                        )
                                        .clicked()
                                    {
                                        if let Some(mut updated) =
                                            app.profiles.iter().find(|p| p.id == pid).cloned()
                                        {
                                            updated.name =
                                                app.profile_dialog.new_name.trim().to_string();
                                            updated.streamer_mode =
                                                app.profile_dialog.streamer_mode;
                                            updated.disable_autofill_and_passwords = app
                                                .profile_dialog
                                                .disable_autofill_and_passwords;
                                            updated.accept_language = app
                                                .profile_dialog
                                                .accept_language
                                                .trim()
                                                .to_string();
                                            updated.timezone_override = app
                                                .profile_dialog
                                                .timezone_override
                                                .trim()
                                                .to_string();
                                            updated.proxy_type =
                                                app.profile_dialog.proxy_type.clone();
                                            updated.proxy_host =
                                                app.profile_dialog.proxy_host.trim().to_string();
                                            updated.proxy_port =
                                                app.profile_dialog.proxy_port.trim().to_string();
                                            updated.proxy_username = app
                                                .profile_dialog
                                                .proxy_username
                                                .trim()
                                                .to_string();
                                            updated.proxy_password =
                                                app.profile_dialog.proxy_password.clone();

                                            match app.db.update_profile_settings(&updated) {
                                                Ok(()) => {
                                                    app.webview.invalidate_profile_environment(
                                                        &updated.profile_path,
                                                    );
                                                    app.reload_library();
                                                    app.profile_dialog.error_message.clear();
                                                    app.profile_dialog.status_message =
                                                        "Profile privacy & proxy settings saved."
                                                            .to_string();
                                                }
                                                Err(e) => app.profile_dialog.error_message = e,
                                            }
                                        }
                                    }
                                });
                            });
                        }

                        if !app.profile_dialog.error_message.is_empty() {
                            ui.label(
                                RichText::new(&app.profile_dialog.error_message)
                                    .color(danger_text()),
                            );
                        } else if !app.profile_dialog.status_message.is_empty() {
                            ui.label(
                                RichText::new(&app.profile_dialog.status_message)
                                    .color(Color32::from_rgb(95, 210, 140)),
                            );
                        }
                    });
            });
        if !keep_open {
            app.profile_dialog.is_open = false;
        }
    }

    // 3. Create / Rename Folder Dialog
    if app.folder_dialog_open {
        let title = if app.folder_dialog_rename_id.is_some() {
            "Rename Folder"
        } else {
            "New Folder"
        };
        let mut keep_open = !esc_pressed;
        egui::Window::new(title)
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("Folder Name:");
                let resp = ui.add_sized(
                    Vec2::new(300.0, 26.0),
                    egui::TextEdit::singleline(&mut app.folder_dialog_name),
                );
                let submit_enter =
                    resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if !app.folder_dialog_error.is_empty() {
                    ui.label(RichText::new(&app.folder_dialog_error).color(danger_text()));
                }
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if submit_enter
                        || ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Save").color(Color32::WHITE).strong(),
                                )
                                .fill(primary_fill(dark)),
                            )
                            .clicked()
                    {
                        let res = if let Some(fid) = &app.folder_dialog_rename_id {
                            app.db.rename_folder(fid, &app.folder_dialog_name)
                        } else {
                            app.db.create_folder(&app.folder_dialog_name).map(|_| ())
                        };
                        match res {
                            Ok(()) => {
                                app.folder_dialog_open = false;
                                app.reload_library();
                            }
                            Err(e) => app.folder_dialog_error = e,
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        app.folder_dialog_open = false;
                    }
                });
            });
        if !keep_open {
            app.folder_dialog_open = false;
        }
    }

    // 4. Move to Folder Dialog
    if let Some(moving_app) = app.move_dialog_app.clone() {
        let mut keep_open = !esc_pressed;
        egui::Window::new(format!("Move '{}'", moving_app.display_name))
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(310.0);
                if move_row(
                    ui,
                    IconKind::Home,
                    "Root Workspace",
                    app.move_dialog_target_folder_id.is_none(),
                    dark,
                ) {
                    app.move_dialog_target_folder_id = None;
                }
                for folder in &app.folders {
                    let sel = app.move_dialog_target_folder_id.as_deref() == Some(&folder.id);
                    if move_row(ui, IconKind::Folder, &folder.name, sel, dark) {
                        app.move_dialog_target_folder_id = Some(folder.id.clone());
                    }
                }
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Move").color(Color32::WHITE).strong())
                                .fill(primary_fill(dark)),
                        )
                        .clicked()
                    {
                        if let Err(e) = app.db.move_app_to_folder(
                            &moving_app.id,
                            app.move_dialog_target_folder_id.as_deref(),
                        ) {
                            app.error_message = e;
                        } else {
                            app.reload_library();
                        }
                        app.move_dialog_app = None;
                    }
                    if ui.button("Cancel").clicked() {
                        app.move_dialog_app = None;
                    }
                });
            });
        if !keep_open {
            app.move_dialog_app = None;
        }
    }

    // 5. Delete Folder Dialog (Keep Apps vs Delete Apps)
    if let Some(folder) = app.delete_folder_target.clone() {
        let mut keep_open = !esc_pressed;
        egui::Window::new(format!("Delete Folder '{}'", folder.name))
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("Keep applications inside (move to Home) or delete them too?");
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button("Keep Apps").clicked() {
                        if let Err(e) = app.db.delete_folder(&folder.id, false) {
                            app.error_message = e;
                        } else {
                            if app.current_folder_id.as_deref() == Some(&folder.id) {
                                app.current_folder_id = None;
                            }
                            app.reload_library();
                        }
                        app.delete_folder_target = None;
                    }
                    if ui
                        .button(RichText::new("Delete Apps Too").color(danger_text()))
                        .clicked()
                    {
                        if let Err(e) = app.db.delete_folder(&folder.id, true) {
                            app.error_message = e;
                        } else {
                            if app.current_folder_id.as_deref() == Some(&folder.id) {
                                app.current_folder_id = None;
                            }
                            app.reload_library();
                        }
                        app.delete_folder_target = None;
                    }
                    if ui.button("Cancel").clicked() {
                        app.delete_folder_target = None;
                    }
                });
            });
        if !keep_open {
            app.delete_folder_target = None;
        }
    }

    // 6. Delete App Confirmation
    if let Some(target_app) = app.delete_app_target.clone() {
        let mut keep_open = !esc_pressed;
        egui::Window::new("Delete Application")
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(format!(
                    "Are you sure you want to delete '{}'?",
                    target_app.display_name
                ));
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(RichText::new("Delete").color(danger_text())).clicked() {
                        if let Err(e) = app.db.soft_delete_app(&target_app.id) {
                            app.error_message = e;
                        } else {
                            app.reload_library();
                        }
                        app.delete_app_target = None;
                    }
                    if ui.button("Cancel").clicked() {
                        app.delete_app_target = None;
                    }
                });
            });
        if !keep_open {
            app.delete_app_target = None;
        }
    }

    // 7. Generic Confirmation Modal
    if let Some(action) = app.confirm_action.clone() {
        let (title, body) = match action {
            ConfirmAction::ClearBrowserCache => (
                "Clear Browser Cache",
                "Clear cached web assets for all browser profiles?",
            ),
            ConfirmAction::ClearCookies => (
                "Clear Cookies & Site Data",
                "Clear cookies, LocalStorage, and IndexedDB across all isolated profiles?",
            ),
            ConfirmAction::ResetProfiles => (
                "Reset Browser Profiles",
                "This deletes all WebView2 profile data and signs you out of every web app. Continue?",
            ),
            ConfirmAction::ResetHomeLayout => (
                "Reset Home Layout",
                "This moves all apps out of folders, deletes folders, and sorts alphabetically. Continue?",
            ),
            ConfirmAction::ClearCrashLogs => (
                "Clear Crash Logs",
                "Delete all recorded crash and error log entries?",
            ),
        };
        let mut keep_open = !esc_pressed;
        egui::Window::new(title)
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(body);
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Yes, Continue").color(Color32::WHITE),
                            )
                            .fill(primary_fill(dark)),
                        )
                        .clicked()
                    {
                        app.execute_confirmed_action();
                    }
                    if ui.button("Cancel").clicked() {
                        app.confirm_action = None;
                    }
                });
            });
        if !keep_open {
            app.confirm_action = None;
        }
    }

    // 8. Browser Extensions Manager Modal
    if app.extensions_dialog_open {
        let mut keep_open = !esc_pressed;
        let max_h = (ctx.screen_rect().height() - 48.0).clamp(320.0, 500.0);
        egui::Area::new(egui::Id::new("ext_modal_scrim"))
            .order(egui::Order::Middle)
            .fixed_pos(Pos2::ZERO)
            .show(ctx, |ui| {
                let sr = ctx.screen_rect();
                let (_, _) = ui.allocate_exact_size(sr.size(), Sense::click());
                ui.painter()
                    .rect_filled(sr, CornerRadius::ZERO, Color32::from_black_alpha(125));
            });
        let win_resp = egui::Window::new("Browser Extensions")
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(580.0, max_h))
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(
                        "Install extensions directly from a Chrome Web Store / Edge Add-ons URL, extension ID, unpacked folder, or .crx / .zip file.",
                    )
                    .size(12.5)
                    .color(secondary_text(dark)),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let btn_w = 132.0_f32;
                    let edit_w = (ui.available_width() - btn_w - 8.0).max(200.0);
                    let resp = ui.add_sized(
                        Vec2::new(edit_w, 28.0),
                        egui::TextEdit::singleline(&mut app.extension_store_input)
                            .hint_text("Paste Chrome Web Store / Edge Add-ons URL or extension ID..."),
                    );
                    let enter_install =
                        resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let btn_clicked = ui
                        .add_enabled_ui(
                            !app.is_installing_extension
                                && !app.extension_store_input.trim().is_empty(),
                            |ui| {
                                ui.add_sized(
                                    Vec2::new(btn_w, 28.0),
                                    egui::Button::new(
                                        RichText::new(if app.is_installing_extension {
                                            "Installing..."
                                        } else {
                                            "Install from Store"
                                        })
                                        .color(Color32::WHITE),
                                    )
                                    .fill(primary_fill(dark)),
                                )
                            },
                        )
                        .inner
                        .clicked();
                    if enter_install || btn_clicked {
                        let input = app.extension_store_input.clone();
                        app.start_install_extension_from_store(&input);
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if icon_pill_button(
                        ui,
                        IconKind::Folder,
                        "Add Unpacked Folder...",
                        None,
                        None,
                        None,
                    )
                    .clicked()
                    {
                        app.install_extension_from_folder_picker();
                    }
                    if icon_pill_button(
                        ui,
                        IconKind::Plus,
                        "Install .crx / .zip...",
                        None,
                        None,
                        None,
                    )
                    .clicked()
                    {
                        app.install_extension_from_archive_picker();
                    }
                });
                if !app.extension_dialog_error.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&app.extension_dialog_error).color(danger_text()),
                    );
                } else if !app.extension_dialog_message.is_empty()
                    && !app.is_installing_extension
                    && app.extension_activating_until.is_none()
                {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&app.extension_dialog_message)
                            .color(Color32::from_rgb(95, 210, 140)),
                    );
                }
                ui.add_space(8.0);
                let list_h = (max_h - 210.0).clamp(160.0, 268.0);
                egui::Frame::NONE
                    .fill(toolbar_fill(dark))
                    .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_min_height(list_h);
                        if app.is_installing_extension || app.extension_activating_until.is_some() {
                            let stage = if app.is_installing_extension {
                                app.extension_install_stage.as_str()
                            } else {
                                "Activating extension in browser profile..."
                            };
                            crate::ui_browser::render_extension_loading_screen(
                                ui,
                                stage,
                                dark,
                                ui.available_width(),
                                list_h - 16.0,
                            );
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("ext_modal_scroll")
                                .max_height(list_h)
                                .show(ui, |ui| {
                            if app.extensions.is_empty() {
                                ui.add_space(20.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new("No extensions installed yet.")
                                            .color(secondary_text(dark)),
                                    );
                                });
                            } else {
                                let exts = app.extensions.clone();
                                let mut modal_open_ext: Option<(crate::models::BrowserExtensionModel, bool)> = None;
                                for ext in exts {
                                    let mut enabled = ext.is_enabled;
                                    let meta = app.extension_ui(&ext);
                                    let has_ui =
                                        meta.popup_path.is_some() || meta.options_path.is_some();
                                    let is_loaded = !ext.runtime_id.trim().is_empty()
                                        || app
                                            .webview
                                            .runtime_extension_id(&ext.name)
                                            .is_some();
                                    let icon_path = meta
                                        .icon_rel_path
                                        .map(|rel| {
                                            crate::services::extension_icon_abs_path(
                                                &ext.folder_path,
                                                &rel,
                                            )
                                            .to_string_lossy()
                                            .to_string()
                                        })
                                        .unwrap_or_default();
                                    let ext_tex = app.get_icon_texture(ctx, &icon_path);
                                    egui::Frame::NONE
                                        .fill(card_fill(dark))
                                        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(egui::Margin::symmetric(10, 8))
                                        .show(ui, |ui| {
                                            let row_w = ui.available_width();
                                            let show_open = has_ui && ext.is_enabled && is_loaded;
                                            let controls_w = if show_open {
                                                62.0 + 6.0 + 26.0 + 6.0 + 38.0 + 6.0 + 52.0
                                            } else {
                                                62.0 + 6.0 + 26.0
                                            };
                                            let (row_rect, _) = ui.allocate_exact_size(
                                                Vec2::new(row_w, 38.0),
                                                Sense::hover(),
                                            );
                                            let left_rect = Rect::from_min_max(
                                                row_rect.min,
                                                Pos2::new(
                                                    (row_rect.right() - controls_w - 16.0)
                                                        .max(row_rect.left() + 80.0),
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
                                                    .layout(Layout::left_to_right(Align::Center)),
                                                |ui| {
                                                    ui.set_clip_rect(left_rect);
                                                    ui.spacing_mut().item_spacing.x = 8.0;
                                                    if ui.checkbox(&mut enabled, "").changed() {
                                                        if let Err(e) =
                                                            app.db.toggle_extension(&ext.id, enabled)
                                                        {
                                                            app.extension_dialog_error = e;
                                                        } else {
                                                            if !enabled {
                                                                app.webview.invalidate_extension_popup(&ext.id);
                                                            }
                                                            app.reload_library();
                                                            app.apply_extensions_to_open_tabs();
                                                        }
                                                    }
                                                    crate::ui_browser::paint_small_ext_icon(
                                                        ui, &ext.name, ext_tex, dark, 22.0,
                                                    );
                                                    ui.vertical(|ui| {
                                                        ui.spacing_mut().item_spacing.y = 1.0;
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(&ext.name)
                                                                    .size(13.5)
                                                                    .strong(),
                                                            )
                                                            .truncate(),
                                                        );
                                                        let has_desc = !ext.description.trim().is_empty();
                                                        let is_expanded = app
                                                            .expanded_extension_ids
                                                            .contains(&ext.id);
                                                        let sub = if !has_desc || is_expanded {
                                                            format!("v{}", ext.version)
                                                        } else {
                                                            format!(
                                                                "v{}  •  {}",
                                                                ext.version, ext.description
                                                            )
                                                        };
                                                        ui.horizontal(|ui| {
                                                            ui.spacing_mut().item_spacing.x = 6.0;
                                                            if !is_expanded {
                                                                let toggle_w =
                                                                    if has_desc { 62.0 } else { 0.0 };
                                                                let max_sub_w = (ui.available_width()
                                                                    - toggle_w
                                                                    - 6.0)
                                                                    .max(40.0);
                                                                ui.allocate_ui(
                                                                    Vec2::new(max_sub_w, 16.0),
                                                                    |ui| {
                                                                        ui.add(
                                                                            egui::Label::new(
                                                                                RichText::new(sub)
                                                                                    .size(11.5)
                                                                                    .color(
                                                                                        secondary_text(
                                                                                            dark,
                                                                                        ),
                                                                                    ),
                                                                            )
                                                                            .truncate(),
                                                                        );
                                                                    },
                                                                );
                                                            } else {
                                                                ui.label(
                                                                    RichText::new(sub)
                                                                        .size(11.5)
                                                                        .color(secondary_text(dark)),
                                                                );
                                                            }
                                                            if has_desc {
                                                                let lbl = if is_expanded {
                                                                    "Show less"
                                                                } else {
                                                                    "Show more"
                                                                };
                                                                if ui
                                                                    .add(egui::Link::new(
                                                                        RichText::new(lbl)
                                                                            .size(11.5)
                                                                            .color(accent_color(
                                                                                dark,
                                                                            )),
                                                                    ))
                                                                    .clicked()
                                                                {
                                                                    if is_expanded {
                                                                        app.expanded_extension_ids
                                                                            .remove(&ext.id);
                                                                    } else {
                                                                        app.expanded_extension_ids
                                                                            .insert(ext.id.clone());
                                                                    }
                                                                }
                                                            }
                                                        });
                                                    });
                                                },
                                            );

                                            ui.allocate_new_ui(
                                                egui::UiBuilder::new()
                                                    .max_rect(right_rect)
                                                    .layout(Layout::right_to_left(Align::Center)),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.0;
                                                    if ui
                                                        .add_sized(
                                                            Vec2::new(62.0, 26.0),
                                                            egui::Button::new(
                                                                RichText::new("Remove")
                                                                    .color(danger_text()),
                                                            ),
                                                        )
                                                        .clicked()
                                                    {
                                                        app.remove_extension(&ext.id);
                                                    }
                                                    let pinned_cnt = app
                                                        .extensions
                                                        .iter()
                                                        .filter(|e| e.is_pinned)
                                                        .count();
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
                                                        26.0,
                                                    )
                                                    .clicked()
                                                    {
                                                        app.try_toggle_extension_pin(&ext.id);
                                                    }
                                                    if show_open {
                                                        if ui
                                                            .add_sized(
                                                                Vec2::new(38.0, 26.0),
                                                                egui::Button::new("Tab"),
                                                            )
                                                            .clicked()
                                                        {
                                                            modal_open_ext = Some((ext.clone(), true));
                                                        }
                                                        if ui
                                                            .add_sized(
                                                                Vec2::new(52.0, 26.0),
                                                                egui::Button::new(
                                                                    RichText::new("Open")
                                                                        .color(Color32::WHITE),
                                                                )
                                                                .fill(primary_fill(dark)),
                                                            )
                                                            .clicked()
                                                        {
                                                            modal_open_ext = Some((ext.clone(), false));
                                                        }
                                                    }
                                                },
                                            );
                                            if app.expanded_extension_ids.contains(&ext.id)
                                                && !ext.description.trim().is_empty()
                                            {
                                                ui.add_space(6.0);
                                                crate::ui_browser::render_expanded_ext_description(
                                                    ui,
                                                    &ext.description,
                                                    dark,
                                                    toolbar_fill(dark),
                                                );
                                            }
                                        });
                                    ui.add_space(6.0);
                                }
                                if let Some((ext, in_tab)) = modal_open_ext {
                                    app.extensions_dialog_open = false;
                                    app.open_extension_action(ctx, &ext, None, in_tab);
                                }
                            }
                        });
                        }
                    });
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        app.extensions_dialog_open = false;
                    }
                });
            });
        if !app.is_installing_extension && ctx.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                if let Some(ref wr) = win_resp {
                    if !wr.response.rect.contains(pos) {
                        keep_open = false;
                    }
                }
            }
        }
        if !keep_open {
            app.extensions_dialog_open = false;
        }
    }

    // 7. OBS Studio Window Capture Guide Modal (Home / Settings)
    if app.obs_help_dialog_open {
        let mut keep_open = !esc_pressed;
        let win_resp = egui::Window::new("obs_capture_guide_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(420.0, 290.0))
            .show(ctx, |ui| {
                match render_obs_capture_guide_body(
                    ui,
                    ctx,
                    dark,
                    app.settings.show_obs_streamer_toast,
                ) {
                    ObsGuideAction::Dismiss => keep_open = false,
                    ObsGuideAction::DisableTips => {
                        app.disable_obs_tips(ctx);
                        keep_open = false;
                    }
                    ObsGuideAction::None => {}
                }
            });
        if ctx.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                if let Some(ref wr) = win_resp {
                    if !wr.response.rect.contains(pos) {
                        keep_open = false;
                    }
                }
            }
        }
        if !keep_open {
            app.obs_help_dialog_open = false;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObsGuideAction {
    None,
    Dismiss,
    DisableTips,
}

pub fn render_obs_capture_guide_body(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    dark: bool,
    tips_enabled: bool,
) -> ObsGuideAction {
    let mut action = ObsGuideAction::None;
    ui.horizontal(|ui| {
        let (ir, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
        draw_icon(ui.painter(), ir, IconKind::ObsCapture, accent_color(dark));
        ui.label(
            RichText::new("OBS Studio Capture Setup")
                .size(15.0)
                .strong(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button_sized(ui, IconKind::Close, true, None, "Close", 26.0).clicked() {
                action = ObsGuideAction::Dismiss;
            }
        });
    });
    ui.add_space(4.0);
    ui.label(
        RichText::new("Fix window cutouts when capturing StreamDock in OBS on Windows:")
            .size(12.0)
            .color(secondary_text(dark)),
    );
    ui.add_space(8.0);

    egui::Frame::NONE
        .fill(toolbar_fill(dark))
        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let steps = [
                ("1. Add Source:", "Window Capture  (do not use Game Capture)"),
                ("2. Window:", "[streamdock-rs.exe]: StreamDock"),
                ("3. Capture Method:", "Windows 10 (1903 and up)"),
            ];
            for (idx, (k, v)) in steps.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(*k).size(12.5).strong());
                    ui.label(
                        RichText::new(*v)
                            .size(12.5)
                            .color(if idx == 2 {
                                accent_color(dark)
                            } else {
                                ui.visuals().text_color()
                            })
                            .strong(),
                    );
                });
                if idx < steps.len() - 1 {
                    ui.add_space(4.0);
                }
            }
        });

    ui.add_space(8.0);
    ui.label(
        RichText::new(
            "Windows 10 (1903+) Graphics Capture composites StreamDock's DX12 frame and Edge WebView2 together cleanly. (DRM streaming sites like Netflix/Spotify still black out protected video at the OS level.)",
        )
        .size(11.5)
        .color(secondary_text(dark)),
    );

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if ui
            .add(egui::Button::new("Copy Steps").min_size(Vec2::new(88.0, 28.0)))
            .clicked()
        {
            ctx.copy_text(
                "OBS Setup for StreamDock:\n1. Source: Window Capture (not Game Capture)\n2. Window: [streamdock-rs.exe]: StreamDock\n3. Capture Method: Windows 10 (1903 and up)"
                    .to_string(),
            );
        }
        if tips_enabled
            && ui
                .add(egui::Button::new("Turn off").min_size(Vec2::new(76.0, 28.0)))
                .on_hover_text(
                    "Hide OBS toast and OBS Tip buttons (re-enable anytime in Settings)",
                )
                .clicked()
        {
            action = ObsGuideAction::DisableTips;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(RichText::new("Got it").color(Color32::WHITE).strong())
                        .fill(accent_color(dark))
                        .min_size(Vec2::new(82.0, 28.0)),
                )
                .clicked()
            {
                action = ObsGuideAction::Dismiss;
            }
        });
    });
    action
}

fn section_heading(ui: &mut egui::Ui, icon: IconKind, title: &str, dark: bool) -> egui::Response {
    let resp = ui
        .horizontal(|ui| {
            let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            draw_icon(ui.painter(), ir, icon, accent_color(dark));
            ui.label(RichText::new(title).size(18.0).strong());
        })
        .response;
    ui.add_space(6.0);
    resp
}

fn severity_pill(ui: &mut egui::Ui, dark: bool, label: &str, count: usize, color: Color32) {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 24))
        .stroke(Stroke::new(
            1.0_f32,
            if count > 0 {
                color.gamma_multiply(0.75)
            } else {
                card_stroke(dark)
            },
        ))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(format!("{label}: {count}")).size(11.5).color(color));
        });
}

fn setting_card(ui: &mut egui::Ui, dark: bool, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(card_fill(dark))
        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().interact_size.y = 26.0;
            add_contents(ui);
        });
}

fn metric_card(ui: &mut egui::Ui, dark: bool, label: &str, value: &str) {
    egui::Frame::NONE
        .fill(card_fill(dark))
        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(label).size(12.0).color(secondary_text(dark)));
            ui.add_space(2.0);
            ui.label(RichText::new(value).size(17.0).strong());
        });
}

fn move_row(ui: &mut egui::Ui, icon: IconKind, label: &str, selected: bool, dark: bool) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
    let bg = if selected {
        Color32::from_rgba_unmultiplied(0, 120, 212, 42)
    } else if resp.hovered() {
        card_hover_fill(dark)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(7),
        bg,
        if selected {
            Stroke::new(1.0_f32, accent_color(dark))
        } else {
            Stroke::NONE
        },
        egui::StrokeKind::Inside,
    );
    let ir = Rect::from_center_size(Pos2::new(rect.left() + 16.0, rect.center().y), Vec2::splat(14.0));
    draw_icon(ui.painter(), ir, icon, accent_color(dark));
    ui.painter().text(
        Pos2::new(ir.right() + 10.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.5),
        ui.visuals().text_color(),
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

pub fn render_toast_notifications(app: &mut StreamDockApp, ctx: &egui::Context) {
    if app.active_page == ActivePage::Browser {
        return;
    }
    let has_status = !app.status_message.trim().is_empty();
    let has_error = !app.error_message.trim().is_empty();
    let has_obs_toast =
        app.active_page == ActivePage::Home && !app.obs_toast_message.trim().is_empty();
    let pending_update = app.available_update.clone().filter(|upd| {
        app.dismissed_update_version.as_deref() != Some(upd.version.as_str())
    });
    if !has_status && !has_error && !has_obs_toast && pending_update.is_none() {
        return;
    }

    let dark = app.is_dark;
    egui::Area::new(egui::Id::new("sd_compact_toast_area"))
        .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.set_max_width(340.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;

                if let Some(upd) = pending_update {
                    let info_blue = accent_color(dark);
                    egui::Frame::NONE
                        .fill(if dark {
                            Color32::from_rgb(18, 28, 42)
                        } else {
                            Color32::from_rgb(236, 245, 255)
                        })
                        .stroke(Stroke::new(1.0_f32, info_blue))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(egui::Margin::symmetric(11, 8))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 6.0;
                                ui.horizontal(|ui| {
                                    let (ir, _) =
                                        ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                    draw_icon(ui.painter(), ir, IconKind::Download, info_blue);
                                    ui.label(
                                        RichText::new(format!(
                                            "StreamDock v{} is available.",
                                            upd.version
                                        ))
                                        .size(12.0)
                                        .strong(),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if icon_button_sized(
                                            ui,
                                            IconKind::Close,
                                            true,
                                            None,
                                            "Dismiss update notification",
                                            18.0,
                                        )
                                        .clicked()
                                        {
                                            app.dismissed_update_version =
                                                Some(upd.version.clone());
                                        }
                                    });
                                });
                                ui.horizontal(|ui| {
                                    ui.add_space(19.0);
                                    if app.is_updating_app {
                                        ui.spinner();
                                        ui.label(
                                            RichText::new("Installing update...")
                                                .size(11.5)
                                                .color(secondary_text(dark)),
                                        );
                                    } else {
                                        if ui
                                            .small_button("Update & Restart")
                                            .on_hover_text(
                                                "Download update silently, verify SHA-256, and relaunch",
                                            )
                                            .clicked()
                                        {
                                            app.start_download_and_install_update(upd.clone());
                                        }
                                        if ui
                                            .small_button("Details")
                                            .on_hover_text("Open About & Updates in Settings")
                                            .clicked()
                                        {
                                            app.settings_tab = SettingsTab::About;
                                            app.active_page = ActivePage::Settings;
                                        }
                                    }
                                });
                            });
                        });
                }

                if has_error {
                    let err_txt = app.error_message.clone();
                    egui::Frame::NONE
                        .fill(if dark {
                            Color32::from_rgb(38, 18, 22)
                        } else {
                            Color32::from_rgb(254, 240, 240)
                        })
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(215, 70, 70)))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(egui::Margin::symmetric(11, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (ir, _) =
                                    ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                draw_icon(ui.painter(), ir, IconKind::Warning, danger_text());
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(err_txt)
                                            .size(12.0)
                                            .color(danger_text()),
                                    )
                                    .wrap(),
                                );
                                if ui
                                    .small_button("Logs")
                                    .on_hover_text("Open Crash Logs")
                                    .clicked()
                                {
                                    app.refresh_diagnostics();
                                    app.scroll_to_crash_logs = true;
                                    app.active_page = ActivePage::Settings;
                                    app.error_message.clear();
                                }
                                if icon_button_sized(
                                    ui,
                                    IconKind::Close,
                                    true,
                                    None,
                                    "Dismiss",
                                    18.0,
                                )
                                .clicked()
                                {
                                    app.error_message.clear();
                                }
                            });
                        });
                }

                if has_obs_toast {
                    let obs_txt = app.obs_toast_message.clone();
                    let info_blue = accent_color(dark);
                    egui::Frame::NONE
                        .fill(if dark {
                            Color32::from_rgb(18, 28, 42)
                        } else {
                            Color32::from_rgb(236, 245, 255)
                        })
                        .stroke(Stroke::new(1.0_f32, info_blue))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(egui::Margin::symmetric(11, 8))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 6.0;
                                ui.horizontal(|ui| {
                                    let (ir, _) =
                                        ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                    draw_icon(ui.painter(), ir, IconKind::ObsCapture, info_blue);
                                    let text_w = (ui.available_width() - 26.0).max(180.0);
                                    ui.allocate_ui(Vec2::new(text_w, 0.0), |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(obs_txt).size(12.0).color(if dark {
                                                    Color32::from_rgb(205, 228, 255)
                                                } else {
                                                    Color32::from_rgb(18, 72, 130)
                                                }),
                                            )
                                            .wrap(),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if icon_button_sized(
                                            ui,
                                            IconKind::Close,
                                            true,
                                            None,
                                            "Dismiss",
                                            18.0,
                                        )
                                        .clicked()
                                        {
                                            app.obs_toast_message.clear();
                                            app.obs_toast_expires_at = None;
                                        }
                                    });
                                });
                                ui.horizontal(|ui| {
                                    ui.add_space(19.0);
                                    if ui
                                        .small_button("Guide")
                                        .on_hover_text("Open OBS Capture Setup")
                                        .clicked()
                                    {
                                        app.obs_help_dialog_open = true;
                                        app.obs_toast_message.clear();
                                        app.obs_toast_expires_at = None;
                                    }
                                    if ui
                                        .small_button("Turn off")
                                        .on_hover_text(
                                            "Hide OBS toast and OBS Tip buttons (re-enable anytime in Settings)",
                                        )
                                        .clicked()
                                    {
                                        app.disable_obs_tips(ctx);
                                    }
                                });
                            });
                        });
                }

                if has_status {
                    let msg_txt = app.status_message.clone();
                    let ok_green = Color32::from_rgb(55, 185, 118);
                    egui::Frame::NONE
                        .fill(if dark {
                            Color32::from_rgb(20, 29, 26)
                        } else {
                            Color32::from_rgb(238, 250, 243)
                        })
                        .stroke(Stroke::new(1.0_f32, ok_green))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(egui::Margin::symmetric(11, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (dot_r, _) =
                                    ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                ui.painter().circle_filled(dot_r.center(), 3.5, ok_green);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(msg_txt).size(12.0).color(if dark {
                                            Color32::from_rgb(168, 238, 198)
                                        } else {
                                            Color32::from_rgb(18, 120, 68)
                                        }),
                                    )
                                    .wrap(),
                                );
                                if icon_button_sized(
                                    ui,
                                    IconKind::Close,
                                    true,
                                    None,
                                    "Dismiss",
                                    18.0,
                                )
                                .clicked()
                                {
                                    app.status_message.clear();
                                }
                            });
                        });
                }
            });
        });
}
