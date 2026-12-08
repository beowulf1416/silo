pub mod actions;
pub mod app;
pub mod components;
pub mod plugins;

use gtk::prelude::*;
use tracing::info;

use crate::app::App;

const APP_ID: &str = "org.devphilplus.silo";
static APP_NAME: &str = "Silo";

fn main() {
    tracing_subscriber::fmt::init();

    info!("Starting silo...");

    let app = App::new();
    app.run();
}
