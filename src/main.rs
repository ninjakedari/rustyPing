mod app;
mod logger;
mod ping;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 280.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Network Ping Tool",
        options,
        Box::new(|_cc| Box::new(app::PingApp::new())),
    )
}
