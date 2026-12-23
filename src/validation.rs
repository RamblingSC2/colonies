use crate::{connection::{Action, ActionData, ActionID::*, ExpeditionData, UpgradeType::{GoldMine, IronMine, PlantainFarm}}, state::{Colony, ColonyID, GameState, PlayerID}};
use crate::constants::*;

pub fn has_flag(origin: u32, flag: u32) -> bool {
    origin & flag == flag
}

pub fn colony_price(properties: u32) -> Price {
    let mut price = COLONY_BASE_PRICE;

    let mut selected: Vec<&Price> = PAIRS
        .iter()
        .filter(|(property, _)| *property != ON_CONTINENTAL_SHELF && has_flag(properties, *property))
        .map(|(_, prop_price)| prop_price)
        .collect();

    selected.sort_unstable_by_key(|p| {
        p.iter().map(|&v| v as u32).sum::<u32>()
    });

    let mut modifier = 1.0;

    for prop_price in selected {
        for i in 0..4 {
            price[i] += (prop_price[i] as f32 * modifier).ceil() as u16;
        }

        modifier += 0.2;
    }

    price
}

pub fn can_afford(budget: Price, price: Price) -> bool {
    price[0] <= budget[0] &&
    price[1] <= budget[1] &&
    price[2] <= budget[2] &&
    price[3] <= budget[3]
}

pub fn multiply_price_by_amount(price: Price, amount: Option<u16>) -> Result<[u16; 4], (bool, &'static str)> {
    if let Some(amount) = amount {
        let multiplied_price = price.map(|i| i.checked_mul(amount));
        let multiplied_price = match multiplied_price {
            [Some(i1), Some(i2), Some(i3), Some(i4)] => [i1, i2, i3, i4],
            _ => {
                return Err((false, "Amount was too big for one of the prices and caused an integer overflow."))
            }
        };

        return Ok(multiplied_price)
    }

    Ok(price)
}

#[inline]
pub fn colony_resources(colony: &Colony) -> Price {
    [
        colony.iron,
        colony.gold,
        colony.wood,
        colony.stone
    ]
}

#[inline]
pub fn get_colony(state: &GameState, colony_id: ColonyID, player_id: PlayerID) -> Option<&Colony> {
    state.players[player_id as usize].colonies.iter().find(|col| col.id == colony_id)
}

#[inline]
pub fn get_colony_any(state: &GameState, colony_id: ColonyID) -> Option<(&Colony, PlayerID)> {
    state.players.iter()
        .filter_map(|player| {
            Some((player.colonies.iter().find(|col| col.id == colony_id)?, player.id ))
        })
        .last()
}

pub fn expedition_length(origin_colony: &Colony, target_colony: &Colony, friendly_target: bool) -> u8 {
    let mut distance = 2;

    if has_flag(target_colony.properties, ISLAND) || has_flag(origin_colony.properties, ISLAND) {
        distance += 2;
    }

    if has_flag(target_colony.properties, ON_CONTINENTAL_SHELF) && has_flag(origin_colony.properties, ON_CONTINENTAL_SHELF) {
        distance -= 1;
    }

    if 
        has_flag(target_colony.properties, COLD_CLIMATE) && 
        !(has_flag(origin_colony.properties, CAPITOL) && friendly_target )
    {
        distance += 1;
    }

    if has_flag(target_colony.properties, MOUNTAIN)  {
        distance += 1;
    }

    if has_flag(origin_colony.properties, MOUNTAIN)  {
        distance += 1;
    }

    if has_flag(origin_colony.properties, CAPITOL) && friendly_target {
        distance = (distance as f32 / 5.0 * 3.0).floor() as i32;
    }

    if distance <= 0 {
        return 0;
    }

    distance as u8
}

pub fn expedition_food_price(data: &ExpeditionData, expedition_length: u8) -> Option<u16> {
    let mut food_price: u16 = 10;


    let footmen = data.footmen.checked_mul(3)?;
    food_price = food_price.checked_add(footmen)?;


    let knights = data.knights.checked_mul(5)?;
    food_price = food_price.checked_add(knights)?;


    food_price.checked_mul(expedition_length as u16)
}





pub fn validate_buy_colony(state: &GameState, action_data: &ActionData, player_id: PlayerID) -> (bool, &'static str) {
    let properties = match action_data.properties {
        Some(props) => props,
        None => return (false, "\"properties\" was not set, but it is needed for a BuyColony action."),
    };

    let colony_id = match action_data.colony_id {
        Some(id) => id,
        None => return (false, "\"colony_id\" was not set, but it is needed for a BuyColony action. It sets the colony from which the price is deducted."),
    };
    
    let purchasing_colony = match get_colony(state, colony_id, player_id) {
        Some(ok) => ok,
        None => {
            return (false, "No colony of that id is under your reign.");
        }
    };

    
    if has_flag(properties, COLD_CLIMATE) && has_flag(properties, TROPICAL_CLIMATE)
    {
        return (false, "A colony can't both be cold and tropical")
    }

    if has_flag(properties, ON_CONTINENTAL_SHELF) && !has_flag(properties, ISLAND)
    {
        return (false, "For a colony to be on the continental shelf it needs the island property")
    }

    if has_flag(properties, TROPICAL_CLIMATE) && has_flag(properties, IRON_DEPOSIT)
    {
        return (false, "A colony can't be tropical and have an iron deposit")
    }

    if has_flag(properties, TROPICAL_CLIMATE) && has_flag(properties, GOLD_DEPOSIT)
    {
        return (false, "A colony can't be tropical and have a gold deposit")
    }

    let price = colony_price(properties);

    if !can_afford(colony_resources(purchasing_colony), price) {
        return (false, "That colony cannot afford the new colony.")
    }

    (true, "")
}


