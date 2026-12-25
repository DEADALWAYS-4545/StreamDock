use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use crate::app::{HomeAction, StreamDockApp};
use crate::crash_log::CrashLogService;
use crate::models::{AppModel, FolderModel};
use crate::theme::{
    accent_color, card_fill, card_hover_fill, card_stroke, danger_text, parse_hex_color,
    primary_fill, secondary_text, toolbar_fill,
};
use crate::ui_icons::{
    draw_dashed_rounded_rect, draw_icon, icon_button, icon_pill_button, IconKind,
};

const CARD_GAP: f32 = 16.0;

pub fn render_home(app: &mut StreamDockApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let dark = app.is_dark;
    let mut actions: Vec<HomeAction> = Vec::new();

    // Keyboard shortcuts
    if !app.any_modal_or_overlay_open() {
        let (
            open_search,
            add_app,
            new_folder,
            open_ext,
            toggle_sm,
            open_settings,
            open_clear_data,
            refresh_lib,
            esc,
        ) = ctx.input(|i| {
            let ctrl = i.modifiers.ctrl && !i.modifiers.alt;
            let shift = i.modifiers.shift;
            let plain = !i.modifiers.ctrl && !i.modifiers.alt && !shift;
            (
                ctrl && !shift
                    && (i.key_pressed(egui::Key::F)
                        || i.key_pressed(egui::Key::K)
                        || i.key_pressed(egui::Key::E)),
                ctrl && !shift && i.key_pressed(egui::Key::N),
                ctrl && shift && i.key_pressed(egui::Key::N),
                ctrl && shift && (i.key_pressed(egui::Key::E) || i.key_pressed(egui::Key::X)),
                ctrl && shift && i.key_pressed(egui::Key::M),
                ctrl && !shift && i.key_pressed(egui::Key::Comma),
                ctrl && shift && i.key_pressed(egui::Key::Delete),
                (plain && i.key_pressed(egui::Key::F5)) || (ctrl && !shift && i.key_pressed(egui::Key::R)),
                i.key_pressed(egui::Key::Escape),
            )
        });

        if open_search {
            app.home_search_open = true;
            app.focus_home_search = true;
        }
        if add_app {
            actions.push(HomeAction::AddApp {
                initial_url: None,
                folder_id: app.current_folder_id.clone(),
            });
        }
        if new_folder {
            actions.push(HomeAction::OpenCreateFolder);
        }
        if open_ext {
            actions.push(HomeAction::OpenExtensions);
        }
        if toggle_sm {
            actions.push(HomeAction::ToggleStreamerMode);
        }
        if open_settings {
            actions.push(HomeAction::OpenSettings);
        }
        if open_clear_data {
            app.refresh_diagnostics();
            app.scroll_to_crash_logs = false;
            app.scroll_to_privacy = true;
            app.active_page = crate::app::ActivePage::Settings;
        }
        if refresh_lib {
            app.reload_library();
        }
        if esc {
            if app.current_folder_id.is_some() {
                actions.push(HomeAction::GoBackFromFolder);
            } else if app.home_search_open || !app.search_query.is_empty() {
                app.search_query.clear();
                app.home_search_open = false;
            }
        }
    }

    // Smooth soft radial atmospheric glow in dark mode (multi-ring falloff so no hard arc edge)
    if dark {
        let screen = ui.max_rect();
        let center = Pos2::new(screen.left() + screen.width() * 0.28, screen.top() + 120.0);
        for step in 1..=8 {
            let radius = screen.width() * (0.14 + step as f32 * 0.085);
            ui.painter().circle_filled(
                center,
                radius,
                Color32::from_rgba_unmultiplied(18, 45, 86, 3),
            );
        }
    }

    // Top Navigation Toolbar (aligned pill/icon controls on 28px horizontal padding)
    egui::Frame::NONE
        .fill(toolbar_fill(dark))
        .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
        .inner_margin(egui::Margin::symmetric(28, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                // Animated Expandable Pill Search Bar: circular button -> full pill with sliding right circle & spinner
                if app.settings.show_search_bar {
                    let pill_h = 34.0_f32;
                    let radius_u8 = 17u8;
                    let max_w = (ui.available_width() - 360.0).clamp(240.0, 340.0);
                    let anim_t = app.home_search_anim.clamp(0.0, 1.0);
                    let cur_w = pill_h + (max_w - pill_h) * anim_t;

                    let (search_rect, pill_bg_resp) = ui.allocate_exact_size(
                        Vec2::new(cur_w, pill_h),
                        Sense::hover(),
                    );

                    // Circular search/spinner button always anchored to the right edge of the pill
                    let circle_rect = Rect::from_min_size(
                        Pos2::new(search_rect.right() - pill_h, search_rect.top()),
                        Vec2::splat(pill_h),
                    );
                    let circle_resp = ui.interact(
                        circle_rect,
                        egui::Id::new("home_search_circle_btn"),
                        Sense::click(),
                    );

                    let expanded = app.home_search_open || !app.search_query.is_empty();
                    let hovered = circle_resp.hovered() || (!expanded && pill_bg_resp.hovered());
                    let border_col = if expanded || hovered {
                        accent_color(dark)
                    } else {
                        card_stroke(dark)
                    };

                    // Outer fully-rounded pill shell
                    ui.painter().rect(
                        search_rect,
                        CornerRadius::same(radius_u8),
                        if !expanded && hovered {
                            card_hover_fill(dark)
                        } else {
                            card_fill(dark)
                        },
                        Stroke::new(1.0_f32 + 0.35_f32 * anim_t, border_col),
                        egui::StrokeKind::Inside,
                    );

                    // Inner sliding circle backdrop when expanded
                    if anim_t > 0.05 {
                        let inner_circle = circle_rect.shrink(3.0);
                        ui.painter().circle_filled(
                            inner_circle.center(),
                            inner_circle.width() * 0.5,
                            if circle_resp.hovered() {
                                card_hover_fill(dark)
                            } else {
                                Color32::from_rgba_unmultiplied(
                                    accent_color(dark).r(),
                                    accent_color(dark).g(),
                                    accent_color(dark).b(),
                                    ((if dark { 28.0 } else { 22.0 }) * anim_t) as u8,
                                )
                            },
                        );
                    }

                    // Magnifying glass <-> Orbiting loading spinner inside the sliding right circle
                    let is_typing = app
                        .home_search_typing_until
                        .map(|t| t > std::time::Instant::now())
                        .unwrap_or(false);
                    let spinner_t = ctx.animate_bool_with_time(
                        egui::Id::new("home_search_spinner_blend"),
                        is_typing,
                        0.15,
                    );
                    if spinner_t > 0.02 {
                        ctx.request_repaint();
                    }

                    let icon_col = if expanded || hovered {
                        accent_color(dark)
                    } else {
                        ui.visuals().strong_text_color()
                    };

                    if spinner_t < 0.98 {
                        let glass_alpha = 1.0 - spinner_t;
                        draw_icon(
                            ui.painter(),
                            Rect::from_center_size(circle_rect.center(), Vec2::splat(14.5)),
                            IconKind::Search,
                            icon_col.gamma_multiply(glass_alpha),
                        );
                    }
                    if spinner_t > 0.02 {
                        let time = ctx.input(|i| i.time) as f32;
                        let angle0 = time * 7.2;
                        let sweep = std::f32::consts::TAU * 0.68;
                        let r = 6.5_f32;
                        let spin_col = accent_color(dark).gamma_multiply(spinner_t);
                        let spin_stroke = Stroke::new(1.8_f32, spin_col);
                        let pts: Vec<Pos2> = (0..=14)
                            .map(|k| {
                                let a = angle0 + (k as f32 / 14.0) * sweep;
                                Pos2::new(
                                    circle_rect.center().x + a.cos() * r,
                                    circle_rect.center().y + a.sin() * r,
                                )
                            })
                            .collect();
                        for w in pts.windows(2) {
                            ui.painter().line_segment([w[0], w[1]], spin_stroke);
                        }
                    }

                    if circle_resp
                        .clone()
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(if expanded {
                            "Search applications"
                        } else {
                            "Search applications (Ctrl+F)"
                        })
                        .clicked()
                    {
                        if !expanded {
                            app.home_search_open = true;
                            app.focus_home_search = true;
                        } else if !app.search_query.trim().is_empty() {
                            if let Some(first) =
                                app.search_ranked_apps(&app.search_query).into_iter().next()
                            {
                                actions.push(HomeAction::LaunchApp(first));
                            }
                        } else {
                            app.focus_home_search = true;
                        }
                    }

                    // Expanding text field & blinking vertical cursor inside clipped pill area
                    if anim_t > 0.18 && cur_w > 78.0 {
                        let clear_reserve = if app.search_query.is_empty() { 4.0 } else { 24.0 };
                        let input_area = Rect::from_min_max(
                            Pos2::new(search_rect.left() + 15.0, search_rect.top() + 2.0),
                            Pos2::new(
                                (circle_rect.left() - clear_reserve).max(search_rect.left() + 24.0),
                                search_rect.bottom() - 2.0,
                            ),
                        );

                        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(input_area), |ui| {
                            ui.set_clip_rect(input_area);
                            ui.visuals_mut().text_cursor.stroke =
                                Stroke::new(1.5_f32, accent_color(dark));
                            ui.horizontal_centered(|ui| {
                                let resp = ui.add_sized(
                                    Vec2::new(input_area.width(), 22.0),
                                    egui::TextEdit::singleline(&mut app.search_query)
                                        .frame(false)
                                        .hint_text("Search apps or URLs..."),
                                );
                                if app.focus_home_search {
                                    resp.request_focus();
                                    if let Some(mut state) =
                                        egui::TextEdit::load_state(&ctx, resp.id)
                                    {
                                        let len = app.search_query.chars().count();
                                        state.cursor.set_char_range(Some(
                                            egui::text::CCursorRange::two(
                                                egui::text::CCursor::new(0),
                                                egui::text::CCursor::new(len),
                                            ),
                                        ));
                                        state.store(&ctx, resp.id);
                                    }
                                    app.focus_home_search = false;
                                }
                                if resp.changed() {
                                    app.home_search_typing_until = Some(
                                        std::time::Instant::now()
                                            + std::time::Duration::from_millis(320),
                                    );
                                }
                                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    if let Some(first) =
                                        app.search_ranked_apps(&app.search_query).into_iter().next()
                                    {
                                        actions.push(HomeAction::LaunchApp(first));
                                    }
                                } else if resp.lost_focus() && app.search_query.trim().is_empty() {
                                    app.home_search_open = false;
                                }
                            });
                        });

                        // Subtle clear '✕' button to the left of the sliding circle when query is non-empty
                        if !app.search_query.is_empty() {
                            let clear_rect = Rect::from_center_size(
                                Pos2::new(circle_rect.left() - 12.0, search_rect.center().y),
                                Vec2::splat(18.0),
                            );
                            let c_resp = ui.interact(
                                clear_rect,
                                egui::Id::new("home_search_clear_btn"),
                                Sense::click(),
                            );
                            draw_icon(
                                ui.painter(),
                                Rect::from_center_size(clear_rect.center(), Vec2::splat(10.0)),
                                IconKind::Close,
                                if c_resp.hovered() {
                                    ui.visuals().strong_text_color()
                                } else {
                                    secondary_text(dark)
                                },
                            );
                            if c_resp
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text("Clear search (Esc)")
                                .clicked()
                            {
                                app.search_query.clear();
                                app.home_search_typing_until = None;
                                app.focus_home_search = true;
                            }
                        }

                        // Click anywhere outside the pill while input is empty -> collapse cleanly
                        if expanded
                            && app.search_query.trim().is_empty()
                            && ctx.input(|i| i.pointer.any_pressed())
                        {
                            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                                if !search_rect.contains(pos) {
                                    app.home_search_open = false;
                                }
                            }
                        }
                    }
                }

                // Right Cluster: Add Application, Crash Logs, Settings (Sort moved into Applications section)
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, IconKind::Settings, true, "Settings & Preferences").clicked()
                    {
                        actions.push(HomeAction::OpenSettings);
                    }

                    // Crash Logs badge pill
                    let (crashes, errors, _) = CrashLogService::shared().counts();
                    let alert_count = crashes + errors;
                    let crash_label = if alert_count > 0 {
                        format!("Crash Logs ({alert_count})")
                    } else {
                        "Crash Logs".to_string()
                    };
                    let crash_resp = icon_pill_button(
                        ui,
                        IconKind::Warning,
                        &crash_label,
                        if alert_count > 0 {
                            Some(Color32::from_rgba_unmultiplied(220, 60, 60, 32))
                        } else {
                            None
                        },
                        if alert_count > 0 {
                            Some(danger_text())
                        } else {
                            None
                        },
                        if alert_count > 0 {
                            Some(Color32::from_rgb(215, 70, 70))
                        } else {
                            None
                        },
                    )
                    .on_hover_text("Open Crash Logs & Diagnostics");
                    if crash_resp.clicked() {
                        actions.push(HomeAction::OpenCrashLogs);
                    }

                    // Extensions manager button
                    let enabled_exts = app.extensions.iter().filter(|e| e.is_enabled).count();
                    let ext_label = if enabled_exts > 0 {
                        format!("Extensions ({enabled_exts})")
                    } else {
                        "Extensions".to_string()
                    };
                    if icon_pill_button(ui, IconKind::Puzzle, &ext_label, None, None, None)
                        .on_hover_text("Add or manage Chromium/WebView2 browser extensions")
                        .clicked()
                    {
                        actions.push(HomeAction::OpenExtensions);
                    }

                    // Global Streamer Mode toggle button on Home top bar
                    let streamer_on = app.settings.global_streamer_mode;
                    let (sm_icon, sm_label, sm_fill, sm_fg, sm_stroke) = if streamer_on {
                        (
                            IconKind::Lock,
                            "Streamer Mode: ON",
                            Some(Color32::from_rgba_unmultiplied(32, 175, 110, 36)),
                            Some(if dark {
                                Color32::from_rgb(95, 220, 150)
                            } else {
                                Color32::from_rgb(18, 130, 72)
                            }),
                            Some(Color32::from_rgb(55, 185, 118)),
                        )
                    } else {
                        (
                            IconKind::Unlock,
                            "Streamer Mode: OFF",
                            None,
                            None,
                            None,
                        )
                    };
                    if icon_pill_button(ui, sm_icon, sm_label, sm_fill, sm_fg, sm_stroke)
                        .on_hover_text("Toggle global anti-doxing Streamer Mode protections")
                        .clicked()
                    {
                        actions.push(HomeAction::ToggleStreamerMode);
                    }

                    // OBS Capture setup guide button (controlled by show_obs_streamer_toast)
                    if app.settings.show_obs_streamer_toast
                        && icon_pill_button(
                            ui,
                            IconKind::ObsCapture,
                            "OBS Tip",
                            None,
                            None,
                            None,
                        )
                        .on_hover_text("OBS Studio Window Capture setup (Windows 10 1903+)")
                        .clicked()
                    {
                        actions.push(HomeAction::OpenObsHelp);
                    }

                    // Primary "+ Add Application" button
                    let add_resp = icon_pill_button(
                        ui,
                        IconKind::Plus,
                        "Add Application",
                        Some(primary_fill(dark)),
                        Some(Color32::WHITE),
                        Some(primary_fill(dark)),
                    )
                    .on_hover_text("Add Application (Ctrl+N)");
                    if add_resp.clicked() {
                        actions.push(HomeAction::AddApp {
                            initial_url: None,
                            folder_id: app.current_folder_id.clone(),
                        });
                    }
                });
            });
        });

    // Main Scrollable Workspace — STRICTLY LEFT-ALIGNED
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Frame::NONE
                .inner_margin(egui::Margin::symmetric(28, 22))
                .show(ui, |ui| {
                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                        ui.set_width(ui.available_width());

                        let is_searching = !app.search_query.trim().is_empty();

                        if is_searching {
                            let results = app.search_ranked_apps(&app.search_query);
                            if results.is_empty() {
                                render_search_empty_state(ui, &app.search_query, dark, &mut actions);
                            } else {
                                section_header(ui, "Search Results", results.len(), dark);
                                ui.add_space(12.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::splat(CARD_GAP);
                                    for item in results {
                                        render_app_card(app, ui, &ctx, &item, false, &mut actions);
                                    }
                                });
                            }
                            return;
                        }

                        if app.apps.is_empty() && app.folders.is_empty() {
                            render_empty_workspace(ui, dark, &mut actions);
                            return;
                        }

                        // 1. Recently Used (wide cards with glowing left-edge bar)
                        if app.settings.show_recently_used {
                            let mut recent: Vec<AppModel> = app
                                .apps
                                .iter()
                                .filter(|a| a.last_launched.is_some())
                                .cloned()
                                .collect();
                            recent.sort_by(|a, b| b.last_launched.cmp(&a.last_launched));
                            recent.truncate(app.settings.recently_used_limit.max(1) as usize);

                            if !recent.is_empty() {
                                section_header(ui, "Recently Used", recent.len(), dark);
                                ui.add_space(12.0);
                                egui::ScrollArea::horizontal()
                                    .id_salt("recent_apps_scroll")
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::splat(CARD_GAP);
                                            for item in &recent {
                                                render_recent_card(
                                                    app,
                                                    ui,
                                                    &ctx,
                                                    item,
                                                    &mut actions,
                                                );
                                            }
                                        });
                                    });
                                ui.add_space(26.0);
                            }
                        }

                        // 2. Pinned Apps
                        if app.settings.show_pinned_apps {
                            let mut pinned: Vec<AppModel> =
                                app.apps.iter().filter(|a| a.is_pinned).cloned().collect();
                            pinned.sort_by_key(|a| a.pinned_order_index.unwrap_or(i32::MAX));

                            if !pinned.is_empty() {
                                section_header(ui, "Pinned Apps", pinned.len(), dark);
                                ui.add_space(12.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::splat(CARD_GAP);
                                    for item in &pinned {
                                        render_app_card(app, ui, &ctx, item, false, &mut actions);
                                    }
                                });
                                ui.add_space(26.0);
                            }
                        }

                        // 3. Folders (leading dashed '+' tile + Android app-group tiles)
                        section_header(ui, "Folders", app.folders.len(), dark);
                        ui.add_space(12.0);
                        let folders_clone = app.folders.clone();
                        let open_folder_id = app.current_folder_id.clone();
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(CARD_GAP);
                            // Leading '+' dashed folder squircle matching the 112px column width & squircle height
                            ui.allocate_ui_with_layout(
                                Vec2::new(112.0, 152.0),
                                Layout::top_down(Align::Center),
                                |ui| {
                                    if render_dashed_add_tile(
                                        ui,
                                        Vec2::new(112.0, 112.0),
                                        "",
                                        "Create New Folder",
                                        dark,
                                    )
                                    .clicked()
                                    {
                                        actions.push(HomeAction::OpenCreateFolder);
                                    }
                                },
                            );
                            for folder in &folders_clone {
                                let is_selected = open_folder_id
                                    .as_deref()
                                    .map(|id| id.eq_ignore_ascii_case(&folder.id))
                                    .unwrap_or(false);
                                render_folder_group(
                                    app,
                                    ui,
                                    &ctx,
                                    folder,
                                    is_selected,
                                    &mut actions,
                                );
                            }
                        });
                        ui.add_space(26.0);

                        // 4. Applications (leading dashed '+ Add Application' tile + hero image cards)
                        let root_refs: Vec<&AppModel> =
                            app.apps.iter().filter(|a| a.folder_id.is_none()).collect();
                        let sorted_roots: Vec<AppModel> =
                            app.sorted_apps(root_refs).into_iter().cloned().collect();
                        let card_size = app_card_size(&app.settings.card_size);
                        ui.horizontal(|ui| {
                            section_header(ui, "Applications", sorted_roots.len(), dark);
                            ui.add_space(12.0);
                            let sort_label = match app.settings.sort_mode.as_str() {
                                "RecentlyUsed" => "Recently Used",
                                "MostUsed" => "Most Used",
                                "LastAdded" => "Last Added",
                                other => other,
                            };
                            ui.scope(|ui| {
                                ui.spacing_mut().interact_size.y = 26.0;
                                ui.spacing_mut().button_padding = egui::vec2(10.0, 4.0);
                                egui::ComboBox::from_id_salt("home_sort_combo")
                                    .selected_text(format!("Sort: {sort_label}"))
                                    .height(26.0)
                                    .width(154.0)
                                    .show_ui(ui, |ui| {
                                        for (key, label) in [
                                            ("Manual", "Manual"),
                                            ("Alphabetical", "Alphabetical (A–Z)"),
                                            ("RecentlyUsed", "Recently Used"),
                                            ("MostUsed", "Most Used"),
                                            ("LastAdded", "Last Added"),
                                        ] {
                                            if ui
                                                .selectable_label(app.settings.sort_mode == key, label)
                                                .clicked()
                                            {
                                                actions.push(HomeAction::SetSortMode(key.to_string()));
                                            }
                                        }
                                        ui.separator();
                                        if ui.button("Reset Home Layout").clicked() {
                                            actions.push(HomeAction::ResetHomeLayout);
                                        }
                                    });
                            });
                            if app.settings.sort_mode == "Manual" && sorted_roots.len() > 1 {
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new("Drag cards to reorder")
                                        .size(12.0)
                                        .color(secondary_text(dark)),
                                );
                            }
                        });
                        ui.add_space(12.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(CARD_GAP);
                            if render_dashed_add_tile(
                                ui,
                                card_size,
                                "Add Application",
                                "Add New Application (Ctrl+N)",
                                dark,
                            )
                            .clicked()
                            {
                                actions.push(HomeAction::AddApp {
                                    initial_url: None,
                                    folder_id: None,
                                });
                            }
                            for item in &sorted_roots {
                                render_app_card(app, ui, &ctx, item, true, &mut actions);
                            }
                        });
                    });
                });
        });

    // Floating Drag-and-Drop Ghost Preview while reordering cards
    if let Some(drag_id) = app.dragging_app_id.clone() {
        if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
            if let Some(dragged_app) = app.apps.iter().find(|a| a.id == drag_id).cloned() {
                egui::Area::new(egui::Id::new("home_drag_ghost"))
                    .fixed_pos(pos + Vec2::new(14.0, 14.0))
                    .order(egui::Order::Tooltip)
                    .interactable(false)
                    .show(&ctx, |ui| {
                        egui::Frame::popup(ui.style())
                            .fill(card_fill(dark))
                            .stroke(Stroke::new(1.5_f32, accent_color(dark)))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if let Some(tex) =
                                        app.get_icon_texture(&ctx, &dragged_app.icon_path)
                                    {
                                        ui.image((tex.id(), Vec2::splat(22.0)));
                                    }
                                    ui.label(RichText::new(&dragged_app.display_name).strong());
                                });
                            });
                    });
            }
        }
        if ctx.input(|i| i.pointer.any_released()) {
            app.dragging_app_id = None;
        }
    }

    // Floating Frosted Folder Overlay Popup (matches `Dailies` popup in mockup!)
    if let Some(folder_id) = app.current_folder_id.clone() {
        if app.search_query.trim().is_empty() {
            render_folder_popup(app, &ctx, &folder_id, &mut actions);
        }
    }

    for act in actions {
        app.handle_home_action(act, &ctx);
    }
}

