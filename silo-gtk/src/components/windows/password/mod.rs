mod imp;

use gtk::{gio, glib, prelude::*, subclass::prelude::*};
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot::Sender;
use tracing::info;

use crate::app::App;
use silo_api::SiloPluginMessages;

glib::wrapper! {
    pub struct PasswordDialog(ObjectSubclass<imp::PasswordDialogImpl>)
    @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget,
        gtk::Native, gtk::Root, gtk::ShortcutManager, gio::ActionMap, gio::ActionGroup
    ;
}

impl PasswordDialog {
    pub fn new(app: &App) -> Self {
        info!("PasswordDialog::new");

        let window: Self = glib::Object::builder().property("application", app).build();
        return window;
    }

    pub fn set_sender(&self, sender: Arc<Mutex<Option<Sender<SiloPluginMessages>>>>) {
        info!("PasswordDialog::set_sender()");

        let imp = self.imp();
        imp.set_sender(sender);
    }

    pub fn set_user(&self, user: Option<String>) {
        info!("PasswordDialog::set_user()");

        let imp = self.imp();
        imp.set_user(user);
    }
}
