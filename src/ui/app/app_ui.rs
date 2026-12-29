use crate::ui::{
    app::app::StudioApp,
    dialogs,
    left_panel::left_panel_ui::LeftPanelUi,
    menu_bar::menu_bar_ui,
    program::program_ui::ProgramUi,
    right_panel::right_panel_ui::RightPanelUi,
};

impl eframe::App for StudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        {
            let mut menu_bar = menu_bar_ui::MenuBarUi::new(self);
            let _ = menu_bar.ui(ui);
        }
        {
            let mut left_panel = LeftPanelUi::new(self);
            let _ = left_panel.ui(ui);
        }
        {
            let mut right_panel = RightPanelUi::new(self);
            let _ = right_panel.ui(ui);
        }
        {
            let mut program = ProgramUi::new(self);
            let _ = program.ui(ui);
        }
        let ctx = ui.ctx().clone();
        dialogs::show_new_project_dialog(&ctx, self);
        dialogs::show_new_function_dialog(&ctx, self);
    }
}