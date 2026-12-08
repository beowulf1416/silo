mod imp;

use gtk::{gio, glib, prelude::*, subclass::prelude::*};
use tracing::{error, info};

use silo_api::{SiloError, SiloMessages};

use crate::app::App;

glib::wrapper! {
    pub struct MainWindow(ObjectSubclass<imp::MainWindowImpl>)
    @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget,
        gtk::Native, gtk::Root, gtk::ShortcutManager, gio::ActionMap, gio::ActionGroup
    ;
}

impl MainWindow {
    pub fn new(app: &App) -> Self {
        info!("MainWindow::new()");

        let window: Self = glib::Object::builder().property("application", app).build();
        return window;
    }

    pub fn send(&self, msg: SiloMessages) {
        info!("MainWindow::send()");

        let imp = self.imp();
        imp.send(msg);
    }

    //     pub fn set_silo(&self, silo: silo_api::silo::Silo) {
    //         info!("MainWindow::set_silo()");
    //
    //         let imp = self.imp();
    //         imp.set_silo(silo);
    //     }
}
