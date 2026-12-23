use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::{io::{AsyncReadExt, AsyncWriteExt, Result}, net::TcpStream, sync::RwLock};

use crate::{connection::{ActionID::EndTurn, Message, MessageType::Response}, constants::{Price, UNIT_PRICES, UPGRADE_PRICES}, execution::execute_action, state::{ColonyID, GameState}, validation::validate_action};

pub struct PlayerConnection {
    pub conn: TcpStream,
    pub id: u8,
    pub state: Arc<RwLock<GameState>>
}

#[derive(Serialize, Deserialize)]
pub struct Action {
    pub action: ActionID,
    pub data: ActionData
}

#[derive(Serialize, Deserialize, Default)]
pub struct ActionData {
    pub colony_id: Option<ColonyID>,
    pub properties: Option<u32>,

    pub structure_type: Option<UpgradeType>,
    pub unit_type: Option<UnitType>,
    pub amount: Option<u16>,

    pub expedition_data: Option<ExpeditionData>,
    pub target_colony: Option<ColonyID>,

    pub is_query: Option<bool>,
}

#[derive(Serialize, Deserialize, Default)]
pub struct ExpeditionData {
    pub people: u16,
    pub knights: u16,
    pub footmen: u16,
    pub catapults: u16,

    pub iron: u16,
    pub food: u16,
    pub wood: u16,
    pub gold: u16,
    pub stone: u16,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(into = "u8", try_from = "u8")]
#[repr(u8)]
pub enum UpgradeType {
    House = 0,
    Farm = 1,
    PlantainFarm = 2,
    Barracks = 3,
    SiegeWorkshop = 4,

    IronMine = 5,
    GoldMine = 6,
    StoneMine = 7,
    LumberMill = 8
}



#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(into = "u8", try_from = "u8")]
#[repr(u8)]
pub enum UnitType {
    Knight = 0,
    Footman = 1,
    Catapult = 2,
}


#[derive(PartialEq, Eq, Copy, Clone, Serialize, Deserialize)]
#[serde(into = "u8", try_from = "u8")]
#[repr(u8)]
pub enum ActionID {
    BuyColony = 0,
    UpgradeColony = 1,
    TrainUnits = 2,
    CreateExpedition = 3,
    EndTurn = 4,
}

impl From<ActionID> for u8 {
    fn from(s: ActionID) -> Self {
        s as u8
    }
}

impl TryFrom<u8> for ActionID {
    type Error = &'static str;
    
    fn try_from(value: u8) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            0 => Ok(ActionID::BuyColony),
            1 => Ok(ActionID::UpgradeColony),
            2 => Ok(ActionID::TrainUnits),
            3 => Ok(ActionID::CreateExpedition),
            4 => Ok(ActionID::EndTurn),
            _ => Err("invalid number, you dummy"),
        }
    }
}

impl From<UpgradeType> for u8 {
    fn from(s: UpgradeType) -> Self {
        s as u8
    }
}

impl TryFrom<u8> for UpgradeType {
    type Error = &'static str;
    
    fn try_from(value: u8) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            0 => Ok(UpgradeType::House),
            1 => Ok(UpgradeType::Farm),
            2 => Ok(UpgradeType::PlantainFarm),
            3 => Ok(UpgradeType::Barracks),
            4 => Ok(UpgradeType::SiegeWorkshop),
            5 => Ok(UpgradeType::IronMine),
            6 => Ok(UpgradeType::GoldMine),
            7 => Ok(UpgradeType::StoneMine),
            8 => Ok(UpgradeType::LumberMill),
            _ => Err("invalid number, you dummy"),
        }
    }
}

impl From<UnitType> for u8 {
    fn from(s: UnitType) -> Self {
        s as u8
    }
}

impl TryFrom<u8> for UnitType {
    type Error = &'static str;
    
