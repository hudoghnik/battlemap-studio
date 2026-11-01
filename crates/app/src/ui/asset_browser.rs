use eframe::egui;

use battlemap_core::{AssetCatalog, AssetEntry, AssetKind};

use crate::app::BattlemapApp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum BrowserTab {
    #[default]
    Floors,
    Objects,
    Maps,
}

pub fn show_asset_browser(app: &mut BattlemapApp, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Asset browser").strong());
    ui.add_space(4.0);

    let mut tab = app.asset_browser_tab;
    ui.horizontal(|ui| {
        ui.selectable_value(&mut tab, BrowserTab::Floors, "Floors");
        ui.selectable_value(&mut tab, BrowserTab::Objects, "Objects");
        ui.selectable_value(&mut tab, BrowserTab::Maps, "Maps");
    });
    app.asset_browser_tab = tab;

    ui.add_space(6.0);
    egui::ScrollArea::vertical()
        .max_height(320.0)
        .show(ui, |ui| match tab {
            BrowserTab::Floors => show_grid(app, ui, AssetKind::Floor),
            BrowserTab::Objects => show_grid(app, ui, AssetKind::Object),
            BrowserTab::Maps => show_grid(app, ui, AssetKind::Background),
        });
}

fn show_grid(app: &mut BattlemapApp, ui: &mut egui::Ui, kind: AssetKind) {
    let entries: Vec<AssetEntry> = app
        .assets
        .entries()
        .filter(|e| e.kind == kind)
        .cloned()
        .collect();

    if entries.is_empty() {
        ui.label("No assets — use File → Import…");
        return;
    }

    let mut groups: std::collections::BTreeMap<String, Vec<&AssetEntry>> =
        std::collections::BTreeMap::new();
    for entry in &entries {
        let group = asset_browser_group(&entry.name);
        groups.entry(group).or_default().push(entry);
    }

    for (group, group_entries) in groups {
        let n = group_entries.len();
        let heading = if group == "Other" {
            format!("Other ({n})")
        } else {
            format!("{group} ({n})")
        };
        egui::CollapsingHeader::new(heading)
            .default_open(n <= 24)
            .show(ui, |ui| {
                egui::Grid::new(format!("asset_thumbs_{group}_{kind:?}"))
                    .num_columns(3)
                    .spacing([8.0, 8.0])
                    .show(ui, |ui| {
                        for entry in group_entries {
                            let selected = match kind {
                                AssetKind::Floor => app.selected_floor_texture == entry.id,
                                AssetKind::Object => app.selected_object_asset == entry.id,
                                AssetKind::Background => {
                                    app.doc.background.as_ref().map(|b| b.asset_id.as_str())
                                        == Some(entry.id.as_str())
                                }
                                AssetKind::Icon => false,
                            };

                            ui.vertical(|ui| {
                                let response =
                                    thumbnail_button(ui, &app.assets, entry, selected);
                                if response.clicked() {
                                    match kind {
                                        AssetKind::Floor => {
                                            app.selected_floor_texture = entry.id.clone();
                                            app.tool = crate::canvas::ToolMode::FloorBrush;
                                        }
                                        AssetKind::Object => {
                                            app.selected_object_asset = entry.id.clone();
                                            app.tool = crate::canvas::ToolMode::Object;
                                        }
                                        AssetKind::Background => {
                                            app.set_background_asset(&entry.id)
                                        }
                                        AssetKind::Icon => {}
                                    }
                                }
                                ui.label(
                                    egui::RichText::new(truncate(
                                        asset_short_label(&entry.name),
                                        16,
                                    ))
                                    .size(11.0)
                                    .weak(),
                                );
                            });
                            ui.end_row();
                        }
                    });
            });
    }
}

fn asset_browser_group(name: &str) -> String {
    if let Some((group, _)) = name.split_once(": ") {
        return group.to_string();
    }
    if let Some((group, _)) = name.split_once(':') {
        return group.trim().to_string();
    }
    "Other".to_string()
}

fn asset_short_label(name: &str) -> &str {
    name.split_once(": ")
        .map(|(_, rest)| rest)
        .or_else(|| name.split_once(':').map(|(_, rest)| rest.trim()))
        .unwrap_or(name)
}

fn thumbnail_button(
    ui: &mut egui::Ui,
    catalog: &AssetCatalog,
    entry: &AssetEntry,
    selected: bool,
) -> egui::Response {
    let size = egui::vec2(56.0, 56.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let stroke = if selected {
        egui::Stroke::new(2.0, egui::Color32::from_rgb(100, 170, 255))
    } else {
        egui::Stroke::new(1.0, egui::Color32::from_gray(50))
    };
    ui.painter()
        .rect(rect, 6.0, egui::Color32::from_rgb(36, 40, 50), stroke);

    if let Some(img) = catalog.load_rgba(entry) {
        let thumb = image::imageops::resize(&img, 48, 48, image::imageops::FilterType::Triangle);
        let tex = ui.ctx().load_texture(
            format!("thumb_{}", entry.id),
            egui::ColorImage::from_rgba_unmultiplied([48, 48], thumb.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        let pad = 4.0;
        ui.painter().image(
            tex.id(),
            rect.shrink(pad),
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    }

    response.on_hover_text(&entry.name)
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    }
}
