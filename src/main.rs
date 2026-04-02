#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use eframe::egui;
use rand::Rng;
use std::fs;
use std::path::Path;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([560.0, 420.0])
            .with_min_inner_size([560.0, 420.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "猜数字游戏",
        options,
        Box::new(|cc| {
            configure_fonts(&cc.egui_ctx);
            configure_theme(&cc.egui_ctx);
            Ok(Box::new(GuessingGameApp::default()))
        }),
    )
}

struct GuessingGameApp {
    secret_number: u32,
    guess_input: String,
    message: String,
    guessed_correctly: bool,
}

impl Default for GuessingGameApp {
    fn default() -> Self {
        Self {
            secret_number: random_secret(),
            guess_input: String::new(),
            message: "我已经想好了一个 1 到 100 的数字。".to_string(),
            guessed_correctly: false,
        }
    }
}

impl GuessingGameApp {
    fn submit_guess(&mut self) {
        let guess = match self.guess_input.trim().parse::<u32>() {
            Ok(num) if (1..=100).contains(&num) => num,
            _ => {
                self.message = "请输入 1 到 100 之间的有效数字。".to_string();
                return;
            }
        };

        if guess < self.secret_number {
            self.message = "太小了，再试试。".to_string();
        } else if guess > self.secret_number {
            self.message = "太大了，再试试。".to_string();
        } else {
            self.message = "猜对了！你真厉害。".to_string();
            self.guessed_correctly = true;
        }
    }

    fn restart(&mut self) {
        self.secret_number = random_secret();
        self.guess_input.clear();
        self.message = "新的一局开始了，我又想好了一个数字。".to_string();
        self.guessed_correctly = false;
    }
}

impl eframe::App for GuessingGameApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let available = ui.available_rect_before_wrap();
        let background_color = egui::Color32::from_rgb(244, 240, 233);

        ui.painter().rect_filled(available, 0.0, background_color);

        let card_size = egui::vec2(440.0, 310.0);
        let card_rect = egui::Rect::from_center_size(available.center(), card_size);

        ui.scope_builder(egui::UiBuilder::new().max_rect(card_rect), |ui| {
            let card_frame = egui::Frame::new()
                .fill(egui::Color32::from_rgb(255, 252, 247))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(225, 215, 198)))
                .corner_radius(egui::CornerRadius::same(24))
                .inner_margin(egui::Margin::same(24));

            card_frame.show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("NUMBER GAME")
                                    .size(12.0)
                                    .color(egui::Color32::from_rgb(153, 125, 79)),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new("猜数字游戏")
                                    .size(28.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(53, 45, 35)),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new("输入 1 到 100 之间的数字，看看多久能猜中。")
                                    .size(15.0)
                                    .color(egui::Color32::from_rgb(116, 103, 84)),
                            );
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            let badge = egui::Frame::new()
                                .fill(egui::Color32::from_rgb(240, 232, 216))
                                .corner_radius(egui::CornerRadius::same(14))
                                .inner_margin(egui::Margin::symmetric(14, 8));

                            badge.show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("1 - 100")
                                        .size(14.0)
                                        .strong()
                                        .color(egui::Color32::from_rgb(112, 88, 53)),
                                );
                            });
                        });
                    });

                    ui.add_space(22.0);

                    let status_fill = if self.guessed_correctly {
                        egui::Color32::from_rgb(224, 244, 227)
                    } else {
                        egui::Color32::from_rgb(244, 238, 228)
                    };

                    let status_text = if self.guessed_correctly {
                        egui::Color32::from_rgb(41, 110, 62)
                    } else {
                        egui::Color32::from_rgb(101, 83, 57)
                    };

                    egui::Frame::new()
                        .fill(status_fill)
                        .corner_radius(egui::CornerRadius::same(16))
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(&self.message)
                                    .size(16.0)
                                    .color(status_text),
                            );
                        });

                    ui.add_space(18.0);

                    ui.label(
                        egui::RichText::new("你的猜测")
                            .size(14.0)
                            .color(egui::Color32::from_rgb(116, 103, 84)),
                    );
                    ui.add_space(6.0);

                    let response = ui.add_sized(
                        [ui.available_width(), 42.0],
                        egui::TextEdit::singleline(&mut self.guess_input)
                            .hint_text("例如：42"),
                    );

                    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.submit_guess();
                    }

                    ui.add_space(18.0);

                    ui.columns(2, |columns| {
                        if columns[0]
                            .add_sized([columns[0].available_width(), 44.0], egui::Button::new("提交猜测"))
                            .clicked()
                        {
                            self.submit_guess();
                        }

                        if columns[1]
                            .add_sized([columns[1].available_width(), 44.0], egui::Button::new("重新开始"))
                            .clicked()
                        {
                            self.restart();
                        }
                    });

                    if self.guessed_correctly {
                        ui.add_space(14.0);
                        ui.label(
                            egui::RichText::new("你已经猜中了，可以点击“重新开始”继续下一局。")
                                .size(14.0)
                                .color(egui::Color32::from_rgb(77, 102, 78)),
                        );
                    }
                });
            });
        });
    }
}

fn random_secret() -> u32 {
    rand::rng().random_range(1..=100)
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    if let Some(font_data) = load_system_font() {
        fonts.font_data.insert(
            "windows_cjk".to_string(),
            egui::FontData::from_owned(font_data).into(),
        );

        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            family.insert(0, "windows_cjk".to_string());
        }

        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            family.push("windows_cjk".to_string());
        }
    }

    ctx.set_fonts(fonts);
}

fn configure_theme(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();

    style.visuals = egui::Visuals::light();
    style.visuals.window_fill = egui::Color32::from_rgb(244, 240, 233);
    style.visuals.panel_fill = egui::Color32::from_rgb(244, 240, 233);
    style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(255, 252, 247);
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(250, 246, 239);
    style.visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(250, 246, 239);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(225, 196, 148);
    style.visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(225, 196, 148);
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(204, 170, 116);
    style.visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(204, 170, 116);
    style.visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(53, 45, 35);
    style.visuals.widgets.hovered.fg_stroke.color = egui::Color32::from_rgb(53, 45, 35);
    style.visuals.widgets.active.fg_stroke.color = egui::Color32::from_rgb(53, 45, 35);
    style.visuals.extreme_bg_color = egui::Color32::from_rgb(255, 252, 247);
    style.visuals.faint_bg_color = egui::Color32::from_rgb(240, 232, 216);
    style.spacing.item_spacing = egui::vec2(12.0, 12.0);
    style.spacing.button_padding = egui::vec2(16.0, 12.0);
    style.spacing.interact_size.y = 40.0;

    if let Some(text_style) = style.text_styles.get_mut(&egui::TextStyle::Button) {
        text_style.size = 16.0;
    }

    ctx.set_global_style(style);
}

fn load_system_font() -> Option<Vec<u8>> {
    let candidates = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\msyh.ttf",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "C:\\Windows\\Fonts\\simsun.ttc",
    ];

    candidates
        .iter()
        .find_map(|path| fs::read(Path::new(path)).ok())
}
