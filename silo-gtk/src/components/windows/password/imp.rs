use adw::{prelude::*, subclass::prelude::*};
use gtk::glib;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot::Sender;
use tracing::info;

use silo_api::SiloPluginMessages;

#[derive(Debug, Default)]
pub struct PasswordDialogImpl {
    pub(super) user: RefCell<Option<String>>,
    pub(super) plugin_sender: RefCell<Option<Sender<SiloPluginMessages>>>,

    pub entry_user: gtk::Entry,
    pub entry_pw: gtk::PasswordEntry,
}

impl PasswordDialogImpl {
    pub fn set_sender(&self, sender: Arc<Mutex<Option<Sender<SiloPluginMessages>>>>) {
        info!("PasswordDialogImpl::set_sender()");

        if let Ok(mut guard) = sender.lock() {
            self.plugin_sender.replace(guard.take());
        }
        // self.plugin_sender.replace(Some(sender));
    }

    pub fn set_user(&self, user: Option<String>) {
        info!("PasswordDialogImpl::set_sender()");
        self.user.replace(user);
        self.entry_user
            .set_text(self.user.borrow().as_ref().expect("User name expected"));
    }
}

#[glib::object_subclass]
impl ObjectSubclass for PasswordDialogImpl {
    const NAME: &'static str = "PasswordDialogImpl";
    type Type = super::PasswordDialog;
    type ParentType = adw::ApplicationWindow;
}

impl ObjectImpl for PasswordDialogImpl {
    fn constructed(&self) {
        info!("PasswordDialogImpl::constructed");

        self.parent_constructed();

        let obj = self.obj();
        let window = obj.upcast_ref::<gtk::Window>();

        let header_bar = adw::HeaderBar::builder()
            .hexpand(true)
            .decoration_layout(":close")
            .build();

        let grid = gtk::Grid::builder()
            .margin_start(12)
            .margin_end(12)
            .margin_top(12)
            .margin_bottom(12)
            .row_spacing(6)
            .column_spacing(6)
            .build();

        let lbl = gtk::Label::builder()
            .label("User")
            .tooltip_text("User")
            .build();
        let img =
            gtk::Image::from_resource("/org/devphilplus/silo/plugins/postgres/images/account.svg");

        self.entry_user.set_placeholder_text(Some("User Name"));
        self.entry_user
            .set_secondary_icon_paintable(Some(&img.paintable().expect("Expected gtk::Image")));
        self.entry_user.connect_has_focus_notify(move |entry| {
            if entry.has_focus() && entry.text().is_empty() {
                entry.add_css_class("error");
            } else {
                entry.remove_css_class("error");
            }
        });

        grid.attach(&lbl, 0, 0, 1, 1);
        grid.attach(&self.entry_user, 1, 0, 1, 1);

        let lbl = gtk::Label::builder()
            .label("Password")
            .tooltip_text("Password")
            .build();
        self.entry_pw.set_placeholder_text(Some("Password"));
        self.entry_pw.set_show_peek_icon(true);
        self.entry_pw.connect_has_focus_notify(move |entry| {
            if entry.has_focus() && entry.text().is_empty() {
                entry.add_css_class("error");
            } else {
                entry.remove_css_class("error");
            }
        });

        grid.attach(&lbl, 0, 1, 1, 1);
        grid.attach(&self.entry_pw, 1, 1, 1, 1);

        let container_actions = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .hexpand(true)
            .halign(gtk::Align::End)
            .spacing(2)
            .build();

        let image = gtk::Image::from_icon_name("process-stop-symbolic");
        let label = gtk::Label::new(Some("Cancel"));
        let box_btn = gtk::Box::builder().spacing(2).build();
        box_btn.append(&image);
        box_btn.append(&label);

        let btn_cancel = gtk::Button::builder()
            // .label("Cancel")
            .tooltip_text("Cancel")
            // .icon_name("process-stop-symbolic")
            .child(&box_btn)
            .build();
        btn_cancel.connect_clicked(glib::clone!(
            #[weak]
            window,
            move |_btn| {
                window.close();
            }
        ));

        let image = gtk::Image::from_icon_name("emblem-ok-symbolic");
        let label = gtk::Label::new(Some("Ok"));
        let box_btn = gtk::Box::builder().spacing(2).build();
        box_btn.append(&image);
        box_btn.append(&label);

        let btn_ok = gtk::Button::builder()
            // .label("Ok")
            .tooltip_text("Ok")
            // .icon_name("emblem-ok-symbolic")
            .child(&box_btn)
            .build();

        btn_ok.connect_clicked(glib::clone!(
            #[weak]
            window,
            #[weak(rename_to = this)]
            self,
            move |_btn| {
                let tx = this.plugin_sender.borrow_mut().take().unwrap();
                let _ = tx.send(SiloPluginMessages::Password(
                    this.entry_pw.text().to_string(),
                ));

                window.close();
            }
        ));

        container_actions.append(&btn_cancel);
        container_actions.append(&btn_ok);
        grid.attach(&container_actions, 1, 2, 1, 1);

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(true)
            .hexpand(true)
            .build();

        container.append(&header_bar);
        container.append(&grid);

        obj.set_content(Some(&container));
    }
}

impl WindowImpl for PasswordDialogImpl {}

impl WidgetImpl for PasswordDialogImpl {}

impl ApplicationWindowImpl for PasswordDialogImpl {}

impl AdwApplicationWindowImpl for PasswordDialogImpl {}
