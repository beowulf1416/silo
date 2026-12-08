use gtk::{glib, prelude::*, subclass::prelude::*};
use std::cell::RefCell;
use tracing::{error, info};

use crate::components::windows::main::MainWindow;

#[derive(Debug, Default)]
pub struct AppImpl {
    // silo: RefCell<Option<silo_api::silo::Silo>>,
}

impl AppImpl {
    //     pub fn set_silo(&self, silo: silo_api::silo::Silo) {
    //         info!("AppImpl::set_silo()");
    //
    //         self.silo.replace(Some(silo));
    //     }
}

#[glib::object_subclass]
impl ObjectSubclass for AppImpl {
    const NAME: &'static str = crate::APP_NAME;
    type Type = super::App;
    type ParentType = gtk::Application;
}

impl ObjectImpl for AppImpl {}

impl ApplicationImpl for AppImpl {
    fn activate(&self) {
        info!("AppImpl::activate()");

        self.parent_activate();

        let obj = self.obj();
        let app = obj.as_ref();

        let window = MainWindow::new(&app);
        window.present();
    }
}

impl GtkApplicationImpl for AppImpl {}
