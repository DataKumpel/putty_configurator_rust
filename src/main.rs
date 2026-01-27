mod ui;
mod connections;
mod config;
mod manager;

use iced::Application;
use ui::app::ConnectionManager;

pub fn main() -> iced::Result {
    tracing_subscriber::fmt::init();

    ConnectionManager::run(Default::default())
}