fn app_card_size(card_size: &str) -> Vec2 {
    match card_size {
        "Small" => Vec2::new(186.0, 212.0),
        "Large" => Vec2::new(236.0, 260.0),
        _ => Vec2::new(210.0, 234.0),
    }
}

fn section_header(ui: &mut egui::Ui, title: &str, count: usize, dark: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(18.0).strong());
        ui.add_space(6.0);
        egui::Frame::NONE
            .fill(card_fill(dark))
            .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(count.to_string())
                        .size(11.0)
                        .color(secondary_text(dark)),
                );
            });
    });
}

/// Dashed translucent "+" placeholder tile used at the start of Folders, Applications, and inside Folder popups.
fn render_dashed_add_tile(
    ui: &mut egui::Ui,
    size: Vec2,
    label: &str,
    tooltip: &str,
    dark: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hovered = resp.hovered();

    let bg = if dark {
        if hovered {
            Color32::from_rgb(28, 35, 50)
        } else {
            Color32::from_rgb(19, 24, 34)
        }
    } else if hovered {
        Color32::from_rgb(236, 241, 250)
    } else {
        Color32::from_rgb(246, 248, 252)
    };
    let border_col = if hovered {
        accent_color(dark)
    } else if dark {
        Color32::from_rgb(60, 70, 92)
    } else {
        Color32::from_rgb(195, 202, 218)
    };

    ui.painter().rect_filled(rect, CornerRadius::same(14), bg);
    draw_dashed_rounded_rect(
        ui.painter(),
        rect.shrink(1.0),
        14.0,
        Stroke::new(1.25_f32, border_col),
    );

    let plus_y = if label.is_empty() {
        rect.center().y
    } else {
        rect.center().y - 12.0
    };
    draw_icon(
        ui.painter(),
        Rect::from_center_size(Pos2::new(rect.center().x, plus_y), Vec2::splat(20.0)),
        IconKind::Plus,
        accent_color(dark),
    );

    if !label.is_empty() {
        ui.painter().text(
            Pos2::new(rect.center().x, plus_y + 24.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(12.5),
            if hovered {
                ui.visuals().strong_text_color()
            } else {
                secondary_text(dark)
            },
        );
    }

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Floating frosted-glass Folder popup matching the centered `Dailies` popup in the design.
fn render_folder_popup(
    app: &mut StreamDockApp,
    ctx: &egui::Context,
    folder_id: &str,
    actions: &mut Vec<HomeAction>,
) {
    let dark = app.is_dark;
    let folder = app
        .folders
        .iter()
        .find(|f| f.id.eq_ignore_ascii_case(folder_id))
        .cloned();

    let Some(folder) = folder else {
        app.current_folder_id = None;
        return;
    };

    // Subtle dim scrim behind floating folder popup
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("folder_popup_scrim"))
        .fixed_pos(screen.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            let (rect, scrim_resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(
                rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(6, 9, 15, if dark { 120 } else { 70 }),
            );
            if scrim_resp.clicked() && !app.any_modal_or_overlay_open() {
                actions.push(HomeAction::GoBackFromFolder);
            }
        });

    egui::Area::new(egui::Id::new("folder_popup_card"))
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(if dark {
                    Color32::from_rgb(26, 32, 46)
                } else {
                    Color32::from_rgb(252, 253, 255)
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if dark {
                        Color32::from_rgb(64, 76, 102)
                    } else {
                        card_stroke(dark)
                    },
                ))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(egui::Margin::same(22))
                .show(ui, |ui| {
                    ui.set_width(396.0);

                    // Header: Title + Rename Pencil icon on left, Trash & Close on right
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&folder.name).size(19.0).strong());
                        if icon_button(ui, IconKind::Edit, true, "Rename Folder").clicked() {
                            actions.push(HomeAction::OpenRenameFolder(folder.clone()));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button(ui, IconKind::Close, true, "Close Folder (Esc)")
                                .clicked()
                            {
                                actions.push(HomeAction::GoBackFromFolder);
                            }
                            if icon_button(ui, IconKind::Trash, true, "Delete Folder").clicked() {
                                actions.push(HomeAction::PromptDeleteFolder(folder.clone()));
                            }
                        });
                    });
                    let count_str = if folder.apps.len() == 1 {
                        "1 app".to_string()
                    } else {
                        format!("{} apps", folder.apps.len())
                    };
                    ui.label(
                        RichText::new(count_str)
                            .size(12.5)
                            .color(secondary_text(dark)),
                    );

                    ui.add_space(16.0);

                    let apps_refs: Vec<&AppModel> = folder.apps.iter().collect();
                    let sorted: Vec<AppModel> = app.sorted_apps(apps_refs).into_iter().cloned().collect();

                    egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(14.0, 16.0);
                            for item in &sorted {
                                let (rect, resp) =
                                    ui.allocate_exact_size(Vec2::new(118.0, 114.0), Sense::click());
                                let hovered = resp.hovered();
                                if hovered {
                                    ui.painter().rect_filled(
                                        rect,
                                        CornerRadius::same(12),
                                        card_hover_fill(dark),
                                    );
                                }
                                let icon_rect = Rect::from_center_size(
                                    Pos2::new(rect.center().x, rect.top() + 34.0),
                                    Vec2::splat(50.0),
                                );
                                let brand_col = parse_hex_color(&item.accent_color_hex)
                                    .unwrap_or_else(|| accent_color(dark));
                                ui.painter().rect(
                                    icon_rect.expand(3.0),
                                    CornerRadius::same(13),
                                    card_fill(dark),
                                    Stroke::new(1.0_f32, card_stroke(dark)),
                                    egui::StrokeKind::Inside,
                                );
                                if let Some(tex) = app.get_icon_texture(ctx, &item.icon_path) {
                                    egui::Image::from_texture(&tex)
                                        .corner_radius(CornerRadius::same(10))
                                        .paint_at(ui, icon_rect);
                                } else {
                                    ui.painter().rect_filled(
                                        icon_rect,
                                        CornerRadius::same(10),
                                        brand_col,
                                    );
                                    ui.painter().text(
                                        icon_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        item.monogram(),
                                        egui::FontId::proportional(20.0),
                                        Color32::WHITE,
                                    );
                                }

                                ui.painter().text(
                                    Pos2::new(rect.center().x, icon_rect.bottom() + 18.0),
                                    egui::Align2::CENTER_CENTER,
                                    truncate_label(&item.display_name, 14),
                                    egui::FontId::proportional(13.0),
                                    ui.visuals().strong_text_color(),
                                );
                                ui.painter().text(
                                    Pos2::new(rect.center().x, rect.bottom() - 12.0),
                                    egui::Align2::CENTER_CENTER,
                                    truncate_label(&item.friendly_host(), 16),
                                    egui::FontId::proportional(10.5),
                                    secondary_text(dark),
                                );

                                if resp.clicked() {
                                    actions.push(HomeAction::LaunchApp(item.clone()));
                                }
                                let resp = resp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(format!("{}\n{}", item.display_name, item.original_url));
                                attach_app_context_menu(resp, item, actions);
                            }

                            // Trailing dashed "+ Add App" slot inside the folder popup
                            let add_slot = render_dashed_add_tile(
                                ui,
                                Vec2::new(118.0, 114.0),
                                "Add App",
                                "Add Application to this Folder",
                                dark,
                            );
                            if add_slot.clicked() {
                                actions.push(HomeAction::AddApp {
                                    initial_url: None,
                                    folder_id: Some(folder.id.clone()),
                                });
                            }
                        });
                    });
                });
        });
}

