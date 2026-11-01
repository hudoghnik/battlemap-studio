use eframe::egui;

use crate::app::BattlemapApp;

pub fn handle_menu_shortcuts(app: &mut BattlemapApp, ctx: &egui::Context) {
    ctx.input(|i| {
        if i.modifiers.command && i.key_pressed(egui::Key::N) {
            app.new_map(20, 15);
        }
        if i.modifiers.command && i.key_pressed(egui::Key::O) {
            app.open_project();
        }
        if i.modifiers.command && i.key_pressed(egui::Key::S) {
            if i.modifiers.shift {
                app.save_as_project();
            } else {
                app.save_project_dialog();
            }
        }
        if i.modifiers.command && i.key_pressed(egui::Key::Z) && !i.modifiers.shift {
            app.history.undo(&mut app.doc);
        }
        if (i.modifiers.command && i.key_pressed(egui::Key::Y))
            || (i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::Z))
        {
            app.history.redo(&mut app.doc);
        }
        if i.modifiers.command && i.key_pressed(egui::Key::Q) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if i.key_pressed(egui::Key::Delete) {
            app.handle_canvas_action(crate::canvas::CanvasAction::DeleteSelection);
        }
    });
}

pub fn show_menu_bar(app: &mut BattlemapApp, ctx: &egui::Context) {
    egui::TopBottomPanel::top("menu_bar")
        .frame(
            egui::Frame::none()
                .fill(ctx.style().visuals.window_fill())
                .inner_margin(egui::Margin::symmetric(8.0, 4.0)),
        )
        .show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New…  Ctrl+N").clicked() {
                        app.new_map(20, 15);
                        ui.close_menu();
                    }
                    if ui.button("Open…  Ctrl+O").clicked() {
                        app.open_project();
                        ui.close_menu();
                    }
                    if ui.button("Save  Ctrl+S").clicked() {
                        app.save_project_dialog();
                        ui.close_menu();
                    }
                    if ui.button("Save As…  Ctrl+Shift+S").clicked() {
                        app.save_as_project();
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.menu_button("Import", |ui| {
                        if ui.button("Import Object Image…").clicked() {
                            app.import_user_png();
                            ui.close_menu();
                        }
                        if ui.button("Import Floor Texture…").clicked() {
                            app.import_floor_image();
                            ui.close_menu();
                        }
                        if ui.button("Import Background Map…").clicked() {
                            app.import_background_image();
                            ui.close_menu();
                        }
                    });
                    ui.separator();
                    if ui.button("Insert Empty Room").clicked() {
                        app.insert_empty_room();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Export PNG…").clicked() {
                        app.export_png();
                        ui.close_menu();
                    }
                    if ui.button("Export Universal VTT…").clicked() {
                        app.export_uvtt();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Exit  Ctrl+Q").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Edit", |ui| {
                    if ui
                        .add_enabled(app.history.can_undo(), egui::Button::new("Undo  Ctrl+Z"))
                        .clicked()
                    {
                        app.history.undo(&mut app.doc);
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(app.history.can_redo(), egui::Button::new("Redo  Ctrl+Y"))
                        .clicked()
                    {
                        app.history.redo(&mut app.doc);
                        ui.close_menu();
                    }
                });
                ui.menu_button("View", |ui| {
                    let label = if app.theme == crate::theme::AppTheme::Dark {
                        "Switch to light theme"
                    } else {
                        "Switch to dark theme"
                    };
                    if ui.button(label).clicked() {
                        app.theme = match app.theme {
                            crate::theme::AppTheme::Dark => crate::theme::AppTheme::Light,
                            crate::theme::AppTheme::Light => crate::theme::AppTheme::Dark,
                        };
                        crate::theme::apply_theme(ctx, app.theme);
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.checkbox(&mut app.layers.grid, "Show grid overlay");
                    ui.checkbox(&mut app.doc.show_grid_overlay, "Include grid in PNG export");
                });
                ui.menu_button("Help", |ui| {
                    ui.label("Battlemap Studio — clean-room map editor.");
                    ui.label("Walls snap to grid corners; doors click wall segments.");
                    if ui.button("Finish wall chain").clicked() {
                        app.wall_chain.clear();
                        ui.close_menu();
                    }
                });
            });
        });
}
