use gtk::{gio, glib, prelude::*};
use std::sync::{Arc, Mutex};
// use tokio::sync::oneshot::Sender;
use tracing::{debug, error, info};

use silo_api::{SiloMessages, SiloPluginMessages};

use crate::components::windows::main::MainWindow;

pub fn show_password_dialog_action(window: &MainWindow) -> gio::SimpleAction {
    info!("show_password_dialog_action()");

    let action = gio::SimpleAction::new("show_password_dialog", None);
    action.connect_activate(glib::clone!(
        #[weak]
        window,
        move |_action, _target| {
            debug!("show_password_dialog activated");

            let (tx, rx) = tokio::sync::oneshot::channel::<SiloPluginMessages>();

            glib::spawn_future_local(async move {
                match rx.await {
                    Err(e) => {
                        error!("show_password_dialog_action() error {:?}", e);
                    }
                    Ok(r) => {
                        debug!("result {:?}", r);
                    }
                }
            });

            let sender = Arc::new(Mutex::new(Some(tx)));
            window.send(SiloMessages::RequestPassword(None, sender));
        }
    ));

    return action;
}
