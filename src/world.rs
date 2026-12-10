// world.rs
use std::collections::HashMap;

pub struct Enemy {
    pub name: String,
    pub hp: u32,
    pub attack: u32,
}

impl Enemy {
    pub fn new(name: &str, hp: u32, attack: u32) -> Self {
        Enemy {
            name: String::from(name),
            hp,
            attack,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }

    // Same as Player::take_damage
    pub fn take_damage(&mut self, amount: u32) {
        if amount >= self.hp {
            self.hp = 0;
        } else {
            self.hp -= amount;
        }
    }
}

pub struct Room {
    pub name: String,
    pub description: String,
    // direction -> room name, e.g. "north" -> "Catacombs"
    pub exits: HashMap<String, String>,
    // Option: a room may or may not have these (if-let.rs, match.rs: matching_options)
    pub item: Option<String>,
    pub enemy: Option<Enemy>,
    pub locked_by: Option<String>,
}

impl Room {
    // Starts empty, build_world fills in exits, items, and enemies
    pub fn new(name: &str, description: &str) -> Self {
         Room {
             name: String::from(name),
             description: String::from(description),
             exits: HashMap::new(),
             item: None,
             enemy: None,
             locked_by: None,
         }
    }
}

// Creates all five rooms and returns them in a map keyed by room name
// (hash-maps.rs: creating_hash_maps)
pub fn build_world() -> HashMap<String, Room> {
    let mut grace = Room::new(
        "Site of Grace",
        "A faint golden light flickers here. Resting restores your HP and Estus Flasks."
    );
    grace.exits.insert(String::from("north"), String::from("Catacombs"));
    grace.exits.insert(String::from("east"), String::from("Archive"));
    grace.exits.insert(String::from("south"), String::from("Boss Arena"));
    grace.exits.insert(String::from("west"), String::from("Ruins"));

    let mut catacombs = Room::new(
        "Catacombs",
        "Cold stone tunnels lined with graves. Something chants in the dark.",
    );
    catacombs.exits.insert(String::from("south"), String::from("Site of Grace"));
    catacombs.item = Some(String::from("Estus Flask"));
    catacombs.enemy = Some(Enemy::new("Catacombs Sorcerer", 20, 5)); // Temp numbers

    let mut ruins = Room::new(
        "Ruins",
        "Broken walls overgrown with moss. An EXTREMELY LARGE CLUB lies conveniently placed in the center."
    );
    ruins.exits.insert(String::from("east"), String::from("Site of Grace"));
    ruins.item = Some(String::from("Extremely Large Club"));
    ruins.enemy = Some(Enemy::new("Banished Knight", 35, 7)); // Temp numbers

    let mut archive = Room::new(
        "Archive",
        "Dusty shelves of forgotten books. A small stone key rests on a desk.",
    );
    archive.exits.insert(String::from("west"), String::from("Site of Grace"));
    archive.item = Some(String::from("Stone Key"));

    let mut arena = Room::new(
        "Boss Arena",
        "A wall of grey fog clears. Margit, the Fell Omen, raises his wicked cane.",
    );
    arena.exits.insert(String::from("north"), String::from("Site of Grace"));
    arena.enemy = Some(Enemy::new("Margit, the Fell Omen", 80, 10)); // Temp numbers
    arena.locked_by = Some(String::from("Stone Key"));

    let mut world = HashMap::new();
    world.insert(String::from("Site of Grace"), grace);
    world.insert(String::from("Catacombs"), catacombs);
    world.insert(String::from("Archive"), archive);
    world.insert(String::from("Boss Arena"), arena);
    world.insert(String::from("Ruins"), ruins);
    world
}