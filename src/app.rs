use crate::logger::{LogEntry, Logger};
use crate::ping::{ping_host, validate_host, PingResult};
use egui::{Color32, RichText, Ui};
use std::sync::{Arc, Mutex};
use tokio::runtime::Runtime;

pub struct PingApp {
    input: String,
    status_text: String,
    latency_text: String,
    is_pinging: bool,
    show_logs: bool,
    logger: Logger,
    pending_result: Arc<Mutex<Option<crate::ping::PingResult>>>,
}

impl PingApp {
    pub fn new() -> Self {
        Self {
            input: String::new(),
            status_text: String::new(),
            latency_text: String::new(),
            is_pinging: false,
            show_logs: false,
            logger: Logger::new(),
            pending_result: Arc::new(Mutex::new(None)),
        }
    }

    fn apply_result(&mut self, result: crate::ping::PingResult) {
        self.is_pinging = false;

        // Build status and latency messages BEFORE moving 'result' to the logger
        if result.success {
            self.status_text = "✅ Reachable".into();
            self.latency_text = format!("Latency: {:.0} ms", result.avg_latency.unwrap_or(0.0));
        } else {
            self.status_text = "❌ Unreachable".into();
            // Borrow the error message, don't take ownership yet
            self.latency_text = result
                .error_message
                .as_deref()
                .unwrap_or("Unknown error")
                .to_string();
        }

        let now = chrono::Local::now().format("%H:%M:%S").to_string();
        self.logger.add(now, result); // now we move the whole PingResult into the log
    }
}

impl eframe::App for PingApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let result = if let Ok(mut pending) = self.pending_result.lock() {
            pending.take()
        } else {
            None
        };

        if let Some(res) = result {
            self.apply_result(res);
        }

        let is_enter_pressed = ctx.input(|i| i.key_pressed(egui::Key::Enter));
        let mut trigger_ping = false;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading(RichText::new("Network Ping Tool BY NINJA TRADERS").size(18.0).strong());
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("IP Address or Hostname");
            });
            let input_response = ui.add(
                egui::TextEdit::singleline(&mut self.input)
                    .desired_width(f32::INFINITY)
                    .hint_text("192.168.1.1"),
            );
            if !self.is_pinging && !input_response.has_focus() && self.input.is_empty() {
                input_response.request_focus();
            }
            if (input_response.lost_focus() && is_enter_pressed && !self.is_pinging)
                || (ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && input_response.has_focus()
                    && !self.is_pinging)
            {
                trigger_ping = true;
            }

            ui.add_space(12.0);

            let ping_button = egui::Button::new(RichText::new("Ping").size(16.0).strong())
                .min_size(egui::vec2(120.0, 36.0));

            let button_response = ui.add_enabled(!self.is_pinging, ping_button);
            if button_response.clicked() {
                trigger_ping = true;
            }
            ui.add_space(12.0);

            // Status
            ui.vertical(|ui| {
                ui.label(RichText::new("Status").strong());
                if self.is_pinging {
                    ui.label(RichText::new("⌛ Pinging...").color(Color32::GRAY));
                } else if !self.status_text.is_empty() {
                    ui.label(RichText::new(&self.status_text).size(14.0));
                    if !self.latency_text.is_empty() {
                        ui.label(self.latency_text.clone());
                    }
                }
            });

            ui.add_space(8.0);

            // Show/Hide Logs Button
            let logs_button_text = if self.show_logs {
                "Hide Logs"
            } else {
                "Show Logs"
            };
            if ui.button(logs_button_text).clicked() {
                self.show_logs = !self.show_logs
            }

            // Expandable Logs Panel
            if self.show_logs {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.heading("Logs");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Clear Logs").clicked() {
                            self.logger.clear();
                        }
                    });
                });

                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        for entry in self.logger.entries() {
                            ui.add(
                                egui::Label::new(RichText::new(entry.formatted()).monospace())
                                    .wrap(true),
                            );
                            ui.separator();
                        }
                    });
            }
        });

        // Trigger async ping
        if trigger_ping && !self.is_pinging {
            let target = self.input.trim().to_owned();
            if target.is_empty() || !validate_host(&target) {
                self.status_text = "❌ Unreachable".into();
                self.latency_text = "Invalid IP address or hostname".into();
                return;
            }
            self.is_pinging = true;
            self.status_text = "Pinging...".into();
            self.latency_text.clear();

            let pending = self.pending_result.clone();
            let ctx_repaint = ctx.clone();

            std::thread::spawn(move || {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                let result = rt.block_on(ping_host(&target));
                if let Ok(mut lock) = pending.lock() {
                    *lock = Some(result);
                }
                ctx_repaint.request_repaint();
            });
        }
    }
}
