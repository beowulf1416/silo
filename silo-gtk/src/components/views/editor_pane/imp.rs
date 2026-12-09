use gtk::{gio, gio::prelude::*, glib, prelude::*, subclass::prelude::*};
use std::cell::RefCell;
use std::collections::HashMap;
use tracing::{debug, error, info};

use silo_api::Plugin;

#[derive(Debug, Default)]
pub struct EditorPaneImpl {
    pub nb: gtk::Notebook,
}

impl EditorPaneImpl {
    fn init_editor_pane(&self) {
        info!("EditorPanelImpl::build_editor_pane()");

        // let nb = gtk::Notebook::builder().build();
        // return nb;

        self.nb.set_hexpand(true);
        self.nb.set_vexpand(true);
    }

    pub fn add_editor(&self, label: &str, editor: gtk::Widget) {
        info!("EditorPaneImpl::add_editor()");

        // build tab
        let icon = gtk::Image::builder()
            .icon_name("folder-visiting-symbolic")
            .build();

        let suffix = self.nb.n_pages();
        let label = gtk::Label::builder()
            .label(format!("{} ({})", label, suffix))
            .build();

        let btn_close = gtk::Button::builder()
            .tooltip_text("close")
            .icon_name("window-close-symbolic")
            .css_classes(vec!["btn", "flat"])
            .build();

        btn_close.connect_clicked(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_button| {
                debug!("close window requested {:?}", window.nb.current_page());
                let page_id = window.nb.current_page();
                window.nb.remove_page(page_id);

                // let _ = window.sender.borrow().as_ref().unwrap().send_blocking(
                //     ApplicationMessage::CloseEditorRequested(window.nb.current_page()),
                // );
            }
        ));

        let th = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(5)
            .build();
        th.append(&icon);
        th.append(&label);
        th.append(&btn_close);

        editor.set_hexpand(true);
        editor.set_vexpand(true);
        editor.set_widget_name("query_editor");

        let content = gtk::Box::builder()
            .hexpand(true)
            .vexpand(true)
            .margin_bottom(2)
            .margin_top(2)
            .margin_start(2)
            .margin_end(2)
            .build();
        content.append(&editor);

        let page_id = self.nb.append_page(&content, Some(&th));
        self.nb.set_current_page(Some(page_id));
    }
}

#[glib::object_subclass]
impl ObjectSubclass for EditorPaneImpl {
    const NAME: &'static str = "EditorPaneImpl";
    type Type = super::EditorPane;
    type ParentType = gtk::Box;
}

impl ObjectImpl for EditorPaneImpl {
    fn constructed(&self) {
        self.parent_constructed();

        self.init_editor_pane();

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(true)
            .hexpand(true)
            .build();
        container.append(&self.nb);

        let obj = self.obj();
        obj.append(&container);
    }
}

impl WidgetImpl for EditorPaneImpl {}

impl BoxImpl for EditorPaneImpl {}
