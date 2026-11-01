use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppTheme {
    #[default]
    Dark,
    Light,
}

pub fn apply_theme(ctx: &egui::Context, theme: AppTheme) {
    let mut visuals = match theme {
        AppTheme::Dark => egui::Visuals::dark(),
        AppTheme::Light => egui::Visuals::light(),
    };

    visuals.window_rounding = egui::Rounding::same(8.0);
    visuals.menu_rounding = egui::Rounding::same(6.0);
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 2.0),
        blur: 12.0,
        spread: 0.0,
        color: egui::Color32::from_black_alpha(80),
    };

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.menu_margin = egui::Margin::same(6.0);
    style.spacing.indent = 18.0;
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(18.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
    );
    style.visuals.widgets.noninteractive.rounding = egui::Rounding::same(6.0);
    style.visuals.widgets.inactive.rounding = egui::Rounding::same(6.0);
    style.visuals.widgets.hovered.rounding = egui::Rounding::same(6.0);
    style.visuals.widgets.active.rounding = egui::Rounding::same(6.0);
    style.visuals.selection.bg_fill = egui::Color32::from_rgb(70, 120, 200);
    style.visuals.hyperlink_color = egui::Color32::from_rgb(120, 180, 255);
    ctx.set_style(style);
}

pub fn panel_frame(theme: AppTheme) -> egui::Frame {
    let fill = match theme {
        AppTheme::Dark => egui::Color32::from_rgb(28, 30, 38),
        AppTheme::Light => egui::Color32::from_rgb(248, 249, 252),
    };
    egui::Frame {
        inner_margin: egui::Margin::same(12.0),
        fill,
        rounding: egui::Rounding::same(8.0),
        ..Default::default()
    }
}

pub fn tool_button(ui: &mut egui::Ui, selected: bool, label: &str, tooltip: &str) -> egui::Response {
    let fill = if selected {
        egui::Color32::from_rgb(55, 95, 160)
    } else {
        egui::Color32::from_rgb(42, 46, 58)
    };
    let stroke = if selected {
        egui::Stroke::new(1.5, egui::Color32::from_rgb(100, 160, 240))
    } else {
        egui::Stroke::new(1.0, egui::Color32::from_gray(55))
    };
    let button = egui::Button::new(egui::RichText::new(label).size(14.0))
        .fill(fill)
        .stroke(stroke)
        .min_size(egui::vec2(108.0, 36.0));
    ui.add(button).on_hover_text(tooltip)
}
