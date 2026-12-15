// combat.rs
use crate::player::Player;
use crate::ui;
use crate::world::Enemy;

// Turn-based fight. Returns true if the player won, false is the player died.
// Borrows both mutably because both lose HP and player uses flasks.
pub fn fight(player:&mut Player, enemy: &mut Enemy) -> bool {
    println!("{} attacks!", enemy.name);

    loop {
        println!();
        println!(
            "You: {}/{} HP | {} ({}) | Estus: {}",
            player.hp, player.max_hp, player.weapon, player.attack, player.flasks
        );
        println!("{}: {} HP", enemy.name, enemy.hp);
        println!("1) Attack 2) Parry 3) Drink Estus");

        // Bad input must not crash: match on Result from parse()
        // (load_items in Supply Chest)
        let input = ui::read_input();
        let choice = match input.parse::<u32>() {
            Ok(number) => number,
            Err(_) => {
                println!("Enter 1, 2, or 3.");
                continue
            }
        };

        match choice {
            1 => {
                enemy.take_damage(player.attack);
                println!("You hit the {} for {}.", enemy.name, player.attack);
            }
            2 => {
                // 40% chance to parry. Parry replaces the enemy's normal turn
                // so both outcomes end with `continue` or a return if someone died
                let roll = rand::random_range(0..100);
                if roll < 40 {
                    let damage = player.attack * 3;
                    enemy.take_damage(damage);
                    println!("Perfect parry! You riposte for {damage}.");
                    if !enemy.is_alive() {
                        println!("{} felled.", enemy.name);
                        return true;
                    }
                } else {
                    let damage = enemy.attack * 3/2;
                    player.take_damage(damage);
                    println!("You miss the parry! The {} hits you for {damage}.", enemy.name);
                    if !player.is_alive() {
                        return false;
                    }
                }
                continue;
            }
            3 => {
                // Check first: flasks 0 - 1 would cause a panic
                if player.flasks == 0 {
                    println!("You have no Estus left.");
                    continue;
                }
                if player.hp == player.max_hp {
                    println!("You're already at full health.");
                    continue;
                }
                player.flasks -= 1;
                player.heal(20);
                println!("You drink an Estus Flask and recover HP.");
            }
            _ => {
                println!("Enter 1, 2, or 3.");
                continue;
            }
        }

        if !enemy.is_alive() {
            println!("{} felled.", enemy.name);
            return true;
        }

        // Enemy's turn (only reached after attack or Estus)
        player.take_damage(enemy.attack);
        println!("{} strikes you for {}.", enemy.name, enemy.attack);

        if !player.is_alive() {
            return false;
        }
    }
}