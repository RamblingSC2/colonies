use serde::{Deserialize, Serialize};

use crate::{connection::{ExpeditionData, PlayerConnection}};

pub type ColonyID = u32;
pub type PlayerID = u8;

/// Contains data about the game's state.
#[derive(Default, Serialize, Deserialize, Clone)]
pub struct GameState {
    pub players: Vec<Player>,
    pub expeditions: Vec<Expedition>,
    pub current_colony_id: u32,
    pub current_expedition_id: u32,
}

/// Contains data about a player in a game.
#[derive(Serialize, Deserialize, Clone)]
pub struct Player {
    pub colonies: Vec<Colony>,
    pub id: PlayerID
}

/// Contains data about a player in a colony.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Colony {
    pub id: ColonyID,

    pub people: u16,
    pub knights: u16,
    pub footmen: u16,
    pub catapults: u16,

    pub iron: u16,
    pub food: u16,
    pub wood: u16,
    pub gold: u16,
    pub stone: u16,

    pub houses: u16,
    pub siege_workshops: u16,
    pub barracks: u16,
    pub farms: u16,
    pub plantain_plantations: u16,

    pub iron_mines: u16,
    pub gold_mines: u16,
    pub stone_mines: u16,
    pub lumber_mills: u16,

    pub properties: u32,
    pub base_defense: u8,
}

/// Contains data about an expedition.
#[derive(Serialize, Deserialize, Clone)]
pub struct Expedition {
    pub expedition_id: u32,
    pub player_id: PlayerID,
    
    pub people: u16,
    pub knights: u16,
    pub footmen: u16,
    pub catapults: u16,

    pub iron: u16,
    pub food: u16,
    pub wood: u16,
    pub gold: u16,
    pub stone: u16,

    pub total_steps: u8,
    pub current_step: u8,

    pub origin_id: ColonyID,
    pub dest_id: ColonyID,
}

impl Expedition {
    pub fn from_data(data: &ExpeditionData, id: u32, player_id: PlayerID, distance: u8, origin_id: ColonyID, dest_id: ColonyID) -> Self {
        Expedition { 
            expedition_id: id, 
            player_id: player_id, 
            people: data.people, 
            knights: data.knights, 
            footmen: data.footmen, 
            catapults: data.catapults, 
            iron: data.iron, 
            food: data.food, 
            wood: data.wood, 
            gold: data.gold, 
            stone: data.gold, 
            total_steps: distance, 
            current_step: 0, 
            origin_id, 
            dest_id
        }
    }
}

impl Colony {
    pub fn add_expedition_resources(&mut self, expedition: &Expedition) {
        self.people += expedition.people;
        self.knights += expedition.knights;
        self.catapults += expedition.catapults;
        self.footmen += expedition.footmen;

        self.food += expedition.food;
        self.gold += expedition.gold;
        self.iron += expedition.iron;
        self.wood += expedition.wood;
        self.stone += expedition.stone;
    }
}

fn fight(invading: &Expedition, defending: &Colony) -> bool {
    let attacking_force = invading.catapults * 20 + invading.footmen + invading.knights * 5;
    let defending_force = defending.base_defense as u16 + defending.footmen + defending.knights * 5 + defending.catapults * 20;

    attacking_force > defending_force
}

impl GameState {
    pub fn update_state_expeditions(&mut self) {
        for expedition in self.expeditions.iter_mut() {
            expedition.current_step += 1;

            if expedition.current_step != expedition.total_steps {
                continue;
            }

            let (colony, player_id) = self.players.iter_mut()
                .filter_map(|player| {
                    Some((player.colonies.iter_mut().find(|col| col.id == expedition.dest_id)?, player.id ))
                })
                .last().unwrap();

            if expedition.player_id == player_id {
                colony.add_expedition_resources(expedition);
            } else {
                let attckers_win = fight(expedition, colony);
            
                if attckers_win {
                    let mut colony = (*colony).clone();
                    self.players[player_id as usize].colonies.retain(|icolony| icolony.id != colony.id);

                    let footmen = expedition.footmen - colony.footmen.min(expedition.footmen);
                    let knights = expedition.knights - colony.knights.min(expedition.knights);
                    let catapults = expedition.catapults - colony.catapults.min(expedition.catapults);



                    colony.footmen   = footmen;
                    colony.knights   = knights;
                    colony.catapults = catapults;

                    self.players[expedition.player_id as usize].colonies.push(colony);
                } else {
                    colony.footmen   -= expedition.footmen.min(colony.footmen);
                    colony.knights   -= expedition.knights.min(colony.knights);
                    colony.catapults -= expedition.catapults.min(colony.catapults);
                }
            }
        }

        self.expeditions.retain(|expedition| expedition.current_step != expedition.total_steps);
    }

    pub fn update_state_for_player(&mut self, player: &mut PlayerConnection) {
        let id = player.id;

        let player = self.players.iter_mut().find(|player| player.id == id).unwrap();

        for colony in player.colonies.iter_mut() {
            colony.gold  += colony.gold_mines * 5;
            colony.food  += colony.farms * 5;
            colony.iron  += colony.iron_mines * 10;
            colony.food  += colony.plantain_plantations * 15;
            colony.stone += colony.stone_mines * 15;
            colony.wood  += colony.lumber_mills * 20;
            colony.people = colony.houses - colony.footmen - colony.knights;
        }
    }
}