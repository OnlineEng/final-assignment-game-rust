// ui.rs
use crate::player::Player;
use std::io;

// Every command the player can type outside a fight
// Go and Unknown carry data, like PlayerAction in enums.rs
pub enum Command {
    Go(String),
    Take,
    Look,
    Rest,
    Help,
    Quit,
    Unknown(String),
}

// Same as read_input in calculator, but returns the text instead of parsing it
pub fn read_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}

// Turns typed text into a Command
pub fn parse_command(text: &str) -> Command {
    // Lowercase so "Go North" works too
    let lower = text.to_lowercase();
    // split_whitespace: hash-maps.rs counting_words
    // .next() gives the next word as an Option: Some(word) or None if there are no more
    let mut words = lower.split_whitespace();
    let first = words.next();
    let second = words.next();

    // Matching on two values at once by putting them in a tuple
    // `_` means "anything, including None"
    match (first, second) {
        (Some("go"), Some(direction)) => Command::Go(direction.to_string()),
        (Some("take"), _) => Command::Take,
        (Some("look"), _) => Command::Look,
        (Some("rest"), _) => Command::Rest,
        (Some("help"), _) => Command::Help,
        (Some("quid"), _) => Command::Quit,
        _ => Command::Unknown(text.to_string()),
    }
}

// Borrows the player, only reads it
pub fn print_status(player: &Player) {
    // Build the inventory text with push_str, like build_summary in Adventure Backpack
    let mut items = String::new();
    for (item, count) in &player.inventory {
        items.push_str(&format!("{item} x{count}  "));
    }
    if items.is_empty() {
        items = String::from("empty");
    }

    println!();
    println!(
        "[{}] HP {}/{} | {} ({}) | Estus: {} | Items: {}",
        player.location, player.hp, player.max_hp, player.weapon, player.attack, player.flasks, items
    );
}

pub fn print_help() {
    println!("Commands: go <direction>, take, look, rest, help, quit");
}