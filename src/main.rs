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

    println!("You wake at a Site of Grace. Somewhere beyond the fog, Margit awaits.");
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
                println!("Farewell, {}.", player.name);
                break;
            }
            // Also catches empty input and "go" with no direction
            Command::Unknown(text) => println!("I don't understand '{text}'. Type 'help'."),
            Command::Go(direction) => {
                // Find where this direction goes. Clone the name so `world` isn't still
                // borrowed when the player's location changes.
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

                if let Some(room) = world.get_mut(&player.location) {
                    // get_mut: a fight changes the room (enemy is removed)
                    println!("You enter the {}.", room.name);
                    println!("{}", room.description);

                    let mut felled = false;
                    if let Some(enemy) = &mut room.enemy {
                        if combat::fight(&mut player, enemy) {
                            felled = true;
                        } else {
                            println!("YOU DIED");
                            break;
                        }
                    }

                    // Remove the enemy here, after `enemy` is no longer borrowed
                    if felled {
                        room.enemy = None;
                        if room.name == "Boss Arena" {
                            println!("GREAT ENEMY FELLED. You win!");
                            break;
                        }
                    }
                }
            }
            Command::Take => {
                // !NEW get_mut instead of get: I need to change the room (remove its item)
                if let Some(room) = world.get_mut(&player.location) {
                    if room.enemy.is_some() {
                        println!("The enemy stops you taking anything.");
                    } else if let Some(item) = room.item.clone() {
                        room.item = None;
                        // Each item does something different when taken
                        match item.as_str() {
                            "Estus Flask" => {
                                player.max_flasks += 1;
                                player.flasks += 1;
                                println!("You found an Estus Flask. You now have {}.", player.flasks);
                            }
                            "Extremely Large Club" => {
                                player.equip("Extremely Large Club", 15);
                                println!("You pick up an Extremely Large Club. Attack is now 15.");
                            }
                            // Anything else (Stone Key) goes in inventory
                            _ => {
                                player.add_item(&item);
                                println!("You take the {item}.");
                            }
                        }
                    } else {
                        println!("There's nothing to take.");
                    }
                }
            }
            Command::Rest => {
                // Resting only works at the Site of Grace
                if player.location == "Site of Grace" {
                    player.hp = player.max_hp;
                    player.flasks = player.max_flasks;
                    println!("You rest at the Site of Grace. HP and Estus Flasks restored.");
                } else {
                    println!("You can only rest at a Site of Grace.");
                }
            }
        }
    }
}