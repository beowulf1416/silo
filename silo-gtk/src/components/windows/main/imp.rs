use std::cell::RefCell;

use adw::{prelude::*, subclass::prelude::*};
use gtk::{gio, glib};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tokio::sync::*;
use tracing::{debug, error, info};

use crate::components::*;
use silo_api::{Plugin, SiloMessages, SiloPluginMessages, node::DataSource, silo::Silo};

const CAPACITY: usize = 10;

#[derive(Debug, Serialize, Deserialize)]
struct ApplicationSettings {
    window_maximized: Option<bool>,
    width: Option<u32>,
    height: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
struct DataSourceSettings {
    plugin: String,
    dsn: String,
    value: serde_json::Value,
}

#[derive(Debug, Default)]
pub struct MainWindowImpl {
    pub silo: RefCell<Option<Silo>>,
    pub tx: RefCell<Option<mpsc::Sender<SiloMessages>>>,

    pub dsv: views::data_sources::DataSources,
    pub editor_pane: views::editor_pane::EditorPane,
}

impl MainWindowImpl {
    //     pub fn set_silo(&self, silo: Silo) {
    //         info!("MainWindowImpl::set_silo()");
    //
    //         self.silo.replace(Some(silo));
    //     }

    pub fn process_message(&self, msg: SiloMessages) {
        info!("MainWindowImpl::process_message()");

        match msg {
            SiloMessages::ApplicationExit => {
                debug!("MainWindowImpl::process_message() SiloMessages::ApplicationExit");
            }
            SiloMessages::ApplicationExitRequest => {
                debug!("MainWindowImpl::process_message() SiloMessages::ApplicationExitRequest");
            }
            SiloMessages::RequestPassword(user, sender) => {
                debug!("MainWindowImpl::process_message() SiloMessages::RequestPassword");
                self.show_password_dialog(user, sender);
            }
            SiloMessages::DataSourceNew(plugin_name) => {
                debug!("MainWindowImpl::process_message() SiloMessages::DataSourceNew");
                self.data_source_new(&plugin_name);
            }
            SiloMessages::DataSourceAdd(ds) => {
                debug!("MainWindowImpl::process_message() DataSourceAdd {:?}", ds);
                self.data_source_add(ds);
            }
            SiloMessages::DataSourcesSave => {
                self.save_datasources();
            }
        }
    }

    pub fn send(&self, msg: SiloMessages) {
        info!("MainWindowImpl::send()");

        glib::MainContext::default().spawn_local(glib::clone!(
            #[weak(rename_to = window)]
            self,
            async move {
                info!("here");
                let _ = window.tx.borrow().as_ref().unwrap().send(msg).await;
            }
        ));
    }

    fn show_password_dialog(
        &self,
        user: Option<String>,
        sender: Arc<Mutex<Option<oneshot::Sender<SiloPluginMessages>>>>,
    ) {
        info!("MainWindowImpl::show_password_dialog()");

        let obj = self.obj();
        if let Some(app) = obj.application() {
            if let Ok(model) = app.downcast::<crate::app::App>() {
                let dialog = windows::password::PasswordDialog::new(&model);

                dialog.set_sender(sender);
                dialog.set_user(user);

                // dialog.set_parent(obj.upcast_ref::<gtk::Widget>());
                dialog.set_modal(true);
                dialog.set_transient_for(Some(obj.upcast_ref::<gtk::Window>()));
                dialog.present();
            } else {
                error!(
                    "MainWindowImpl::show_password_dialog() unable to obtain application object [2]"
                );
            }
        } else {
            error!(
                "MainWindowImpl::show_password_dialog() unable to obtain application object [1]"
            );
        }
    }

    fn data_source_new(&self, plugin_name: &str) {
        info!("MainWindowImpl::datasource_new()");

        let borrowed = self.silo.borrow();
        let silo = borrowed.as_ref().expect("Silo object expected");

        if let Some(plugin) = silo.get_plugin(&plugin_name.to_string()) {
            // todo
            let widget = plugin.build_connection_editor();
            self.editor_pane.add_editor(plugin_name, widget);
        } else {
            error!(
                "MainWindowImpl::datasource_new() plugin not found [{}]",
                plugin_name
            );
        }
    }

    fn data_source_add(&self, ds: DataSource) {
        info!("MainWindowImpl::data_source_add()");
        self.dsv.data_source_add(ds);
    }

    fn save_datasources(&self) {
        info!("MainWindowImpl::save_datasources()");

        self.save_settings();
    }

