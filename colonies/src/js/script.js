import {create_orders_context, set_order_listeners} from './orders.js'
const { invoke } = window.__TAURI__.core;


const statusEl = document.getElementById('status');
let dots = 1;

// Start the animation loop
const interval = setInterval(() => {
    statusEl.textContent = 'Waiting for god to summon enemy kingdoms' + '.'.repeat(dots);
    dots = (dots % 3) + 1; // Cycles 1 -> 2 -> 3 -> 1
}, 500);

export const wait_for_turn = async () => {
    const interval2 = setInterval(() => {
        statusEl.textContent = 'Awaiting word from the realm' + '.'.repeat(dots);
        dots = (dots % 3) + 1; // Cycles 1 -> 2 -> 3 -> 1
    }, 500);

    await invoke("wait_for_turn", {})
    clearInterval(interval2);
}


let player_id = await invoke("wait_for_start", {});
clearInterval(interval);

await wait_for_turn();










const main = document.querySelector("main");
const expeditionsBtn = document.getElementsByClassName("expeditions")[0];
const coloniesBtn = document.getElementsByClassName("colonies")[0];
const royalOrdersBtn = document.getElementsByClassName("royal_orders")[0];

main.classList.remove("active");

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
let current_state = -1;
let outdated_state = await invoke("get_state", {});
let is_turn = true;

export const set_is_turn = (v) => {
    is_turn = v;
}

let colony_names = {};

const get_state = async () => {
    if (is_turn) {
        let state = await invoke("get_state", {});
        outdated_state = state;

        return state;
    } else {
        return outdated_state;
    }
};

export const switch_context = async (context) => {
    if (!main.classList.contains("active")) {
        main.innerHTML = context;

        main.classList.add("active");
        await sleep(1000);

        return;
    }


    main.classList.remove("active");
    await sleep(1000);

    main.innerHTML = context;

    main.classList.add("active");
    await sleep(1000);
};

const create_colonies_context = (state) => {
    let context = "";

    state.players.forEach(player => {
    player.colonies.forEach(colony => {
        context += `
        <div class="colony" id="${colony.id}">
            <h3>${colony_names[colony.id] || "Colony " + colony.id}${player.id == player_id ? "<div class=\"friendly\">F</div>" : "<div class=\"hostile\">E</div>"}</h3>
            <div class="colony_resources">
                <p>Gold ${colony.gold} - Wood ${colony.wood} - Iron ${colony.iron} - Food ${colony.food}</p>
                <p class="border_top">People ${colony.people} - Footmen ${colony.footmen} - Knights ${colony.knights} - Catapults ${colony.catapults}</p>
            </div>
            <p>Tropic, Mountain, Grassland, Iron Deposit</p>
        </div>
        `
    });
    });

    return context;
}

