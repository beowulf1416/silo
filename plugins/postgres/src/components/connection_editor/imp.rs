use gtk::{gio::prelude::*, glib, prelude::*, subclass::prelude::*};
use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex};
use tokio::sync::*;
use tracing::{debug, error, info};

use silo_api::{Plugin, SiloError, SiloMessages, SiloPluginMessages, node::DataSource};

use crate::PostgresPlugin;

#[derive(Debug, Default)]
pub struct ConnectionEditorImpl {
    pub(super) plugin: RefCell<Option<PostgresPlugin>>,

    pub(super) sender: RefCell<Option<mpsc::Sender<SiloMessages>>>,

    pub(super) entry_name: gtk::Entry,
    pub(super) entry_db: gtk::Entry,
    pub(super) entry_host: gtk::Entry,
    pub(super) entry_port: gtk::SpinButton,
    pub(super) entry_user: gtk::Entry,
    // pub(super) entry_pw: gtk::PasswordEntry,
    pub(super) entry_uri: gtk::Entry,

    pub pw: RefCell<String>,

    pub(super) label_test: gtk::Label,
    pub(super) btn_test: gtk::Button,
    pub(super) btn_save: gtk::Button,
}

impl ConnectionEditorImpl {
    fn build_url(&self, pw: &str) -> String {
        let host = self.entry_host.text().to_string();
        let port = self.entry_port.text().to_string();
        let user = self.entry_user.text().to_string();
        let db = self.entry_db.text().to_string();
        let url = format!("postgres://{user}:{pw}@{host}:{port}/{db}");

        return url;
    }

    fn test_connection(&self, pw: &str) {
        info!("ConnectionEditorImpl::test_connection()");

        let pw_clone = String::from(pw);
        let url = self.build_url(&pw);

        glib::MainContext::default().spawn_local(glib::clone!(
            #[weak(rename_to = window)]
            self,
            async move {
                let runtime = silo_api::get_runtime();
                match runtime
                    .spawn(async move {
                        sqlx::postgres::PgPoolOptions::new()
                            .max_connections(1)
                            .connect(&url)
                            .await
                    })
                    .await
                {
                    Err(e) => {
                        error!("ConnectionEditorImpl::test_connection() error {:?}", e);
                    }
                    Ok(Err(e)) => {
                        error!("ConnectionEditorImpl::test_connection() error {:?}", e);
                    }
                    Ok(Ok(result)) => {
                        debug!(
                            "ConnectionEditorImpl::test_connection() result {:?}",
                            result
                        );

                        // save this password
                        window.pw.replace(pw_clone);
                        window.btn_save.set_sensitive(true);
                    }
                }
            }
        ));
    }

    fn save_connection(&self) {
        info!("ConnectionEditorImpl::save_connection()");

        let name = self.entry_name.text().to_string();
        let db = self.entry_db.text().to_string();
        let user = self.entry_user.text().to_string();
        let host = self.entry_host.text().to_string();
        let port = self.entry_port.text().to_string();

        let url = self.build_url(&self.pw.borrow());

        // create connection pool
        glib::MainContext::default().spawn_local(glib::clone!(
            #[weak(rename_to = window)]
            self,
            async move {
                let runtime = silo_api::get_runtime();
                match runtime
                    .spawn(async move {
                        sqlx::postgres::PgPoolOptions::new()
                            .max_connections(5)
                            .connect(&url)
                            .await
                    })
                    .await
                {
                    Err(e) => {
                        error!("PostgresPlugin::save_connection() error {:?}", e);
                    }
                    Ok(Err(e)) => {
                        error!("PostgresPlugin::save_connection() error {:?}", e);
                    }
                    Ok(Ok(pool)) => {
                        let mut plugin = window
                            .plugin
                            .borrow_mut()
                            .clone()
                            .expect("PostgresPlugin expected");

                        if let Err(e) = plugin.add_pool(&name, pool) {
                            error!("PostgresPlugin::save_connection() unable to add {} data source to pool {:?}", name, e);
                        }

                        // let plugin = window.plugin.borrow().clone().expect("Plugin expected");
                        let ds =
                            DataSource::new(Arc::new(plugin), &db, &name, serde_json::json!({}));

                        let sender = {
                            let borrowed = window.sender.borrow();
                            borrowed.clone().expect("Sender expected")
                        };

                        if let Err(e) = sender.send(SiloMessages::DataSourceAdd(ds)).await {
                            error!("ConnectionEditorImpl::save_connection() error {:?}", e);
                        }
                    }
                }
            }
        ));
    }

