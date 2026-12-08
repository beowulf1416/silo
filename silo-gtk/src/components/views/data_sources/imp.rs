use gtk::{gio, gio::prelude::*, glib, prelude::*, subclass::prelude::*};
use std::cell::{Cell, RefCell};
use std::sync::Arc;
use tracing::{debug, error, info};

// use crate::components::views::data_sources::node::Node;
use silo_api::{
    Plugin,
    components::node::Node,
    node::{DataSource, NodeData},
};

#[derive(Debug)]
struct DataSourceNodeData {
    pub ds: DataSource,
}

impl DataSourceNodeData {}

impl NodeData for DataSourceNodeData {
    fn name(&self) -> String {
        return self.ds.name.clone();
    }

    fn dsn(&self) -> String {
        return self.ds.dsn.clone();
    }

    fn kind(&self) -> silo_api::node::NodeKind {
        return silo_api::node::NodeKind::DataSource;
    }

    fn get_plugin(&self) -> Arc<dyn Plugin> {
        return self.ds.plugin.clone();
    }

    fn get_parent_node(&self) -> Option<Arc<dyn NodeData>> {
        return None;
    }
}

#[derive(Debug)]
pub struct DataSourcesImpl {
    pub sources: RefCell<Vec<DataSource>>,
    pub(super) store: gio::ListStore,
}

impl DataSourcesImpl {
    fn build_header(&self) -> gtk::Box {
        info!("DataSourcesImpl::build_header()");

        let label = gtk::Label::builder()
            .label("Data Sources")
            .tooltip_text("Data Sources")
            .build();

        let img_sources = gtk::Image::from_resource("/org/devphilplus/silo/images/data_source.svg");

        let wrapper_header = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .build();
        wrapper_header.append(&img_sources);
        wrapper_header.append(&label);

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(false)
            .hexpand(true)
            .margin_start(4)
            .margin_top(4)
            .margin_bottom(4)
            .build();
        container.append(&wrapper_header);

        return container;
    }

    fn build_new_datasource_menu(&self) -> gio::Menu {
        let menu = gio::Menu::new();

        let section = gio::Menu::new();

        let item = gio::MenuItem::new(Some("SQLite"), Some("datasource-new"));
        item.set_action_and_target_value(Some("win.datasource-new"), Some(&"sqlite".to_variant()));
        section.append_item(&item);

        let item = gio::MenuItem::new(Some("Postgres"), Some("datasource-new"));
        item.set_action_and_target_value(
            Some("win.datasource-new"),
            Some(&"postgres".to_variant()),
        );
        section.append_item(&item);

        let item = gio::MenuItem::new(Some("MySQL"), Some("datasource-new"));
        item.set_action_and_target_value(Some("win.datasource-new"), Some(&"mysql".to_variant()));
        section.append_item(&item);

        menu.append_section(Some("SQL"), &section);

        let section = gio::Menu::new();
        section.append(Some("MongoDB"), Some("win.datasource-new-mongodb"));
        menu.append_section(Some("NoSQL"), &section);

        return menu;
    }

    fn build_toolbar(&self) -> gtk::Box {
        info!("DataSourcesImpl::build_toolbar()");

        // // todo - check if resource exists
        // let data = gio::resources_lookup_data(
        //     "/org/devphilplus/silo/images/database_add.svg",
        //     gio::ResourceLookupFlags::NONE,
        // );
        // debug!("Resource lookup result: {:?}", data.is_ok());

        let img_new_ds = gtk::Image::from_resource("/org/devphilplus/silo/images/database_add.svg");
        let img_remove_ds =
            gtk::Image::from_resource("/org/devphilplus/silo/images/database_remove.svg");

        let btn_new = gtk::MenuButton::builder()
            .label("New Data Source")
            .tooltip_text("New Data Source")
            .css_classes(vec!["btn", "flat"])
            // .icon_name("data-source-add-symbolic")
            .child(&img_new_ds)
            .menu_model(&self.build_new_datasource_menu())
            .build();

        let btn_remove = gtk::Button::builder()
            .label("Remove Data Source")
            .tooltip_text("Remove Data Source")
            .css_classes(vec!["btn", "flat"])
            // .icon_name("data-source-add-symbolic")
            .child(&img_remove_ds)
            .build();

        let wrapper_toolbar = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .margin_start(4)
            .margin_top(2)
            .margin_bottom(2)
            .build();
        wrapper_toolbar.append(&btn_new);
        wrapper_toolbar.append(&btn_remove);

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(false)
            .hexpand(true)
            .margin_start(4)
            .margin_top(4)
            .margin_bottom(4)
            .build();
        container.append(&wrapper_toolbar);

        return container;
    }

