mod imp;

use adw::prelude::*;
use gtk::{gdk, gio, glib, prelude::*, subclass::prelude::*};
use tracing::{debug, info};

use crate::APP_ID;

glib::wrapper! {
    pub struct App(ObjectSubclass<imp::AppImpl>)
    @extends gio::Application, gtk::Application, adw::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl App {
    pub fn new() -> Self {
        info!("App::new");

        gtk::init().unwrap();
        // let resource_bytes = glib::Bytes::from_static(include_bytes!(concat!(
        //     env!("OUT_DIR"),
        //     "/org.devphilplus.silo.gresource"
        // )));
        // let resource = gio::Resource::from_data(&resource_bytes).unwrap();
        // gio::resources_register(&resource);
        gio::resources_register_include!("org.devphilplus.silo.gresource")
            .expect("failed to register resources");

        // todo - check if the resources are loaded
        // debug!(
        //     "{:?}",
        //     gio::resources_enumerate_children(
        //         "/org/devphilplus/silo/images",
        //         gio::ResourceLookupFlags::NONE
        //     )
        // );
        //

        let css_provider = gtk::CssProvider::new();
        css_provider.load_from_resource("/org/devphilplus/org/css/styles.css");

        gtk::style_context_add_provider_for_display(
            &gtk::gdk::Display::default().expect("Could not connect to Display"),
            &css_provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let app: App = glib::Object::builder()
            .property("application-id", APP_ID)
            .property("flags", gio::ApplicationFlags::FLAGS_NONE)
            .build();

        //         let silo = silo_api::silo::Silo::new();
        //
        //         let imp = app.imp();
        //         imp.set_silo(silo);

        return app;
    }
}
