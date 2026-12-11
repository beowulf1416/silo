use gtk::{gio, gio::prelude::*, glib, prelude::*, subclass::prelude::*};
use sourceview5::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use tracing::{debug, error, info};

use silo_api::Plugin;

// currently executing statement
const CURRENT_STATEMENT_EXEC_TAG_NAME: &str = "current-statement-exec";
const CURRENT_STATEMENT_COLOR: &str = "#30C5FF";

#[derive(Debug, Default)]
pub struct QueryEditorImpl {
    pub nb: gtk::Notebook,
    pub(super) view: sourceview5::View,
}

impl QueryEditorImpl {
    fn build_action_bar(&self) -> gtk::ActionBar {
        let btn_save = gtk::Button::builder()
            // .label("Save")
            .icon_name("save")
            .tooltip_text("Save")
            .css_classes(vec!["btn", "flat"])
            .build();
        btn_save.connect_clicked(|_button| {
            debug!("button save clicked");
        });

        let separator = gtk::Separator::builder()
            .orientation(gtk::Orientation::Horizontal)
            .build();

        let btn_execute = gtk::Button::builder()
            // .label("Save")
            .icon_name("system-play-start")
            .tooltip_text("Execute")
            .css_classes(vec!["btn", "flat"])
            .build();
        btn_execute.connect_clicked(|_button| {
            debug!("btn_execute clicked");
        });

        let action_bar = gtk::ActionBar::builder()
            .hexpand(true)
            .css_classes(vec!["action-bar"])
            .build();
        action_bar.pack_start(&btn_save);
        action_bar.pack_start(&separator);
        action_bar.pack_start(&btn_execute);

        return action_bar;
    }

    fn build_editor(&self) -> gtk::ScrolledWindow {
        let buffer = sourceview5::Buffer::new(None);
        buffer.set_highlight_syntax(true);
        if let Some(ref language) = sourceview5::LanguageManager::new().language("sql") {
            buffer.set_language(Some(language));
        }

        if let Some(ref scheme) = sourceview5::StyleSchemeManager::new().scheme("solarized-light") {
            buffer.set_style_scheme(Some(scheme));
        }

        self.view.set_buffer(Some(&buffer));
        self.init_source_view();

        let sv = gtk::ScrolledWindow::builder()
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .child(&self.view)
            .build();

        return sv;
    }

    fn init_source_view(&self) {
        self.view.set_monospace(true);
        self.view
            .set_background_pattern(sourceview5::BackgroundPatternType::Grid);
        self.view.set_show_line_numbers(true);
        self.view.set_highlight_current_line(true);
        // view.set_highlight_matching_brackets(true);
        self.view.set_tab_width(4);
        self.view.set_hexpand(true);
        self.view.set_vexpand(true);

        // set up current statement highlighting
        let tagtbl = self.view.buffer().tag_table();
        if tagtbl.lookup(CURRENT_STATEMENT_EXEC_TAG_NAME).is_none() {
            let tag = sourceview5::Tag::builder()
                .name(CURRENT_STATEMENT_EXEC_TAG_NAME)
                .background(CURRENT_STATEMENT_COLOR)
                .build();
            tagtbl.add(&tag);
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for QueryEditorImpl {
    const NAME: &'static str = "QueryEditorImpl";
    type Type = super::QueryEditor;
    type ParentType = gtk::Box;
}

impl ObjectImpl for QueryEditorImpl {
    fn constructed(&self) {
        self.parent_constructed();

        let paned = gtk::Paned::builder()
            .orientation(gtk::Orientation::Vertical)
            .hexpand(true)
            .vexpand(true)
            .shrink_start_child(false)
            .resize_start_child(false)
            .build();
        paned.set_start_child(Some(&self.build_editor()));

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(true)
            .hexpand(true)
            .build();
        container.append(&self.build_action_bar());
        container.append(&paned);

        let obj = self.obj();
        obj.append(&container);
    }
}

impl WidgetImpl for QueryEditorImpl {}

impl BoxImpl for QueryEditorImpl {}
