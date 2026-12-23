import {CAPITOL, ISLAND, IRON_DEPOSIT, GOLD_DEPOSIT, RICH_SOIL, GRASSLAND, MOUNTAIN, TROPICAL_CLIMATE, ON_CONTINENTAL_SHELF, COLD_CLIMATE} from './constants.js';
import { switch_context, wait_for_turn } from './script.js';
const { invoke } = window.__TAURI__.core;
let { set_is_turn } = './script.js';




const buy_colony = async () => {
    const res = 
}




const upgrade_colony = async () => {

}




const train_units = async () => {

}




const create_expedition = async () => {

}










const buy_colony_context = async () => {
    await switch_context(
        `
        
        `
    );
}

const upgrade_colony_context = async () => {
    await switch_context(
        `
        
        `
    );
}

const train_units_context = async () => {
    await switch_context(
        `
        
        `
    );
}

const create_expedition_context = async () => {
    await switch_context(
        `
        
        `
    );
}   



const action_listener = async (e) => {
    const id = Number(e.target.id);

    switch (id) {
        case 0: {
            await buy_colony_context();
        }
        case 1: {
            await upgrade_colony_context();
        }
        case 2: {
            await train_units_context();
        }
        case 3: {
            await create_expedition_context();
        }
        case 4: {
            await invoke("end_turn", {});
            set_is_turn(false);
            await wait_for_turn();
        }
        default: {
            console.log("Invalid id of orders_btn: ", id);
        }
    }
}

export const set_order_listeners = () => {
    for (let i = 0; i < 5; i++) {
        const btn = document.getElementById(i);

        if (btn) 
            btn.addEventListener('click', action_listener);
    }   
}

export const create_orders_context = () => {
    return `
    <div class="orders_list">
        <button id="0">Purchase Colony</button>
        <button id="1">Construct Building</button>
        <button id="2">Train Units</button>
        <button id="3">Mount Expedition</button>
        <button id="4" class="end_turn">End Turn</button>
    </div>
    `;
}