    fn build_toolbar(&self) -> gtk::Box {
        // test button
        let img = gtk::Image::from_resource(
            "/org/devphilplus/silo/plugins/postgres/images/connection.svg",
        );

        self.btn_test.set_label("Test");
        self.btn_test.set_tooltip_text(Some("Test connection"));
        self.btn_test.set_css_classes(&vec!["btn", "flat"]);
        self.btn_test.set_child(Some(&img));
        self.btn_test.set_sensitive(false);
        self.btn_test.connect_clicked(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_btn| {
                let user = if window.entry_user.text().is_empty() {
                    None
                } else {
                    Some(window.entry_user.text().to_string())
                };
                debug!("user {:?}", user);

                let sender = {
                    let borrowed = window.sender.borrow();
                    borrowed.clone().expect("Sender expected")
                };

                let (tx, rx) = oneshot::channel::<SiloPluginMessages>();

                glib::spawn_future_local(async move {
                    if let Err(e) = sender
                        .send(SiloMessages::RequestPassword(
                            user,
                            Arc::new(Mutex::new(Some(tx))),
                        ))
                        .await
                    {
                        error!("ConnectionEditorImpl::build_toolbar() error {:?}", e);
                    }

                    match rx.await {
                        Err(e) => {
                            error!("ConnectionEditorImpl::build_toolbar() error {:?}", e);
                        }
                        Ok(SiloPluginMessages::Password(password)) => {
                            debug!(
                                "ConnectionEditorImpl::build_toolbar() password {:?}",
                                password
                            );
                            // attempt to connect
                            window.test_connection(password.as_str());
                        }
                    }
                });
            }
        ));

        // save button
        let img =
            gtk::Image::from_resource("/org/devphilplus/silo/plugins/postgres/images/save.svg");

