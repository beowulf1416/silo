use gtk::{gio, glib, prelude::*};
use tracing::{debug, error, info};

use silo_api::SiloMessages;

use crate::components::windows::main::MainWindow;

pub fn datasources_save_action(window: &MainWindow) -> gio::SimpleAction {
    info!("datasources_save_action()");

    let action = gio::SimpleAction::new("datasources-save", None);
    action.connect_activate(glib::clone!(
        #[weak]
        window,
        move |_action, _parameter| {
            debug!("datasources_save_action activated");

            window.send(SiloMessages::DataSourcesSave);
        }
    ));

    return action;
}
