mod combat;
mod player;
mod ui;
mod world;

use player::Player;
use ui::Command;

fn main() {
    // `mut` because both change during the game
    let mut player = Player::new("Tarnished");
    let mut world = world::build_world();

    println!("You wake at a Site of Grace. Somewhere beyond the fog, Margit waits.");
    ui::print_help();

    // Main game loop: runs until the player wins, dies, or quits
    loop {
        // Show the state before every command
        ui::print_status(&player);
        let input = ui::read_input();

        match ui::parse_command(&input) {
            Command::Look => {
                // Player is always in a valid room so None can be ignored
                if let Some(room) = world.get(&player.location) {
                    println!("{}", room.description);
                }
            }
            Command::Help => ui::print_help(),
            Command::Quit => {
                println!("Farewell tarnished.");
                break;
            }
            // Also catches empty input and "go" with no direction
            Command::Unknown(text) => println!("I don't understand '{text}'. Type 'help'."),
            Command::Go(direction) => {
                // Find where this direction goes. Clone the name so `world` isn't still borrowed when the player's location changes.
                let next = match world.get(&player.location) {
                    Some(room) => match room.exits.get(&direction) {
                        Some(name) => name.clone(),
                        None => {
                            println!("You can't go {direction} from here.");
                            continue;
                        }
                    }
                    None => continue,
                };

                // The Boss Arena is locked until the player has the Stone key
                if let Some(room) = world.get(&next) {
                    if let Some(key) = &room.locked_by {
                        if !player.has_item(key) {
                            println!("A wall of grey fog blocks your way.");
                            continue;
                        }
                    }
                }

                player.location = next;

                if let Some(room) = world.get(&player.location) {
                    println!("You enter the {}.", room.name);
                    println!("{}", room.description);
                    if let Some(enemy) = &room.enemy {
                        // TODO: start the fight once combat.rs exists
                        println!("{} blocks your path!", enemy.name);
                    }
                }
            }
            Command::Take => println!("Take placeholder"),
            Command::Rest => println!("Rest placeholder"),
        }
    }
}