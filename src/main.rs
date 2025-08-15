// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use log::info;
use std::error::Error;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();

    info!("It begins");

    let ui = AppWindow::new()?;

    let state = ui.global::<AppState>();

    state.set_room_list([
        Room{name: "Room 1".into()},
        Room{name: "Room 2".into()},
        Room{name: "Room 3".into()},
        Room{name: "Room 4".into()},
    ].into());

    ui.run()?;

    Ok(())
}