/// Wide horizontal Recent card with glowing colored left accent bar matching the mockup.
fn render_recent_card(
    app: &mut StreamDockApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    item: &AppModel,
    actions: &mut Vec<HomeAction>,
) {
    let dark = app.is_dark;
    let size = Vec2::new(266.0, 78.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hovered = response.hovered();

    let brand_col = parse_hex_color(&item.accent_color_hex).unwrap_or_else(|| accent_color(dark));
    let bg = if hovered {
        card_hover_fill(dark)
    } else {
        card_fill(dark)
    };
    let border = if hovered {
        brand_col.gamma_multiply(0.9)
    } else {
        card_stroke(dark)
    };

    ui.painter().rect(
        rect,
        CornerRadius::same(13),
        bg,
        Stroke::new(if hovered { 1.25_f32 } else { 1.0_f32 }, border),
        egui::StrokeKind::Inside,
    );

    // Glowing left vertical accent strip
    let accent_bar = Rect::from_min_size(
        Pos2::new(rect.left() + 1.0, rect.top() + 3.0),
        Vec2::new(4.0, rect.height() - 6.0),
    );
    ui.painter().rect_filled(
        accent_bar,
        CornerRadius {
            nw: 10,
            ne: 2,
            sw: 10,
            se: 2,
        },
        brand_col,
    );

    let icon_rect =
        Rect::from_center_size(Pos2::new(rect.left() + 40.0, rect.center().y), Vec2::splat(42.0));
    let icon_frame = icon_rect.expand(4.0);
    ui.painter().rect(
        icon_frame,
        CornerRadius::same(11),
        toolbar_fill(dark),
        Stroke::new(1.0_f32, card_stroke(dark)),
        egui::StrokeKind::Inside,
    );
    if let Some(tex) = app.get_icon_texture(ctx, &item.icon_path) {
        egui::Image::from_texture(&tex)
            .corner_radius(CornerRadius::same(8))
            .paint_at(ui, icon_rect);
    } else {
        ui.painter()
            .rect_filled(icon_rect, CornerRadius::same(8), brand_col);
        ui.painter().text(
            icon_rect.center(),
            egui::Align2::CENTER_CENTER,
            item.monogram(),
            egui::FontId::proportional(17.0),
            Color32::WHITE,
        );
    }

    let text_x = icon_frame.right() + 14.0;
    ui.painter().text(
        Pos2::new(text_x, rect.center().y - 9.0),
        egui::Align2::LEFT_CENTER,
        truncate_label(&item.display_name, 20),
        egui::FontId::proportional(14.0),
        ui.visuals().strong_text_color(),
    );
    ui.painter().text(
        Pos2::new(text_x, rect.center().y + 10.0),
        egui::Align2::LEFT_CENTER,
        truncate_label(&item.friendly_host(), 24),
        egui::FontId::proportional(11.5),
        secondary_text(dark),
    );

    if response.clicked() {
        actions.push(HomeAction::LaunchApp(item.clone()));
    }

    let resp = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{}\n{}", item.display_name, item.original_url));
    attach_app_context_menu(resp, item, actions);
}

/// Main Application Card: large top hero cover image, left-aligned icon (symbol/image only, no box/outline),
/// left-aligned title & domain, plus working App Settings button on bottom-right.
fn render_app_card(
    app: &mut StreamDockApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    item: &AppModel,
    allow_drag: bool,
    actions: &mut Vec<HomeAction>,
) {
    let dark = app.is_dark;
    let size = app_card_size(&app.settings.card_size);

    let sense = if allow_drag {
        Sense::click_and_drag()
    } else {
        Sense::click()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let settings_btn_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 24.0, rect.bottom() - 28.0),
        Vec2::splat(26.0),
    );

    let hover_pos = ctx.input(|i| i.pointer.hover_pos());
    let pointer_in_card = ui.rect_contains_pointer(rect);
    let pointer_on_settings = pointer_in_card
        && hover_pos
            .map(|p| settings_btn_rect.contains(p))
            .unwrap_or(false);
    let hovered = response.hovered() || pointer_in_card;

    let bg = if hovered {
        card_hover_fill(dark)
    } else {
        card_fill(dark)
    };
    let brand_col = parse_hex_color(&item.accent_color_hex).unwrap_or_else(|| accent_color(dark));
    let border = if hovered {
        brand_col.gamma_multiply(0.9)
    } else {
        card_stroke(dark)
    };

    if hovered {
        let shadow_rect = rect.expand(1.5).translate(Vec2::new(0.0, 2.5));
        ui.painter().rect_filled(
            shadow_rect,
            CornerRadius::same(14),
            Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 80 } else { 24 }),
        );
    }

    ui.painter().rect(
        rect,
        CornerRadius::same(13),
        bg,
        Stroke::new(if hovered { 1.25_f32 } else { 1.0_f32 }, border),
        egui::StrokeKind::Inside,
    );

    // Top Hero Cover Image Area (~49% height)
    let hero_h = (size.y * 0.49).round();
    let hero_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 1.0, rect.top() + 1.0),
        Vec2::new(rect.width() - 2.0, hero_h),
    );
    let top_corners = CornerRadius {
        nw: 12,
        ne: 12,
        sw: 0,
        se: 0,
    };

    let cover_tex = app.get_icon_texture(ctx, &item.cover_image_path);
    if let Some(cov) = cover_tex {
        let uv = aspect_fill_uv(&cov, hero_rect);
        egui::Image::from_texture(&cov)
            .uv(uv)
            .corner_radius(top_corners)
            .paint_at(ui, hero_rect);
    } else {
        let hero_bg = blend_color(bg, brand_col, if dark { 0.18 } else { 0.13 });
        let accent_band = blend_color(bg, brand_col, if dark { 0.28 } else { 0.20 });
        ui.painter().rect_filled(hero_rect, top_corners, hero_bg);
        ui.painter().rect_filled(
            Rect::from_min_size(hero_rect.min, Vec2::new(hero_rect.width(), 4.0)),
            top_corners,
            accent_band,
        );
    }

    ui.painter().line_segment(
        [
            Pos2::new(hero_rect.left(), hero_rect.bottom()),
            Pos2::new(hero_rect.right(), hero_rect.bottom()),
        ],
        Stroke::new(1.0_f32, card_stroke(dark).gamma_multiply(0.7)),
    );

    // Pin badge top-right when pinned
    if item.is_pinned {
        let pin_pill = Rect::from_min_size(
            Pos2::new(rect.right() - 32.0, rect.top() + 10.0),
            Vec2::splat(22.0),
        );
        ui.painter().rect_filled(
            pin_pill,
            CornerRadius::same(7),
            Color32::from_rgba_unmultiplied(14, 18, 28, 195),
        );
        draw_icon(
            ui.painter(),
            Rect::from_center_size(pin_pill.center(), Vec2::splat(11.0)),
            IconKind::Pin,
            accent_color(dark),
        );
    }

    // Left-Aligned Overlapping App Icon (pure symbol/image directly over the card & cover, NO outline/bg box)
    let icon_side = 50.0;
    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 16.0, hero_rect.bottom() - icon_side * 0.56),
        Vec2::splat(icon_side),
    );

    let tex = app.get_icon_texture(ctx, &item.icon_path);
    if let Some(tex) = tex {
        egui::Image::from_texture(&tex)
            .corner_radius(CornerRadius::same(11))
            .paint_at(ui, icon_rect);
    } else {
        ui.painter().text(
            icon_rect.center(),
            egui::Align2::CENTER_CENTER,
            item.monogram(),
            egui::FontId::proportional(28.0),
            brand_col,
        );
    }

    // Left-Aligned Title + Host
    if app.settings.show_app_names {
        let text_left = rect.left() + 16.0;
        let name = truncate_label(&item.display_name, 19);
        ui.painter().text(
            Pos2::new(text_left, icon_rect.bottom() + 22.0),
            egui::Align2::LEFT_CENTER,
            name,
            egui::FontId::proportional(14.5),
            ui.visuals().strong_text_color(),
        );
        let host = truncate_label(&item.friendly_host(), 20);
        ui.painter().text(
            Pos2::new(text_left, rect.bottom() - 26.0),
            egui::Align2::LEFT_CENTER,
            host,
            egui::FontId::proportional(11.5),
            secondary_text(dark),
        );
    }

    // Working App Settings button (gear) on bottom-right
    ui.painter().rect(
        settings_btn_rect,
        CornerRadius::same(7),
        if pointer_on_settings {
            card_stroke(dark)
        } else {
            toolbar_fill(dark)
        },
        Stroke::new(
            1.0_f32,
            if pointer_on_settings {
                accent_color(dark)
            } else {
                card_stroke(dark)
            },
        ),
        egui::StrokeKind::Inside,
    );
    draw_icon(
        ui.painter(),
        Rect::from_center_size(settings_btn_rect.center(), Vec2::splat(13.0)),
        IconKind::Settings,
        if pointer_on_settings {
            ui.visuals().strong_text_color()
        } else {
            secondary_text(dark)
        },
    );

    if allow_drag && response.drag_started() && !pointer_on_settings {
        app.dragging_app_id = Some(item.id.clone());
    }

    if allow_drag {
        if let Some(drag_id) = app.dragging_app_id.clone() {
            if drag_id == item.id {
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(13),
                    Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), 125),
                );
                draw_dashed_rounded_rect(
                    ui.painter(),
                    rect.shrink(1.0),
                    13.0,
                    Stroke::new(1.5_f32, accent_color(dark)),
                );
            } else if let Some(p) = hover_pos {
                if rect.contains(p) {
                    let insert_after = p.x >= rect.center().x;
                    let bar_x = if insert_after {
                        rect.right() + CARD_GAP * 0.5
                    } else {
                        rect.left() - CARD_GAP * 0.5
                    };
                    ui.painter().line_segment(
                        [
                            Pos2::new(bar_x, rect.top() + 8.0),
                            Pos2::new(bar_x, rect.bottom() - 8.0),
                        ],
                        Stroke::new(3.0_f32, accent_color(dark)),
                    );
                    if ctx.input(|i| i.pointer.any_released()) {
                        actions.push(HomeAction::ReorderApp {
                            dragged_id: drag_id,
                            target_id: item.id.clone(),
                            insert_after,
                        });
                        app.dragging_app_id = None;
                    }
                }
            }
        }
    }

    if response.clicked() && pointer_on_settings {
        actions.push(HomeAction::OpenEditApp(item.clone()));
    } else if response.clicked() && app.dragging_app_id.is_none() {
        actions.push(HomeAction::LaunchApp(item.clone()));
    }

    let hover_tip = if pointer_on_settings {
        format!("{} — App Settings", item.display_name)
    } else {
        format!("{}\n{}", item.display_name, item.original_url)
    };

    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(hover_tip);
    attach_app_context_menu(response, item, actions);
}

