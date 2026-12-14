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
            Command::Go(direction) => println!("Go placeholder {direction}"),
            Command::Take => println!("Take placeholder"),
            Command::Rest => println!("Rest placeholder"),
        }
    }
}