    fn save_settings(&self) {
        info!("MainWindowImpl::save_settings()");

        if let Some(dirs) = directories::ProjectDirs::from("com", "devphilplus", "silo") {
            let config_dir = dirs.config_dir();
            let _ = std::fs::create_dir_all(&config_dir);

            let config_file = config_dir.join("config.json");

            let sources_file = config_dir.join("sources.json");
        }
    }

    fn restore_settings(&self) {
        info!("MainWindowImpl::restore_settings()");
    }

    fn build_header_bar_menu(&self) -> gio::Menu {
        info!("MainWindowImpl::build_header_bar_menu()");

        let menu = gio::Menu::new();

        menu.append(Some("_File"), None);

        let section = gio::Menu::new();

        let item = gio::MenuItem::new(Some("_test_show_pw"), Some("win.show_password_dialog"));
        section.append_item(&item);

        let item = gio::MenuItem::new(Some("_save_datasources"), Some("win.datasources-save"));
        section.append_item(&item);

        let item = gio::MenuItem::new(Some("_Quit"), Some("win.quit"));
        section.append_item(&item);

        menu.append_section(None, &section);

        return menu;
    }

    fn build_status_bar(&self) -> gtk::Box {
        info!("MainWindowImpl::build_status_bar()");

        let lbl = gtk::Label::builder()
            .label("Ready")
            .tooltip_text("Ready")
            .build();

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .hexpand(true)
            .vexpand(false)
            .margin_start(4)
            .margin_top(2)
            .margin_bottom(2)
            .build();
        container.append(&lbl);

        return container;
    }
}

#[glib::object_subclass]
impl ObjectSubclass for MainWindowImpl {
    const NAME: &'static str = "AppWindowImpl";
    type Type = super::MainWindow;
    type ParentType = adw::ApplicationWindow;
}

impl ObjectImpl for MainWindowImpl {
    fn constructed(&self) {
        info!("MainWindowImpl::constructed");

        self.parent_constructed();

        let (tx, mut rx) = mpsc::channel::<SiloMessages>(CAPACITY);
        self.tx.replace(Some(tx.clone()));

        glib::MainContext::default().spawn_local(glib::clone!(
            #[weak(rename_to = window)]
            self,
            async move {
                while let Some(msg) = rx.recv().await {
                    debug!("MainWindowImpl::constructed() msg {:?}", msg);
                    window.process_message(msg);
                }
            }
        ));

        let menu_btn = gtk::MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .tooltip_text("Main Menu")
            .menu_model(&self.build_header_bar_menu())
            .build();

        let img = gtk::Image::from_resource("/org/devphilplus/silo/images/silo.svg");
        let title = gtk::Label::builder().label("Silo").build();
        let title_widget = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(4)
            .build();
        title_widget.append(&img);
        title_widget.append(&title);

        let header_bar = adw::HeaderBar::builder()
            .hexpand(true)
            .title_widget(&title_widget)
            .build();
        header_bar.pack_start(&menu_btn);

        // content
        self.dsv.set_hexpand(true);
        self.dsv.set_vexpand(true);

        self.editor_pane.set_hexpand(true);
        self.editor_pane.set_vexpand(true);

        let pane_content = gtk::Paned::builder()
            .orientation(gtk::Orientation::Horizontal)
            .hexpand(true)
            .vexpand(true)
            .resize_start_child(true)
            .shrink_start_child(true)
            .position(150)
            .build();
        pane_content.set_start_child(Some(&self.dsv));
        pane_content.set_end_child(Some(&self.editor_pane));

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(true)
            .hexpand(true)
            .build();

        container.append(&header_bar);
        container.append(&pane_content);
        container.append(&self.build_status_bar());

        let obj = self.obj();
        obj.set_content(Some(&container));

        crate::actions::setup_actions(&obj);

        // initialize silo and plugins
        let mut silo = silo_api::silo::Silo::new();

        let plugin = postgres::PostgresPlugin::new(tx.clone());
        let boxed: Box<dyn Plugin + '_> = Box::new(plugin);
        silo.register_plugin(boxed);

        self.silo.replace(Some(silo));

        self.restore_settings();
    }
}

impl WindowImpl for MainWindowImpl {}

impl WidgetImpl for MainWindowImpl {}

impl ApplicationWindowImpl for MainWindowImpl {}

impl AdwApplicationWindowImpl for MainWindowImpl {}