fn attach_app_context_menu(
    response: egui::Response,
    item: &AppModel,
    actions: &mut Vec<HomeAction>,
) {
    response.context_menu(|ui| {
        if ui.button("Open").clicked() {
            actions.push(HomeAction::LaunchApp(item.clone()));
            ui.close_menu();
        }
        if ui.button("App Settings").clicked() {
            actions.push(HomeAction::OpenEditApp(item.clone()));
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Copy URL").clicked() {
            actions.push(HomeAction::CopyUrl(item.clone()));
            ui.close_menu();
        }
        if ui.button("Refresh Metadata").clicked() {
            actions.push(HomeAction::RefreshMetadata(item.clone()));
            ui.close_menu();
        }
        ui.separator();
        let pin_txt = if item.is_pinned {
            "Unpin from Top"
        } else {
            "Pin to Top"
        };
        if ui.button(pin_txt).clicked() {
            actions.push(HomeAction::PinToggle(item.clone()));
            ui.close_menu();
        }
        if ui.button("Move to Folder...").clicked() {
            actions.push(HomeAction::OpenMoveToFolder(item.clone()));
            ui.close_menu();
        }
        if ui.button("Duplicate").clicked() {
            actions.push(HomeAction::DuplicateApp(item.clone()));
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Export App (.streamdockapp)").clicked() {
            actions.push(HomeAction::ExportApp(item.clone()));
            ui.close_menu();
        }
        if ui.button("Open Data Folder").clicked() {
            actions.push(HomeAction::OpenAppDataFolder(item.clone()));
            ui.close_menu();
        }
        ui.separator();
        if ui.button(RichText::new("Delete").color(danger_text())).clicked() {
            actions.push(HomeAction::PromptDeleteApp(item.clone()));
            ui.close_menu();
        }
    });
}

