mod application_exit;
mod datasource_new;
mod datasources_save;
mod show_password_dialog;

use gtk::gio::prelude::ActionMapExt;

use crate::components::windows::main::MainWindow;

pub fn setup_actions(window: &MainWindow) {
    window.add_action(&application_exit::application_exit_action(&window));
    window.add_action(&show_password_dialog::show_password_dialog_action(&window));
    window.add_action(&datasource_new::datasource_new_action(&window));
    window.add_action(&datasources_save::datasources_save_action(&window));
}
