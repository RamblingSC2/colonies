use std::sync::atomic::AtomicU8;

use colonies::state::GameState;
use tauri::*;
use tokio::net::TcpStream;
use tokio::sync::Mutex;

use crate::api::GameConnection;
use crate::state::AppState;

mod api;
mod state;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let addr = match std::env::args().collect::<Vec<String>>().get(1) {
        Some(port) => port.clone(),
        None => "127.0.0.1".to_string(),
    };

    let port = match std::env::args().collect::<Vec<String>>().get(1) {
        Some(port) => {
            match port.parse() {
                Ok(ok) => ok,
                Err(err) => {
                    panic!("{err}");
                },
            }
        },
        None => 49152,
    };

    tauri::Builder::default()
        .setup(move |app| {
            let stream = tauri::async_runtime::block_on(async {
                TcpStream::connect((addr.as_str(), port)).await
            }).expect(&format!("Couldn't connect to host ({}, {})", addr, port));

            app.manage(AppState {
                conn: Mutex::new(GameConnection {
                    stream: stream,
                }),
                state: Mutex::new(GameState::default()),
                player_id: AtomicU8::new(0)
            });

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            api::end_turn, 
            api::wait_for_start, 
            api::get_state,
            api::buy_colony,
            api::train_units,
            api::upgrade_colony,
            api::create_expedition,
            api::wait_for_turn
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}