/// Android App-Group folder item: ONLY the 2x2 preview squircle and label/count underneath on a
/// completely transparent background (no outer rectangular box/outline around the folder).
fn render_folder_group(
    app: &mut StreamDockApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    folder: &FolderModel,
    is_open: bool,
    actions: &mut Vec<HomeAction>,
) {
    let dark = app.is_dark;
    let total_size = Vec2::new(112.0, 152.0);
    let (rect, response) = ui.allocate_exact_size(total_size, Sense::click());
    let hovered = response.hovered();

    // Standalone Android 2x2 preview squircle directly on transparent canvas (NO outer card box!)
    let box_size = 112.0;
    let box_rect = Rect::from_min_size(
        Pos2::new(rect.left() + (total_size.x - box_size) * 0.5, rect.top()),
        Vec2::splat(box_size),
    );

    if is_open || hovered {
        ui.painter().rect_filled(
            box_rect.expand(3.0),
            CornerRadius::same(26),
            Color32::from_rgba_unmultiplied(
                accent_color(dark).r(),
                accent_color(dark).g(),
                accent_color(dark).b(),
                if dark { 14 } else { 18 },
            ),
        );
    }

    let squircle_bg = if dark {
        if hovered || is_open {
            Color32::from_rgb(28, 34, 48)
        } else {
            Color32::from_rgb(20, 25, 36)
        }
    } else if hovered || is_open {
        Color32::from_rgb(228, 233, 244)
    } else {
        Color32::from_rgb(236, 240, 248)
    };
    let squircle_stroke = if is_open || hovered {
        accent_color(dark)
    } else if dark {
        Color32::from_rgb(52, 62, 84)
    } else {
        Color32::from_rgb(204, 210, 224)
    };

    ui.painter().rect(
        box_rect,
        CornerRadius::same(24),
        squircle_bg,
        Stroke::new(if is_open || hovered { 1.4_f32 } else { 1.0_f32 }, squircle_stroke),
        egui::StrokeKind::Inside,
    );

    if folder.apps.is_empty() {
        draw_icon(
            ui.painter(),
            Rect::from_center_size(box_rect.center(), Vec2::splat(38.0)),
            IconKind::Folder,
            accent_color(dark),
        );
    } else {
        let preview_apps: Vec<AppModel> = folder.apps.iter().take(4).cloned().collect();
        let pad = 11.0;
        let gap = 7.0;
        let cell = (box_size - pad * 2.0 - gap) * 0.5;
        for (idx, preview) in preview_apps.iter().enumerate() {
            let col = (idx % 2) as f32;
            let row = (idx / 2) as f32;
            let mini = Rect::from_min_size(
                Pos2::new(
                    box_rect.left() + pad + col * (cell + gap),
                    box_rect.top() + pad + row * (cell + gap),
                ),
                Vec2::splat(cell),
            );
            ui.painter().rect_filled(mini, CornerRadius::same(9), card_fill(dark));
            if let Some(tex) = app.get_icon_texture(ctx, &preview.icon_path) {
                egui::Image::from_texture(&tex)
                    .corner_radius(CornerRadius::same(8))
                    .paint_at(ui, mini.shrink(1.5));
            } else {
                let col_bg = parse_hex_color(&preview.accent_color_hex)
                    .unwrap_or_else(|| accent_color(dark));
                ui.painter()
                    .rect_filled(mini, CornerRadius::same(8), col_bg);
                ui.painter().text(
                    mini.center(),
                    egui::Align2::CENTER_CENTER,
                    preview.monogram(),
                    egui::FontId::proportional(15.0),
                    Color32::WHITE,
                );
            }
        }
    }

    // Transparent-background folder name & count centered cleanly below the preview squircle
    ui.painter().text(
        Pos2::new(rect.center().x, box_rect.bottom() + 14.0),
        egui::Align2::CENTER_CENTER,
        truncate_label(&folder.name, 14),
        egui::FontId::proportional(13.5),
        ui.visuals().strong_text_color(),
    );

    let count_text = if folder.apps.len() == 1 {
        "1 App".to_string()
    } else {
        format!("{} Apps", folder.apps.len())
    };
    ui.painter().text(
        Pos2::new(rect.center().x, box_rect.bottom() + 31.0),
        egui::Align2::CENTER_CENTER,
        count_text,
        egui::FontId::proportional(11.0),
        secondary_text(dark),
    );

    if response.clicked() {
        actions.push(HomeAction::OpenFolder(folder.clone()));
    }

    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{} ({} apps)", folder.name, folder.apps.len()))
        .context_menu(|ui| {
            if ui.button("Open").clicked() {
                actions.push(HomeAction::OpenFolder(folder.clone()));
                ui.close_menu();
            }
            if ui.button("Rename Folder").clicked() {
                actions.push(HomeAction::OpenRenameFolder(folder.clone()));
                ui.close_menu();
            }
            ui.separator();
            if ui
                .button(RichText::new("Delete Folder").color(danger_text()))
                .clicked()
            {
                actions.push(HomeAction::PromptDeleteFolder(folder.clone()));
                ui.close_menu();
            }
        });
}

