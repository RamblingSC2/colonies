use std::sync::atomic::AtomicU8;

use colonies::{connection::Action, state::GameState};
use tokio::sync::Mutex;

use crate::api::GameConnection;

pub struct AppState {
    pub state: Mutex<GameState>,
    pub conn: Mutex<GameConnection>,
    pub player_id: AtomicU8
}


impl AppState {
    pub async fn send_action(&self, action: &Action) -> Result<(), String> {
        let mut conn = self.conn.lock().await;

        conn.send_data(&serde_json::to_vec(action).unwrap()).await;
        let res = conn.read_response().await;

        if let Some(state) = res.state {
            *self.state.lock().await = state;
        }

        if res.ok.unwrap_or(true) {
            Ok(())
        } else {
            Err(res.msg.unwrap())
        }
    }
}