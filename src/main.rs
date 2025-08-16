// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use log::info;
use std::error::Error;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    init_env();

    info!("It begins");

    let ui = AppWindow::new()?;

    let state = ui.global::<AppState>();

    state.set_room_list(
        [
            Room {
                name: "Room 1".into(),
            },
            Room {
                name: "Room 2".into(),
            },
            Room {
                name: "Room 3".into(),
            },
            Room {
                name: "Room 4".into(),
            },
        ]
        .into(),
    );

    ui.run()?;

    Ok(())
}

fn init_env() {
    if let Err(_) = std::env::var("SLINT_BACKEND") {
        std::env::set_var("SLINT_BACKEND", "winit-skia");
    }

    if let Err(_) = std::env::var("RUST_LOG") {
        std::env::set_var("RUST_LOG", "info");
    }

    env_logger::init();
}