pub fn render_waffle_tile(
    ui: &mut egui::Ui,
    item: &AppModel,
    tex: Option<egui::TextureHandle>,
    dark: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(98.0, 96.0), Sense::click());
    let hovered = resp.hovered();
    let bg = if hovered {
        card_hover_fill(dark)
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(10),
        bg,
        if hovered {
            Stroke::new(1.0_f32, accent_color(dark).gamma_multiply(0.7))
        } else {
            Stroke::NONE
        },
        egui::StrokeKind::Inside,
    );

    let icon_rect =
        Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 34.0), Vec2::splat(42.0));
    if let Some(t) = tex {
        egui::Image::from_texture(&t)
            .corner_radius(CornerRadius::same(9))
            .paint_at(ui, icon_rect);
    } else {
        let col = parse_hex_color(&item.accent_color_hex).unwrap_or_else(|| accent_color(dark));
        ui.painter().rect_filled(icon_rect, CornerRadius::same(10), col);
        ui.painter().text(
            icon_rect.center(),
            egui::Align2::CENTER_CENTER,
            item.monogram(),
            egui::FontId::proportional(18.0),
            Color32::WHITE,
        );
    }

    if item.is_pinned {
        draw_icon(
            ui.painter(),
            Rect::from_center_size(Pos2::new(rect.right() - 12.0, rect.top() + 12.0), Vec2::splat(10.0)),
            IconKind::Pin,
            accent_color(dark),
        );
    }

    ui.painter().text(
        Pos2::new(rect.center().x, rect.bottom() - 16.0),
        egui::Align2::CENTER_CENTER,
        truncate_label(&item.display_name, 12),
        egui::FontId::proportional(12.0),
        ui.visuals().strong_text_color(),
    );

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{}\n{}", item.display_name, item.friendly_host()))
}

