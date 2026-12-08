use gtk::{gio, glib, prelude::*};
use tracing::{debug, info};

use silo_api::SiloMessages;

use crate::components::windows::main::MainWindow;

pub fn application_exit_action(window: &MainWindow) -> gio::SimpleAction {
    info!("application_exit_action()");

    let action = gio::SimpleAction::new("quit", None);
    action.connect_activate(glib::clone!(
        #[weak]
        window,
        move |_action, _target| {
            debug!("application_exit_action activated");
            window.send(SiloMessages::ApplicationExitRequest);
        }
    ));

    return action;
}