    fn build_name_column(&self) -> gtk::ColumnViewColumn {
        info!("DataSources::build_name_column()");

        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(|_factory, item| {
            info!("DataSources::factory.connect_setup()");

            let litem = item.downcast_ref::<gtk::ListItem>().unwrap();

            let label = gtk::Label::new(None);
            label.set_xalign(0.0);

            let expander = gtk::TreeExpander::new();
            expander.set_child(Some(&label));

            litem.set_child(Some(&expander));
        });

        factory.connect_bind(move |_factory, item| {
            info!("DataSources::factory.connect_bind()");

            let litem = item
                .downcast_ref::<gtk::ListItem>()
                .expect("expecting gtk::ListItem");

            let row = litem
                .item()
                .and_downcast::<gtk::TreeListRow>()
                .expect("expecting gtk::TreeListRow");
            row.connect_expanded_notify(|r| {
                if r.is_expanded() {
                    info!("connect_expanded_notify()");
                }
            });

            let expander = litem
                .child()
                .and_downcast::<gtk::TreeExpander>()
                .expect("expecting gtk::TreeExpander");
            expander.set_list_row(Some(&row));

            let label = expander
                .child()
                .and_downcast::<gtk::Label>()
                .expect("expecting gtk::Label");

            // let obj = row
            //     .item()
            //     .and_downcast::<glib::BoxedAnyObject>()
            //     .expect("expecting BoxedAnyObject");
            // let ds_ref = obj.borrow::<DataSource>();
            // label.set_label(ds_ref.name.as_str());

            let node = row.item().and_downcast::<Node>().expect("Node expected");
            label.set_label(&node.name());
        });

        let column = gtk::ColumnViewColumn::new(Some("Name"), Some(factory));
        column.set_expand(true);
        return column;
    }

    fn create_child_model(obj: &Node) -> Option<gio::ListModel> {
        info!("DataSources::create_child_model()");

        // let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        // return Some(store.upcast());

        let store = obj.get_child_nodes();
        return Some(store.upcast());
    }

    fn build_treeview(&self) -> gtk::Box {
        info!("DataSources::build_treeview()");

        let model = gtk::TreeListModel::new(self.store.clone(), false, false, move |obj| {
            //             let boxed = obj
            //                 .downcast_ref::<glib::BoxedAnyObject>()
            //                 .expect("//todo BoxedAnyObject");
            //
            //             return Self::create_child_model(&boxed);

            let node = obj.downcast_ref::<Node>().expect("Node expected");
            debug!("node {:?}", node);
            return Self::create_child_model(&node);
        });

        let selection = gtk::SingleSelection::builder().model(&model).build();

        let tv = gtk::ColumnView::builder()
            .hexpand(true)
            .vexpand(true)
            .model(&selection)
            .build();
        tv.append_column(&self.build_name_column());

        let sw = gtk::ScrolledWindow::builder()
            .hexpand(true)
            .vexpand(true)
            .has_frame(true)
            .child(&tv)
            .build();

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(true)
            .hexpand(true)
            .margin_start(4)
            .margin_top(4)
            .margin_bottom(4)
            .build();
        container.append(&sw);

        return container;
    }

    pub fn data_source_add(&self, ds: DataSource) {
        info!("DataSourcesImpl::data_source_add()");

        // self.sources.borrow_mut().append(other);
        // self.store.append(&glib::BoxedAnyObject::new(ds));

        let plugin = ds.clone().plugin;

        debug!("DataSourcesImpl::data_source_add() plugin {:?}", plugin);

        let data = Arc::new(DataSourceNodeData { ds: ds });
        let node = Node::new(data);
        self.store.append(&node);
    }
}

impl Default for DataSourcesImpl {
    fn default() -> Self {
        return Self {
            sources: RefCell::new(vec![]),
            // store: gio::ListStore::new::<glib::BoxedAnyObject>(),
            store: gio::ListStore::new::<Node>(),
        };
    }
}

#[glib::object_subclass]
impl ObjectSubclass for DataSourcesImpl {
    const NAME: &'static str = "DataSourcesImpl";
    type Type = super::DataSources;
    type ParentType = gtk::Box;
}

impl ObjectImpl for DataSourcesImpl {
    fn constructed(&self) {
        self.parent_constructed();

        let container = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(true)
            .hexpand(true)
            .build();
        container.append(&self.build_header());
        container.append(&self.build_toolbar());
        container.append(&self.build_treeview());

        let obj = self.obj();
        obj.append(&container);
    }
}

impl WidgetImpl for DataSourcesImpl {}

impl BoxImpl for DataSourcesImpl {}