fn render_empty_workspace(ui: &mut egui::Ui, dark: bool, actions: &mut Vec<HomeAction>) {
    ui.add_space(56.0);
    let pad_left = ((ui.available_width() - 520.0) * 0.5).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(pad_left);
        egui::Frame::NONE
            .fill(card_fill(dark))
            .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(egui::Margin::same(32))
            .show(ui, |ui| {
                ui.set_width(456.0);
                ui.vertical_centered(|ui| {
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                    draw_icon(ui.painter(), ir, IconKind::Waffle, accent_color(dark));
                    ui.add_space(10.0);
                    ui.label(RichText::new("Welcome to StreamDock").size(22.0).strong());
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "Turn websites into standalone desktop apps with isolated WebView2 profiles, folders, and automatic artwork.",
                        )
                        .color(secondary_text(dark)),
                    );
                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        ui.add_space(68.0);
                        if icon_pill_button(
                            ui,
                            IconKind::Plus,
                            "Add Application",
                            Some(primary_fill(dark)),
                            Some(Color32::WHITE),
                            Some(primary_fill(dark)),
                        )
                        .clicked()
                        {
                            actions.push(HomeAction::AddApp {
                                initial_url: None,
                                folder_id: None,
                            });
                        }
                        if icon_pill_button(
                            ui,
                            IconKind::Download,
                            "Import .streamdockapp",
                            None,
                            None,
                            None,
                        )
                        .clicked()
                        {
                            actions.push(HomeAction::ImportApp);
                        }
                    });
                });
            });
    });
}