    fn try_from(value: u8) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            0 => Ok(UnitType::Knight),
            1 => Ok(UnitType::Footman),
            2 => Ok(UnitType::Catapult),
            _ => Err("invalid number, you dummy"),
        }
    }
}





impl UpgradeType {
    pub fn price(&self) -> Price {
        UPGRADE_PRICES[*self as u8 as usize]
    }
}

impl UnitType {
    pub fn price(&self) -> Price {
        UNIT_PRICES[*self as u8 as usize]
    }
}

impl PlayerConnection {
    pub async fn write_data(&mut self, data: &[u8]) -> Result<()> {
        self.conn.write_all(&u32::try_from(data.len()).unwrap().to_be_bytes()).await?;
        self.conn.write_all(data).await?;

        Ok(())
    }

    pub async fn send_message<'a>(&mut self, message: &'a Message<'a>) -> Result<()> {
        let bytes = serde_json::to_string(&message).unwrap().into_bytes();

        self.write_data(&bytes).await
    }

    pub async fn give_turn(&mut self) -> Result<()> {
        let state = self.state.clone();
        let game_state = state.read().await;

        let message = Message {
            message_type: super::MessageType::GiveTurn,
            state: Some(&game_state),
            player_id: Some(self.id),
            ..Default::default()
        };

        self.send_message(&message).await?;

        Ok(())
    }

    pub async fn handle_action(&mut self) -> Result<bool> {
        let action = self.read_action().await?;
        let action = match action {
            Some(action) => action,
            None => return Ok(false),
        };

        if action.action == EndTurn {
            self.send_message(&Message { 
                message_type: Response,
                ok: Some(true),
                ..Default::default() 
            }).await?;

            return Ok(true)
        }

        let (valid, msg) = {
            let state = self.state.read().await;
            validate_action(&state, &action, self.id)
        };

        if !valid || action.data.is_query == Some(true) {
            self.send_message(&Message {
                message_type: Response,
                ok: Some(valid),
                msg: if valid { None } else { Some(msg) },
                ..Default::default()
            }).await?;

            return Ok(false);
        }

        execute_action(&mut *self.state.write().await, &action, self.id).await?;
        
        let state_c = self.state.clone();
        let state = state_c.read().await;

        self.send_message(&Message { 
            message_type: Response,
            state: Some(&*state), 
            ok: Some(true),
            ..Default::default() 
        }).await?;
        
    
        Ok(false)
    }
  
    async fn read_action(&mut self) -> Result<Option<Action>> {
        let len = self.conn.read_u32().await?;

        if len == 0 {
            self.send_message(
                &Message { 
                    message_type: super::MessageType::Response,
                    ok: Some(false),
                    msg: Some("Message size is 0"),
                    ..Default::default()  
                }
            ).await?;
            return Ok(None);
        }

        if len > 4096 {
            self.send_message(
                &Message { 
                    message_type: super::MessageType::Response,
                    ok: Some(false),
                    msg: Some("Message size too big. Max size is 1024."),
                    ..Default::default()  
                }
            ).await?;
            return Ok(None);
        }

        let mut buf = vec![0; len as usize];
        self.conn.read_exact(&mut buf).await?;

        let message = match String::from_utf8(buf.clone()) {
            Ok(msg) => msg,
            Err(_) => {
                self.send_message(
                    &Message { 
                        message_type: super::MessageType::Response,
                        ok: Some(false),
                        msg: Some("Actions must be in json. This wasn't even utf-8 :/"),
                        ..Default::default()  
                    }
                ).await?;

                return Ok(None);
            },
        };

        let action: Action = match serde_json::from_str(&message) {
            Ok(action) => action,
            Err(_) => {
                self.send_message(
                    &Message { 
                        message_type: super::MessageType::Response,
                        ok: Some(false),
                        msg: Some("Actions must be in json."),
                        ..Default::default()  
                    }
                ).await?;

                return Ok(None)
            },
        };


        
        Ok(Some(action))
    }
}

