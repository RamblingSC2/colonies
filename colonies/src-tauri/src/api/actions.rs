#![allow(unused)]
use std::sync::atomic::Ordering::SeqCst;

use colonies::{connection::{Action, ActionData, ActionID, ExpeditionData, MessageType::GiveTurn, UnitType, UpgradeType}, state::{ColonyID, GameState, PlayerID}};
use tauri::State;
use crate::{state::AppState};

#[tauri::command]
pub async fn wait_for_start(state: State<'_, AppState>) -> Result<PlayerID, ()> {
    let init_message = state.conn.lock().await.read_response().await;

    *state.state.lock().await = init_message.state.unwrap();
    state.player_id.store(init_message.player_id.unwrap(), SeqCst);

    Ok(init_message.player_id.unwrap())
}

#[tauri::command]
pub async fn get_state(state: State<'_, AppState>) -> Result<GameState, ()> {
    Ok(state.state.lock().await.clone())
}

// TODO add win condition checking and return bool
#[tauri::command]
pub async fn wait_for_turn(state: State<'_, AppState>) -> Result<(), String> {
    let mut conn = state.conn.lock().await;

    loop {
        let message = conn.read_response().await;

        if message.message_type != GiveTurn {
            continue;
        }

        *state.state.lock().await = message.state.unwrap();
        break;
    }

    Ok(())
}

#[tauri::command]
pub async fn end_turn(state: State<'_, AppState>) -> Result<(), String> {
    state.send_action(&Action { 
        action: ActionID::EndTurn, 
        data: ActionData {
            ..Default::default()
        } 
    }).await
}

#[tauri::command]
pub async fn buy_colony(state: State<'_, AppState>, properties: u32, colony_id: ColonyID) -> Result<(), String> {
    state.send_action(&Action { 
        action: ActionID::BuyColony, 
        data: ActionData {
            properties: Some(properties),
            colony_id: Some(colony_id),
            ..Default::default()
        } 
    }).await
}

#[tauri::command]
pub async fn train_units(state: State<'_, AppState>, colony_id: ColonyID, unit_type: UnitType, amount: Option<u16>) -> Result<(), String> {
    state.send_action(&Action { 
        action: ActionID::TrainUnits, 
        data: ActionData {
            colony_id: Some(colony_id),
            unit_type: Some(unit_type),
            amount,
            ..Default::default()
        } 
    }).await
}

#[tauri::command]
pub async fn upgrade_colony(state: State<'_, AppState>, colony_id: ColonyID, structure_type: UpgradeType, amount: Option<u16>) -> Result<(), String> {
    state.send_action(&Action { 
        action: ActionID::UpgradeColony, 
        data: ActionData {
            colony_id: Some(colony_id),
            structure_type: Some(structure_type),
            amount,
            ..Default::default()
        } 
    }).await
}

#[tauri::command]
pub async fn create_expedition(state: State<'_, AppState>, colony_id: ColonyID, target_id: ColonyID, data: ExpeditionData) -> Result<(), String> {
    state.send_action(&Action { 
        action: ActionID::CreateExpedition, 
        data: ActionData {
            colony_id: Some(colony_id),
            target_colony: Some(colony_id),
            expedition_data: Some(data),
            ..Default::default()
        } 
    }).await
}