pub fn validate_upgrade_colony(state: &GameState, action_data: &ActionData, player_id: PlayerID) -> (bool, &'static str) {
    let structure_type = match action_data.structure_type {
        Some(structure) => structure,
        None => return (false, "\"structure_type\" was not set, but it is needed for a BuyColony action."),
    };
    let structure_price = structure_type.price();

    let colony_id = match action_data.colony_id {
        Some(id) => id,
        None => return (false, "\"colony_id\" was not set, but it is needed for a BuyColony action. It sets the colony from which the price is deducted."),
    };

    let purchasing_colony = match get_colony(state, colony_id, player_id) {
        Some(ok) => ok,
        None => {
            return (false, "No colony of that id is under your reign.");
        }
    };

    if structure_type == IronMine && !has_flag(purchasing_colony.properties, IRON_DEPOSIT) {
        return (false, "Iron mine needs an iron deposit.");
    }

    if structure_type == GoldMine && !has_flag(purchasing_colony.properties, GOLD_DEPOSIT) {
        return (false, "Gold mine needs a gold deposit.");
    }

    if structure_type == PlantainFarm && !has_flag(purchasing_colony.properties, TROPICAL_CLIMATE) {
        return (false, "Plantain farm needs a tropical climate.");
    }

    if !can_afford(colony_resources(purchasing_colony), structure_price) {
        return (false, "That cannot afford that structure");
    }

    let price = match multiply_price_by_amount(structure_price, action_data.amount) {
        Ok(price) => price,
        Err(err) => return err,
    };

    if !can_afford(colony_resources(purchasing_colony), price) {
        return (false, "That cannot afford that amount of that structure")
    }

    (true, "")
}


pub fn validate_train_units(state: &GameState, action_data: &ActionData, player_id: PlayerID) -> (bool, &'static str) {
    let unit_cost = match action_data.unit_type {
        Some(unit) => unit.price(),
        None => return (false, "\"unit_type\" was not set, but it is needed for a TrainUnits action."),
    };

    let colony_id = match action_data.colony_id {
        Some(id) => id,
        None => return (false, "\"colony_id\" was not set, but it is needed for a TrainUnits action."),
    };

    let colony = match get_colony(state, colony_id, player_id) {
        Some(ok) => ok,
        None => {
            return (false, "No colony of that id is under your reign.");
        }
    };
    
    if !can_afford(colony_resources(colony), unit_cost) {
        return (false, "That cannot afford that unit");
    }

    let price = match multiply_price_by_amount(unit_cost, action_data.amount) {
        Ok(price) => price,
        Err(err) => return err,
    };

    if let Some(amount) = action_data.amount {
        if amount > colony.people {
            return (false, "Not enough people in that colony.")
        }
    }
    
    if !can_afford(colony_resources(colony), price) {
        return (false, "That cannot afford that amount of that unit")
    }

    (true, "")
}


pub fn validate_create_expedition(state: &GameState, action_data: &ActionData, player_id: PlayerID) -> (bool, &'static str) {
    let expedition_data = match &action_data.expedition_data {
        Some(data) => data,
        None => return (false, "\"expedition_data\" was not set, but it is needed for a CreateExpedition action."),
    };

    let colony_id = match action_data.colony_id {
        Some(id) => id,
        None => return (false, "\"colony_id\" was not set, but it is needed for a CreateExpedition action."),
    };

    let target_colony = match action_data.target_colony {
        Some(id) => id,
        None => return (false, "\"target_colony\" was not set, but it is needed for a CreateExpedition action."),
    };

    let origin_colony = match get_colony(state, colony_id, player_id) {
        Some(ok) => ok,
        None => {
            return (false, "No colony of that id is under your reign. (colony_id)");
        }
    };

    let (dest_colony, dest_player_id) = match get_colony_any(state, target_colony) {
        Some(ok) => ok,
        None => {
            return (false, "No colony of that id exists. (target_colony)");
        }
    };


    let distance = expedition_length(origin_colony, dest_colony, dest_player_id == player_id);
    let food_cost = match expedition_food_price(expedition_data, distance) {
        Some(cost) => cost,
        None => {
            return (false, "Too big: \'10 + footmen * 3 + knights * 5 * expeditionLength\' caused integer overflow");
        },
    };
    

    if origin_colony.food < food_cost {
        return (false, "Not enough food to send that expedition.");
    }


    (true, "")
}



pub fn validate_action(state: &GameState, action: &Action, player_id: PlayerID) -> (bool, &'static str) {
    match action.action {
        BuyColony => {
            validate_buy_colony(state, &action.data, player_id)
        },
        UpgradeColony => {
            validate_upgrade_colony(state, &action.data, player_id) 
        },
        TrainUnits => {
            validate_train_units(state, &action.data, player_id)
        },
        CreateExpedition => {
            validate_create_expedition(state, &action.data, player_id)
        },
        EndTurn => (true, ""),
    }
}