use crate::{connection::{Action, ActionID, UnitType, UpgradeType}, constants::{MOUNTAIN, Price}, state::{Colony, ColonyID, Expedition, GameState, PlayerID}, validation::{colony_price, colony_resources, expedition_food_price, expedition_length, get_colony, get_colony_any, has_flag, multiply_price_by_amount}};
use tokio::io::Result;

#[inline]
pub fn deduct_resources(colony: Price, removed: Price) -> Price {
    return [
        colony[0] - removed[0],
        colony[1] - removed[1],
        colony[2] - removed[2],
        colony[3] - removed[3]
    ]
}

#[inline]
pub fn get_colony_mut(state: &mut GameState, colony_id: ColonyID, player_id: PlayerID) -> Option<&mut Colony> {
    state.players[player_id as usize].colonies.iter_mut().find(|col| col.id == colony_id)
}


pub async fn execute_action(state: &mut GameState, action: &Action, player_id: PlayerID) -> Result<()> {
    match action.action {
        ActionID::BuyColony => {
            let colony_id = action.data.colony_id.unwrap();
            let colony = state.players[player_id as usize].colonies.iter_mut().find(|c| c.id == colony_id).unwrap();

            let new_budget = deduct_resources(colony_resources(colony), colony_price(action.data.properties.unwrap()));

            colony.iron  = new_budget[0];
            colony.gold  = new_budget[1];
            colony.wood  = new_budget[2];
            colony.stone = new_budget[3];

            state.players[player_id as usize].colonies.push(Colony { 
                id: state.current_colony_id, 
                properties: action.data.properties.unwrap(),
                base_defense: if has_flag(action.data.properties.unwrap(), MOUNTAIN) {
                    30
                } else {
                    10
                },
                ..Default::default()
            });

            state.current_colony_id += 1;
        },
        ActionID::UpgradeColony => {
            let colony = get_colony_mut(state, action.data.colony_id.unwrap(), player_id).unwrap();
            let amount = action.data.amount.unwrap();

            match action.data.structure_type.unwrap() {
                UpgradeType::House => {
                    colony.houses += amount;
                },
                UpgradeType::Farm => {
                    colony.farms += amount;
                },
                UpgradeType::PlantainFarm => {
                    colony.plantain_plantations += amount;
                },
                UpgradeType::Barracks => {
                    colony.barracks += amount;
                },
                UpgradeType::SiegeWorkshop => {
                    colony.siege_workshops += amount;
                },
                UpgradeType::IronMine => {
                    colony.iron_mines += amount;
                },
                UpgradeType::GoldMine => {
                    colony.gold_mines += amount;
                },
                UpgradeType::StoneMine => {
                    colony.stone_mines += amount;
                },
                UpgradeType::LumberMill => {
                    colony.lumber_mills += amount;
                },
            }
        },
        ActionID::TrainUnits => {
            let colony_id = action.data.colony_id.unwrap();
            let colony = state.players[player_id as usize].colonies.iter_mut().find(|c| c.id == colony_id).unwrap();

            let price = multiply_price_by_amount(action.data.unit_type.unwrap().price(), action.data.amount).unwrap();

            let new_budget = deduct_resources(colony_resources(colony), price);

            colony.iron  = new_budget[0];
            colony.gold  = new_budget[1];
            colony.wood  = new_budget[2];
            colony.stone = new_budget[3];
            let amount = action.data.amount.unwrap();

            match action.data.unit_type.unwrap() {
                UnitType::Knight => {
                    colony.knights += amount;
                    colony.people -= amount;
                },
                UnitType::Footman => {
                    colony.footmen += amount;
                    colony.people -= amount;
                },
                UnitType::Catapult => {
                    colony.catapults += amount;
                },
            }
        },
        ActionID::CreateExpedition => { 
            let distance;
            let data = action.data.expedition_data.as_ref().unwrap();
            let dest_id;

            {
                let (dest_colony, dest_player_id) = get_colony_any(state, action.data.target_colony.unwrap()).unwrap();
                let origin_colony = get_colony(state, action.data.colony_id.unwrap(), player_id).unwrap();

                distance = expedition_length(origin_colony, dest_colony, dest_player_id == player_id);
                dest_id = dest_colony.id;
            }

            let food_cost = expedition_food_price(data, distance).unwrap();
            
            let id = state.current_expedition_id;
            state.current_expedition_id += 1;

            // Uses same implementation as get_colony_mut, but rust gets angry when i call the function :(
            let origin_colony = state.players[player_id as usize].colonies.iter_mut().find(|col| col.id == action.data.colony_id.unwrap()).unwrap();
            origin_colony.food -= food_cost;

            state.expeditions.push(Expedition::from_data(data, id as u32, player_id, distance, origin_colony.id, dest_id));
        },
        ActionID::EndTurn => {},
    }

    Ok(())
}

