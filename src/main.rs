// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use lipsum::lipsum;
use log::info;
use rand::{Rng, RngCore};
use slint::{Model, SharedString};
use std::error::Error;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    init_env();

    info!("It begins");

    let ui = AppWindow::new()?;

    let state = ui.global::<AppState>();

    state.set_dm_list(
        [
            User {
                name: "User 1".into(),
            },
            User {
                name: "User 2".into(),
            },
            User {
                name: "User 3".into(),
            },
        ]
        .into(),
    );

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

    let mut messages: Vec<Message> = Vec::new();
    for i in 0..1000 {
        let direction = if rand::rng().next_u32() % 2 == 0 {
            MessageDirection::Send
        } else {
            MessageDirection::Receive
        };

        messages.push(Message {
            content: SharedString::from(lipsum(rand::rng().random_range(5..100))),
            direction: direction,
            time_ago: SharedString::from(format!("{}m", i)),
        });
    }

    state.set_room_messages(messages.as_slice().into());

    let first = state.get_dm_list().iter().next().unwrap();

    state.set_selected_room(RoomSelection {
        name: first.name,
        room_kind: RoomKind::Dm,
    });

    ui.run()?;

    Ok(())
}

fn init_env() {
    if let Err(_) = std::env::var("RUST_LOG") {
        std::env::set_var("RUST_LOG", "info");
    }

    env_logger::init();
}