const create_colony_report_context = (state, colony_id) => {
    let out;

    state.players.forEach(player => {
    player.colonies.forEach(colony => {
        if (colony.id == colony_id) {
            out = `
            <div class="colony_report">
                <header class="colony_header">
                    <div class="colony_header_name">
                        <h2>${colony_names[colony.id] || "Colony " + colony.id}</h2>
                        <h3> - Colony Report</h3>
                    </div>

                    ${player.id == player_id ? "<div class=\"friendly\">F</div>" : "<div class=\"hostile\">E</div>"}
                </header>

                <div class="colony_report_data">
                    <div class="colony_report_data_row">
                        <div class="colony_report_data_column">
                            <h5>Population</h5>
                            <div class="colony_report_data_column_data">
                                <p>People: ${colony.people}</p>
                                <p>Footmen: ${colony.footmen}</p>
                                <p>Knights: ${colony.knights}</p>
                                <p>Catapults: ${colony.catapults}</p>        
                            </div>
                        </div>
                        <div class="colony_report_data_column">
                            <h5>Resources</h5>
                            <div class="colony_report_data_column_data">
                                <p>Gold: ${colony.gold}</p>
                                <p>Iron: ${colony.iron}</p>
                                <p>Wood: ${colony.wood}</p>
                                <p>Stone: ${colony.stone}</p>
                                <p>Food: ${colony.food}</p>
                            </div>
                        </div>
                        <div class="colony_report_data_column">
                            <h5>Buildings</h5>
                            <div class="colony_report_data_column_data">
                                <p>Houses: ${colony.houses}</p>
                                <p>Barracks: ${colony.barracks}</p>
                                <p>Siege Workshops: ${colony.siege_workshops}</p>
                                <p>Gold Mines: ${colony.gold_mines}</p>
                                <p>Stone Mines: ${colony.stone_mines}</p>
                                <p>Iron Mines: ${colony.iron_mines}</p>
                                <p>Lumber Mills: ${colony.lumber_mills}</p>
                                <p>Farms: ${colony.farms}</p>
                                <p>Plantain Plantations: ${colony.plantain_plantations}</p>
                            </div>
                        </div>
                    </div>

                    <div class="colony_report_data_row colony_report_production">
                        <h4>Production per turn.</h4>
                        <div class="colony_report_data_column">
                            <p>Gold: ${colony.gold_mines * 5}/t</p>
                            <p>Food: ${colony.farms * 5 + colony.plantain_plantations * 15}/t</p>
                        </div>
                        <div class="colony_report_data_column">
                            <p>Iron: ${colony.iron_mines * 10}/t</p>
                            <p>Wood: ${colony.lumber_mills * 20}/t</p>
                        </div>
                        <div class="colony_report_data_column">
                            <p>Stone: ${colony.stone_mines * 15}/t</p>
                        </div>
                    </div>
                </div>
            </div><div class="colony_report">
                <header class="colony_header">
                    <div class="colony_header_name">
                        <h2>Kings Landing</h2>
                        <h3> - Colony Report</h3>
                    </div>

                    <div class="hostile">E</div>
                </header>

                <div class="colony_report_data">
                    <div class="colony_report_data_row">
                        <div class="colony_report_data_column">
                            <h5>Population</h5>
                            <div class="colony_report_data_column_data">
                                <p>People: 10</p>
                                <p>Footmen: 0</p>
                                <p>Knights: 11</p>
                                <p>Catapults: 3</p>        
                            </div>
                        </div>
                        <div class="colony_report_data_column">
                            <h5>Resources</h5>
                            <div class="colony_report_data_column_data">
                                <p>Gold: 0</p>
                                <p>Iron: 0</p>
                                <p>Wood: 0</p>
                                <p>Stone: 0</p>
                                <p>Food: 0</p>
                            </div>
                        </div>
                        <div class="colony_report_data_column">
                            <h5>Buildings</h5>
                            <div class="colony_report_data_column_data">
                                <p>Houses: 0</p>
                                <p>Gold Mines: 0</p>
                                <p>Stone Mines: 0</p>
                                <p>Iron Mines: 0</p>
                                <p>Lumber Mills: 0</p>
                                <p>Farms: 0</p>
                                <p>Plantain Plantations: 0</p>
                            </div>
                        </div>
                    </div>

                    <div class="colony_report_data_row colony_report_production">
                        <h4>Production per turn.</h4>
                        <div class="colony_report_data_column">
                            <p>Gold: 15/t</p>
                            <p>Food: 15/t</p>
                        </div>
                        <div class="colony_report_data_column">
                            <p>Iron: 15/t</p>
                            <p>Wood: 15/t</p>
                        </div>
                        <div class="colony_report_data_column">
                            
                            <p>Stone: 15/t</p>
                        </div>
                    </div>
                </div>
            </div><div class="colony_report">
                <header class="colony_header">
                    <div class="colony_header_name">
                        <h2>Kings Landing</h2>
                        <h3> - Colony Report</h3>
                    </div>

                    <div class="hostile">E</div>
                </header>

                <div class="colony_report_data">
                    <div class="colony_report_data_row">
                        <div class="colony_report_data_column">
                            <h5>Population</h5>
                            <div class="colony_report_data_column_data">
                                <p>People: 10</p>
                                <p>Footmen: 0</p>
                                <p>Knights: 11</p>
                                <p>Catapults: 3</p>        
                            </div>
                        </div>
                        <div class="colony_report_data_column">
                            <h5>Resources</h5>
                            <div class="colony_report_data_column_data">
                                <p>Gold: 0</p>
                                <p>Iron: 0</p>
                                <p>Wood: 0</p>
                                <p>Stone: 0</p>
                                <p>Food: 0</p>
                            </div>
                        </div>
                        <div class="colony_report_data_column">
                            <h5>Buildings</h5>
                            <div class="colony_report_data_column_data">
                                <p>Houses: 0</p>
                                <p>Gold Mines: 0</p>
                                <p>Stone Mines: 0</p>
                                <p>Iron Mines: 0</p>
                                <p>Lumber Mills: 0</p>
                                <p>Farms: 0</p>
                                <p>Plantain Plantations: 0</p>
                            </div>
                        </div>
                    </div>

                    <div class="colony_report_data_row colony_report_production">
                        <h4>Production per turn.</h4>
                        <div class="colony_report_data_column">
                            <p>Gold: 15/t</p>
                            <p>Food: 15/t</p>
                        </div>
                        <div class="colony_report_data_column">
                            <p>Iron: 15/t</p>
                            <p>Wood: 15/t</p>
                        </div>
                        <div class="colony_report_data_column">
                            
                            <p>Stone: 15/t</p>
                        </div>
                    </div>
                </div>
            </div><div class="colony_report">
                <header class="colony_header">
                    <div class="colony_header_name">
                        <h2>Kings Landing</h2>
                        <h3> - Colony Report</h3>
                    </div>

                    <div class="hostile">E</div>
                </header>

                <div class="colony_report_data">
                    <div class="colony_report_data_row">
                        <div class="colony_report_data_column">
                            <h5>Population</h5>
                            <div class="colony_report_data_column_data">
                                <p>People: 10</p>
                                <p>Footmen: 0</p>
                                <p>Knights: 11</p>
                                <p>Catapults: 3</p>        
                            </div>
                        </div>
                        <div class="colony_report_data_column">
                            <h5>Resources</h5>
                            <div class="colony_report_data_column_data">
                                <p>Gold: 0</p>
                                <p>Iron: 0</p>
                                <p>Wood: 0</p>
                                <p>Stone: 0</p>
                                <p>Food: 0</p>
                            </div>
                        </div>
                        <div class="colony_report_data_column">
                            <h5>Buildings</h5>
                            <div class="colony_report_data_column_data">
                                <p>Houses: 0</p>
                                <p>Gold Mines: 0</p>
                                <p>Stone Mines: 0</p>
                                <p>Iron Mines: 0</p>
                                <p>Lumber Mills: 0</p>
                                <p>Farms: 0</p>
                                <p>Plantain Plantations: 0</p>
                            </div>
                        </div>
                    </div>

                    <div class="colony_report_data_row colony_report_production">
                        <h4>Production per turn.</h4>
                        <div class="colony_report_data_column">
                            <p>Gold: 15/t</p>
                            <p>Food: 15/t</p>
                        </div>
                        <div class="colony_report_data_column">
                            <p>Iron: 15/t</p>
                            <p>Wood: 15/t</p>
                        </div>
                        <div class="colony_report_data_column">
                            
                            <p>Stone: 15/t</p>
                        </div>
                    </div>
                </div>
            </div>
            `
        }
    });
    });

    return out;
};

