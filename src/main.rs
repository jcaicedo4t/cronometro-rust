use eframe::egui;
use std::time::{Duration, Instant};

struct StopwatchApp {
    accumulated: Duration,
    started_at: Option<Instant>,
    laps: Vec<Duration>,
}

impl Default for StopwatchApp {
    fn default() -> Self {
        Self {
            accumulated: Duration::ZERO,
            started_at: None,
            laps: Vec::new(),
        }
    }
}

impl StopwatchApp {
    fn elapsed(&self) -> Duration {
        self.accumulated
            + self.started_at
                .map(|start| start.elapsed())
                .unwrap_or(Duration::ZERO)
    }

    fn format_time(duration: Duration) -> String {
        let total_ms = duration.as_millis();
        let hours = total_ms / 3_600_000;
        let minutes = (total_ms / 60_000) % 60;
        let seconds = (total_ms / 1_000) % 60;
        let millis = total_ms % 1_000;
        format!("{:02}:{:02}:{:02}.{:03}", hours, minutes, seconds, millis)
    }
}

impl eframe::App for StopwatchApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(16));

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(egui::Color32::from_rgb(13, 17, 30)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(22.0);
                    ui.label(
                        egui::RichText::new("CRONÃ“METRO")
                            .size(17.0)
                            .strong()
                            .color(egui::Color32::from_rgb(167, 139, 250)),
                    );
                    ui.add_space(24.0);

                    let time = Self::format_time(self.elapsed());
                    ui.label(
                        egui::RichText::new(time)
                            .monospace()
                            .size(48.0)
                            .strong()
                            .color(egui::Color32::from_rgb(245, 243, 255)),
                    );

                    ui.add_space(30.0);
                    ui.horizontal_centered(|ui| {
                        if self.started_at.is_some() {
                            if ui
                                .add_sized(
                                    [125.0, 44.0],
                                    egui::Button::new(
                                        egui::RichText::new("Pausar").size(16.0),
                                    ),
                                )
                                .clicked()
                            {
                                if let Some(start) = self.started_at.take() {
                                    self.accumulated += start.elapsed();
                                }
                            }
                        } else if ui
                            .add_sized(
                                [125.0, 44.0],
                                egui::Button::new(
                                    egui::RichText::new("Iniciar").size(16.0),
                                )
                                .fill(egui::Color32::from_rgb(124, 58, 237)),
                            )
                            .clicked()
                        {
                            self.started_at = Some(Instant::now());
                        }

                        if ui
                            .add_sized(
                                [125.0, 44.0],
                                egui::Button::new(
                                    egui::RichText::new("Vuelta").size(16.0),
                                ),
                            )
                            .clicked()
                            && self.started_at.is_some()
                        {
                            self.laps.push(self.elapsed());
                        }

                        if ui
                            .add_sized(
                                [125.0, 44.0],
                                egui::Button::new(
                                    egui::RichText::new("Reiniciar").size(16.0),
                                ),
                            )
                            .clicked()
                        {
                            self.accumulated = Duration::ZERO;
                            self.started_at = None;
                            self.laps.clear();
                        }
                    });

                    ui.add_space(30.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("REGISTRO DE VUELTAS")
                            .size(13.0)
                            .strong()
                            .color(egui::Color32::from_rgb(167, 139, 250)),
                    );
                });

                egui::ScrollArea::vertical()
                    .max_height(180.0)
                    .show(ui, |ui| {
                        if self.laps.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(15.0);
                                ui.label(
                                    egui::RichText::new("Las vueltas aparecerÃ¡n aquÃ­.")
                                        .color(egui::Color32::GRAY),
                                );
                            });
                        } else {
                            for (index, lap) in self.laps.iter().enumerate().rev() {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!("Vuelta {}", index + 1))
                                            .color(egui::Color32::LIGHT_GRAY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(Self::format_time(*lap))
                                                    .monospace()
                                                    .color(egui::Color32::WHITE),
                                            );
                                        },
                                    );
                                });
                                ui.separator();
                            }
                        }
                    });
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([560.0, 420.0])
            .with_min_inner_size([460.0, 360.0])
            .with_title("CronÃ³metro Rust"),
        ..Default::default()
    };

    eframe::run_native(
        "CronÃ³metro Rust",
        options,
        Box::new(|_cc| Ok(Box::new(StopwatchApp::default()))),
    )
}

