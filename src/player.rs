// player.rs
use std::collections::HashMap;

// Fields are `pub` so other modules can read them (arena lib.rs v1, Fighter)
pub struct Player {
    pub name: String,
    pub hp: u32,
    pub max_hp: u32,
    pub weapon: String,
    pub attack: u32,
    pub flasks: u32,
    pub max_flasks: u32,
    pub location: String,
    pub inventory: HashMap<String, u32>,
}

impl Player {
    // Associated function: no self, called as Player::new("Tarnished")
    // (methods.rs: associated_functions, Library Loan's BookLoan::new)
    pub fn new(name: &str) -> Self {
        Player {
            name: String::from(name),
            hp: 50,
            max_hp: 50,
            weapon: String::from("Large Club"),
            attack: 8,
            flasks: 2,
            max_flasks: 2,
            location: String::from("Site of Grace"),
            inventory: HashMap::new(),
        }
    }

    // Only reads, so &self (methods.rs: immutable_receiver)
    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }

    // Changes hp, so &mut self (methods.rs: mutable_receiver)
    // if guard stops u32 going below 0, same as pass_day in Library Loan
    pub fn take_damage(&mut self, amount: u32) {
        if amount >= self.hp {
            self.hp = 0;
        } else {
            self.hp -= amount;
        }
    }

    // .min keeps hp from going over max_hp (arena combat.rs: heal)
    pub fn heal(&mut self, amount: u32) {
        self.hp = (self.hp + amount).min(self.max_hp);
    }

    // get returns Option, is_some() is true if the key exists
    // (hash-maps.rs: accessing_values, arena combat.rs: is_poisoned)
    pub fn has_item(&self, item: &str) -> bool {
        self.inventory.get(item).is_some()
    }

    // entry/or_insert counting, same as count_items in Adventure Backpack
    pub fn add_item(&mut self, item: &str) {
        let count = self.inventory.entry(String::from(item)).or_insert(0);
        *count += 1;
    }

    // Swaps the weapon and its attack, used for the Extremely Large Club
    pub fn equip(&mut self, weapon: &str, attack: u32) {
        self.weapon = String::from(weapon);
        self.attack = attack;
    }
}