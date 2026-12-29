use eframe::egui;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "rustAny - Native App Crafter",
        native_options,
        Box::new(|cc| Box::new(RustAnyApp::new(cc))),
    )
}

struct RustAnyApp;

impl RustAnyApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self
    }
}

impl eframe::App for RustAnyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🚀 rustAny: Craft Your Native App");
            ui.add_space(20.0);
            
            if ui.button("📁 Load Project / Files").clicked() {
                // To be implemented
            }
        });
    }
}
