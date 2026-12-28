use openlogic_studio::ui::app::app::StudioApp;

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "OpenLogic Studio",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(StudioApp::new()))),
    )
}
