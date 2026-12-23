use colonies::{connection::{MessageType}, state::{GameState, PlayerID}};
use serde::{Deserialize, Serialize};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpStream};

pub struct GameConnection {
    pub stream: TcpStream,
}

/// Contains all the data a message can have.
/// Mostly used in json format.
#[derive(Deserialize, Serialize)]
pub struct Message {
    pub message_type: MessageType,
    pub state: Option<GameState>,
    pub player_id: Option<PlayerID>,
    pub ok: Option<bool>,
    pub msg: Option<String>
}

impl GameConnection {
    pub async fn send_data(&mut self, data: &[u8]) {
        let len = u32::try_from(data.len()).expect("Message too large");
        self.stream.write_all(&len.to_be_bytes()).await.expect("Disconnected from server: Sending len");
        self.stream.write_all(data).await.expect("Disconnected from server: Sending bytes");
    }

    pub async fn read_response(&mut self) -> Message {
        let len = self.stream.read_u32().await.expect("Disconnected from server: Reading len");

        let mut buf = vec![0; len as usize];
        self.stream.read_exact(&mut buf).await.expect("Disconnected from server: Reading bytes");
        let msg = String::from_utf8(buf).expect("Server sent a malformed packet: Invalid Utf-8");

        serde_json::from_str(
            &msg
        ).expect("Server sent a malformed packet: Invalid Json")
    }
}