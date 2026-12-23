#![allow(unused)]

pub const CAPITOL: u32 = 1; // Grants highly increased travel speed between friendly territory, heavily decreases mountain travel time, water travel time, and ignores cold, there can only be one
pub const ISLAND: u32 = 2; // Increased travel time
pub const IRON_DEPOSIT: u32 = 4; // Allows for iron mining
pub const GOLD_DEPOSIT: u32 = 8; // Allows for gold mining
pub const RICH_SOIL: u32 = 16; // Increased farm output
pub const GRASSLAND: u32 = 32; // Allows for farms and barns
pub const MOUNTAIN: u32 = 64; // Increases colony wall health and attack resistance but increases travel time
pub const TROPICAL_CLIMATE: u32 = 128; // allows for plantain farms, disallows Deposits
pub const ON_CONTINENTAL_SHELF: u32 = 256; // Decreases travel time between other islands on the continental shelf, needs island
pub const COLD_CLIMATE: u32 = 512; // Decreased farm output, increases incoming travel time

// IRON - GOLD - WOOD - STONE
pub type Price = [u16; 4];

pub const COLONY_BASE_PRICE: Price = [0, 10, 30, 30];
pub const CAPITOL_PRICE: Price = [50, 40, 100, 80];
pub const ISLAND_PRICE: Price = [0, 0, 20, 20];
pub const IRON_DEPOSIT_PRICE: Price = [0, 0, 30, 30];
pub const GOLD_DEPOSIT_PRICE: Price = [20, 0, 50, 60];
pub const RICH_SOIL_PRICE: Price = [10, 5, 30, 10];
pub const GRASSLAND_PRICE: Price = [0, 0, 60, 0];
pub const MOUNTAIN_PRICE: Price = [10, 0, 10, 60];
pub const TROPICAL_CLIMATE_PRICE: Price = [0, 20, 30, 0];
pub const ON_CONTINENTAL_SHELF_PRICE: Price = [0, 0, 0, 0];
pub const COLD_CLIMATE_PRICE: Price = [10, 0, 10, 20];

pub const PAIRS: [(u32, Price); 10] = [
    (CAPITOL, CAPITOL_PRICE),
    (ISLAND, ISLAND_PRICE),
    (IRON_DEPOSIT, IRON_DEPOSIT_PRICE),
    (GOLD_DEPOSIT, GOLD_DEPOSIT_PRICE),
    (RICH_SOIL, RICH_SOIL_PRICE),
    (GRASSLAND, GRASSLAND_PRICE),
    (MOUNTAIN, MOUNTAIN_PRICE),
    (TROPICAL_CLIMATE, TROPICAL_CLIMATE_PRICE),
    (ON_CONTINENTAL_SHELF, ON_CONTINENTAL_SHELF_PRICE),
    (COLD_CLIMATE, COLD_CLIMATE_PRICE),
];

// IRON - GOLD - WOOD - STONE
pub const UPGRADE_PRICES: [Price; 9] = [
    [5, 0, 20, 10],   // House = 0,
    [20, 5, 40, 10],  // Farm = 1,
    [40, 10, 50, 15], // PlantainFarm = 2,
    [40, 15, 30, 10], // Barracks = 3,
    [50, 20, 50, 30], // Siege Workshop = 4,
    [0, 0, 50, 30], // IronMine = 4,
    [20, 0, 60, 30], // GoldMine = 5,
    [0, 0, 20, 0], // StoneMine = 7,
    [0, 0, 0, 0], // LumberMill = 8
];

// IRON - GOLD - WOOD - STONE
pub const UNIT_PRICES: [Price; 3] = [
    [20, 5, 0, 0], // Knight = 0,
    [5, 0, 10, 10], // Footman = 1,
    [25, 10, 30, 20]  // Catapult = 2
];

