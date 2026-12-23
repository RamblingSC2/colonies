use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::{io::{Result}, net::{TcpListener, ToSocketAddrs}, sync::RwLock};

use crate::state::{Colony, GameState, Player, PlayerID};
use crate::connection::player::*;

/// Handles io of the server.
/// It creates a game and hosts a server on a given adress for players to connect to.
pub struct Server {
    listener: TcpListener,
    players: Vec<PlayerConnection>,
    started: bool,
    state: Arc<RwLock<GameState>>,
    current_player: u8,
}

/// Contains all the data a message can have.
/// Mostly used in json format.
#[derive(Serialize, Default)]
pub struct Message<'a> {
    pub message_type: MessageType,
    pub state: Option<&'a GameState>,
    pub player_id: Option<PlayerID>,
    pub ok: Option<bool>,
    pub msg: Option<&'static str>
}

/// Contains the different types of messages the server can send
#[derive(Serialize, Deserialize, Default, PartialEq, Eq, Clone)]
#[serde(into = "u8", try_from = "u8")]
#[repr(u8)]
pub enum MessageType {
    GameBegin = 0, // Game has begun
    GiveTurn = 1, // Now it is your turn
    Response = 2, // Your request went Ok or Failed

    #[default]
    Default = 100 // So that Message can implement default
}

impl From<MessageType> for u8 {
    fn from(s: MessageType) -> Self {
        s as u8
    }
}

impl TryFrom<u8> for MessageType {
    type Error = &'static str;
    
    fn try_from(value: u8) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            0 => Ok(MessageType::GameBegin),
            1 => Ok(MessageType::GiveTurn),
            2 => Ok(MessageType::Response),
            _ => Err("invalid number, you dummy"),
        }
    }
}




impl Server {
    /// Creates a new Server
    /// 
    /// # Arguments
    /// addr: Address to host the server
    /// player_amt: amount of players for the game
    /// state: Already created state
    pub async fn new<T: ToSocketAddrs>(addr: T, player_amt: u8, state: Arc<RwLock<GameState>>) -> Result<Self> {
        if player_amt == 0 {
            return Err(tokio::io::Error::new(tokio::io::ErrorKind::InvalidInput, "Amount of players must not be 0."));
        }

        let listener = TcpListener::bind(addr).await?;
        
        Ok(Server {
            listener,
            players: Vec::with_capacity(player_amt as usize),
            started: false,
            current_player: 0,
            state
        })
    }

    /// Waits for the set amount of players to join the game.
    pub async fn wait_for_players(&mut self) -> Result<()> {
        let mut state = self.state.write().await;

        println!("Waiting for \'{}\' players:", self.players.capacity());
        while self.players.len() != self.players.capacity() && let (stream, _) = self.listener.accept().await? {
            let id = self.players.len() as u8;

            self.players.push(
                PlayerConnection { 
                    conn: stream, 
                    id, 
                    state: self.state.clone()
                });

            let colony_id = state.current_colony_id;
            state.current_colony_id += 1;

            state.players.push(Player { 
                colonies: vec![
                    Colony {
                        id: colony_id,
                        iron: 100,
                        gold: 100,
                        stone: 100,
                        wood: 100,
                        houses: 10,
                        base_defense: 5,
                        ..Default::default()
                    }
                ], 
                id
            });

            println!("Player {} Connected", self.players.len());
        }

        println!("Finished waiting.\n");

        Ok(())
    }

    /// Sends a start message to all the clients containing the initial state, as well as their player_id
    pub async fn start(&mut self) -> Result<()> {
        let state = self.state.read().await;

        for player in self.players.iter_mut() {
            let message = Message {
                message_type: MessageType::GameBegin,
                state: Some(&state),
                player_id: Some(player.id),
                ..Default::default()
            };
            
            player.send_message(&message).await?;
        }

        self.started = true;

        Ok(())
    }

    /// Repeatedly calls handle_action() on the player until EndTurn is recieved
    pub async fn handle_turn(&mut self) -> Result<()> {
        let player = &mut self.players[self.current_player as usize];

        loop {
            if player.handle_action().await? {
                break;
            }
        }

        Ok(())
    }

    /// Returns the current players index. Automatically loops and increases the current_player
    pub fn next_player(&mut self) -> &mut PlayerConnection {
        let len = self.players.len();
        let out = &mut self.players[self.current_player as usize];

        self.current_player += 1;

        if self.current_player as usize >= len {
            self.current_player = 0;
        }

        out
    }
}