        self.btn_save.set_label("Save");
        self.btn_save.set_tooltip_text(Some("Save Connection"));
        self.btn_save.set_css_classes(&vec!["btn", "flat"]);
        self.btn_save.set_child(Some(&img));
        self.btn_save.set_sensitive(false);
        self.btn_save.connect_clicked(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_btn| {
                window.save_connection();
            }
        ));

        let container = gtk::Box::builder()
            .hexpand(true)
            .vexpand(false)
            .margin_start(4)
            .margin_top(2)
            .margin_bottom(2)
            .build();
        container.append(&self.btn_test);
        container.append(&self.btn_save);

        return container;
    }

    fn build_widget(&self) -> gtk::Grid {
        self.entry_name.set_tooltip_text(Some("Name"));
        self.entry_name.set_placeholder_text(Some("Name"));
        let img =
            gtk::Image::from_resource("/org/devphilplus/silo/plugins/postgres/images/name.svg");
        self.entry_name
            .set_icon_from_paintable(gtk::EntryIconPosition::Secondary, img.paintable().as_ref());

        self.entry_db.set_tooltip_text(Some("Database Name"));
        self.entry_db.set_placeholder_text(Some("Database"));
        let img =
            gtk::Image::from_resource("/org/devphilplus/silo/plugins/postgres/images/database.svg");
        self.entry_db
            .set_icon_from_paintable(gtk::EntryIconPosition::Secondary, img.paintable().as_ref());

        self.entry_host.set_tooltip_text(Some("Host"));
        self.entry_host.set_placeholder_text(Some("Host"));
        let img =
            gtk::Image::from_resource("/org/devphilplus/silo/plugins/postgres/images/host.svg");
        self.entry_host
            .set_icon_from_paintable(gtk::EntryIconPosition::Secondary, img.paintable().as_ref());

        self.entry_port.set_tooltip_text(Some("Port"));
        self.entry_port.set_adjustment(&gtk::Adjustment::new(
            0.0,
            0.0,
            u16::MAX as f64,
            1.0,
            1.0,
            0.0,
        ));
        self.entry_port.set_numeric(true);
        self.entry_port.set_value(5432 as f64);

        self.entry_user.set_tooltip_text(Some("User"));
        self.entry_user.set_placeholder_text(Some("User"));
        let img =
            gtk::Image::from_resource("/org/devphilplus/silo/plugins/postgres/images/account.svg");
        self.entry_user
            .set_icon_from_paintable(gtk::EntryIconPosition::Secondary, img.paintable().as_ref());

        self.entry_uri
            .set_tooltip_text(Some("Uniform Resource Identifier"));
        self.entry_uri
            .set_placeholder_text(Some("postgresql://user:[password]@host:port/database"));
        self.entry_uri.set_hexpand(true);
        self.entry_uri.set_editable(false);
        let img =
            gtk::Image::from_resource("/org/devphilplus/silo/plugins/postgres/images/link.svg");
        self.entry_uri
            .set_icon_from_paintable(gtk::EntryIconPosition::Secondary, img.paintable().as_ref());

        // initialize grid
        let grid = gtk::Grid::builder()
            .row_spacing(12)
            .column_spacing(12)
            .hexpand(true)
            .vexpand(true)
            .build();

        // row 0
        let label_name = gtk::Label::builder()
            .label("Name")
            .halign(gtk::Align::End)
            .build();

        grid.attach(&label_name, 0, 0, 1, 1);
        grid.attach(&self.entry_name, 1, 0, 1, 1);

        // row 1
        let label_db = gtk::Label::builder()
            .label("Database Name")
            .halign(gtk::Align::End)
            .build();

        grid.attach(&label_db, 0, 1, 1, 1);
        grid.attach(&self.entry_db, 1, 1, 1, 1);

        // row 2
        let label_host = gtk::Label::builder()
            .label("Host")
            .halign(gtk::Align::End)
            .build();

        grid.attach(&label_host, 0, 2, 1, 1);
        grid.attach(&self.entry_host, 1, 2, 1, 1);

        // row 3
        let label_port = gtk::Label::builder()
            .label("Port")
            .halign(gtk::Align::End)
            .build();

        grid.attach(&label_port, 0, 3, 1, 1);
        grid.attach(&self.entry_port, 1, 3, 1, 1);

        // row 4
        let label_user = gtk::Label::builder()
            .label("User")
            .halign(gtk::Align::End)
            .build();

        grid.attach(&label_user, 0, 4, 1, 1);
        grid.attach(&self.entry_user, 1, 4, 1, 1);

        // row 5
        let label_uri = gtk::Label::builder()
            .label("URI")
            .halign(gtk::Align::End)
            .build();

        grid.attach(&label_uri, 0, 5, 1, 1);
        grid.attach(&self.entry_uri, 1, 5, 1, 1);

        // row 6
        self.label_test.set_halign(gtk::Align::Start);
        self.label_test.set_hexpand(true);
        // self.label_test.set_vexpand(true);
        self.label_test.set_wrap(true);
        grid.attach(&self.label_test, 0, 6, 2, 1);

        return grid;
    }

    fn attach_handlers(&self) {
        info!("ConnectionEditorImpl::attach_handlers()");

        // update uri entry value when
        // db, host, port, user change
        let update_uri = {
            let eh = self.entry_host.clone();
            let ep = self.entry_port.clone();
            let eu = self.entry_user.clone();
            let ed = self.entry_db.clone();
            let euri = self.entry_uri.clone();

            move || {
                let user = eu.text();
                let host = eh.text();
                let port = ep.text();
                let db = ed.text();

                let uri = format!("postgresql://{user}:[password]@{host}:{port}/{db}");
                euri.set_text(&uri);
            }
        };

        let update_btn_test = |window: &Self| {
            window.btn_test.set_sensitive(
                !(window.entry_name.text().is_empty()
                    && window.entry_db.text().is_empty()
                    && window.entry_user.text().is_empty()),
            );
        };

        let attach_focus_controller = |entry: &gtk::Entry| {
            let focus_ctl = gtk::EventControllerFocus::new();
            focus_ctl.connect_leave(glib::clone!(
                #[weak(rename_to = window)]
                self,
                move |ctl| {
                    if let Some(widget) = ctl.widget() {
                        if let Ok(entry) = widget.downcast::<gtk::Entry>() {
                            if entry.text().is_empty() {
                                entry.add_css_class("error");
                            } else {
                                entry.remove_css_class("error");
                            }
                            update_btn_test(&window);
                        }
                    }
                }
            ));

            entry.add_controller(focus_ctl);
        };

        attach_focus_controller(&self.entry_name);
        attach_focus_controller(&self.entry_db);

        let update_uri_cloned = update_uri.clone();
        self.entry_host.connect_changed(move |_entry| {
            update_uri_cloned();
        });
        attach_focus_controller(&self.entry_host);

        let update_uri_cloned = update_uri.clone();
        self.entry_port.connect_changed(move |_| {
            update_uri_cloned();
        });

        let update_uri_cloned = update_uri.clone();
        self.entry_user.connect_changed(move |_entry| {
            update_uri_cloned();
        });
        attach_focus_controller(&self.entry_user);
    }
}

#[glib::object_subclass]
impl ObjectSubclass for ConnectionEditorImpl {
    const NAME: &'static str = "ConnectionEditorImpl";
    type Type = super::ConnectionEditor;
    type ParentType = gtk::Box;
}

impl ObjectImpl for ConnectionEditorImpl {
    fn constructed(&self) {
        self.parent_constructed();

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(true)
            .hexpand(true)
            .margin_start(4)
            .margin_end(4)
            .margin_top(4)
            .margin_bottom(4)
            .build();
        container.append(&self.build_toolbar());
        container.append(&self.build_widget());

        let obj = self.obj();
        obj.append(&container);

        self.attach_handlers();
    }
}

impl WidgetImpl for ConnectionEditorImpl {}

impl BoxImpl for ConnectionEditorImpl {}
