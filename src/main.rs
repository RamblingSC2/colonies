use std::sync::Arc;
use tokio::{sync::RwLock};

mod state;
mod connection;
mod validation;
mod constants;
mod execution;

use connection::Server;

#[tokio::main]
async fn main() {
    let state = Arc::new(RwLock::new(state::GameState::default()));
    let mut server = match Server::new("127.0.0.1:49152", 1, state.clone()).await {
        Ok(ok) => ok,
        Err(err) => {
            println!("Server couldn't be created: {}", err);
            return;
        }
    };
    
    server.wait_for_players().await.unwrap();
    server.start().await.unwrap();

    loop {
        let player = server.next_player();

        {
            let mut state = state.write().await;
            
            state.update_state_expeditions();
            state.update_state_for_player(player);
        }

        if let Err(_) = player.give_turn().await {
            println!("Player Disconnected");
            break;
        }
        
        if let Err(_) = server.handle_turn().await {
            println!("Player Disconnected");
            break;
        }
    }
}