const set_colony_listeners = () => {
    const colonies = document.getElementsByClassName("colony");
    
    Array.from(colonies).forEach(colony => {
        colony.addEventListener('click', async (e) => {
            if (current_state == 3)
                return;
            current_state = 3;

            await switch_context(create_colony_report_context(await get_state(), Number(colony.id)))
        });
    });
}

const create_expeditions_context = (state) => {
    let context = "";

    state.expeditions.length != 0 ? state.expeditions.forEach(expedition => {
        context += `
        <div class="expedition">
            <h3>${expedition.current_step}/${expedition.total_steps}</h3>
            <div class="expedition_resources">
                <p>Gold ${expedition.gold} - Wood ${expedition.wood} - Iron ${expedition.iron} - Food ${expedition.food}</p>
                <p class="border_top">People ${expedition.people} - Footmen ${expedition.footmen} - Knights ${expedition.knights} - Catapults ${expedition.catapults}</p>
            </div>
            <h6>Kings Landing <div class="friendly">F</div>-> Winterfell <div class="hostile">E</div></h6>
        </div>
        `
    }) : 
        context += `
            <div class="no-x">
                <h2>No kingdom has sent an expedition yet.</h2>
            </div>
        `;
    

    return context;
}





coloniesBtn.addEventListener('click', async (e) => {
    if (current_state == 0)
        return;
    current_state = 0;


    await switch_context(create_colonies_context(await get_state()));
    set_colony_listeners();
})

expeditionsBtn.addEventListener('click', async (e) => {
    if (current_state == 1)
        return;
    current_state = 1;


    await switch_context(create_expeditions_context(await get_state()));
})

royalOrdersBtn.addEventListener('click', async (e) => {
    if (current_state == 2)
        return;
    current_state = 2;


    if (is_turn) {
        await switch_context(create_orders_context());
        set_order_listeners();
    } else {
        await switch_context(`
            <div class="no-x active">
                <h2 id="status">Awaiting word from the realm.</h2>
            </div>
        `);
    }
})