fn render_search_empty_state(
    ui: &mut egui::Ui,
    query: &str,
    dark: bool,
    actions: &mut Vec<HomeAction>,
) {
    ui.add_space(48.0);
    let pad_left = ((ui.available_width() - 480.0) * 0.5).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(pad_left);
        egui::Frame::NONE
            .fill(card_fill(dark))
            .stroke(Stroke::new(1.0_f32, card_stroke(dark)))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(egui::Margin::same(28))
            .show(ui, |ui| {
                ui.set_width(420.0);
                ui.vertical_centered(|ui| {
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    draw_icon(ui.painter(), ir, IconKind::Search, secondary_text(dark));
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("No apps found matching '{query}'"))
                            .size(17.0)
                            .strong(),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "Try a different search or add this query/URL as a new application.",
                        )
                        .color(secondary_text(dark)),
                    );
                    ui.add_space(14.0);
                    if icon_pill_button(
                        ui,
                        IconKind::Plus,
                        "Add Application with This Query",
                        Some(primary_fill(dark)),
                        Some(Color32::WHITE),
                        Some(primary_fill(dark)),
                    )
                    .clicked()
                    {
                        actions.push(HomeAction::AddApp {
                            initial_url: Some(query.to_string()),
                            folder_id: None,
                        });
                    }
                });
            });
    });
}

fn blend_color(base: Color32, tint: Color32, t: f32) -> Color32 {
    let k = t.clamp(0.0, 1.0);
    let r = (base.r() as f32 * (1.0 - k) + tint.r() as f32 * k).round() as u8;
    let g = (base.g() as f32 * (1.0 - k) + tint.g() as f32 * k).round() as u8;
    let b = (base.b() as f32 * (1.0 - k) + tint.b() as f32 * k).round() as u8;
    Color32::from_rgb(r, g, b)
}

fn aspect_fill_uv(tex: &egui::TextureHandle, dst: Rect) -> Rect {
    let cov_size = tex.size_vec2();
    let src_ar = (cov_size.x / cov_size.y.max(1.0)).max(0.01);
    let dst_ar = dst.width() / dst.height().max(1.0);
    if src_ar > dst_ar {
        let keep = dst_ar / src_ar;
        let pad = (1.0 - keep) * 0.5;
        Rect::from_min_max(Pos2::new(pad, 0.0), Pos2::new(1.0 - pad, 1.0))
    } else {
        let keep = src_ar / dst_ar;
        let pad = (1.0 - keep) * 0.5;
        Rect::from_min_max(Pos2::new(0.0, pad), Pos2::new(1.0, 1.0 - pad))
    }
}

fn truncate_label(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = chars[..max_chars.saturating_sub(1)].iter().collect();
        out.push('…');
        out
    }
}
