use gtk::{gio, glib, prelude::*};
use tracing::{debug, error, info};

use silo_api::SiloMessages;

use crate::components::windows::main::MainWindow;

pub fn datasource_new_action(window: &MainWindow) -> gio::SimpleAction {
    info!("datasource_new_action()");

    let action = gio::SimpleAction::new("datasource-new", Some(glib::VariantTy::STRING));
    action.connect_activate(glib::clone!(
        #[weak]
        window,
        move |_action, parameter| {
            debug!("datasource_new_action activated");

            if let Some(value) = parameter {
                if let Some(plugin_name) = value.str() {
                    window.send(SiloMessages::DataSourceNew(plugin_name.to_string()));
                }
            }
        }
    ));

    return action;
}
