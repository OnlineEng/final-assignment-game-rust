// combat.rs
use crate::player::Player;
use crate::ui;
use crate::world::Enemy;

// Range of damage rng. Base of 5 hits from 2-8.
const SPREAD: u32 = 3;

// Turn-based fight. Returns true if the player won, false if the player died.
// Borrows both mutably because both lose HP and player uses flasks.
pub fn fight(player: &mut Player, enemy: &mut Enemy) -> bool {
    println!("{} attacks!", enemy.name);

    // Before the loop: first round is never heavy.
    let mut heavy = false;

    loop {
        println!();
        if heavy {
            println!("{} winds up a heavy attack!", enemy.name);
        }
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
                continue;
            }
        };

        // Parry replaces enemy's normal attack, so it sets this to false
        let mut enemy_acts = true;
        match choice {
            1 => {
                let damage = rng(player.attack);
                enemy.take_damage(damage);
                println!("You hit {} for {damage}.", enemy.name);
            }
            2 => {
                enemy_acts = false;
                // Parry replaces the enemy's turn (enemy_acts = false).
                // Easier on heavy attack turns.
                let chance = if heavy { 80 } else { 25 };
                if rand::random_range(0..100) < chance {
                    let damage = rng(player.attack) * 3;
                    enemy.take_damage(damage);
                    println!("Perfect parry! You riposte for {damage}.");
                } else {
                    let damage = if heavy {
                        rng(enemy.attack) * 2
                    } else {
                        rng(enemy.attack) * 3 / 2
                    };
                    player.take_damage(damage);
                    println!("You miss the parry! {} hits you for {damage}.", enemy.name);
                }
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

        if !player.is_alive() {
            return false;
        }

        if enemy_acts {
            let mut damage = rng(enemy.attack);
            if heavy {
                damage *= 2;
                println!("The heavy blow crushes you for {damage}!");
            } else {
                println!("{} strikes you for {damage}.", enemy.name);
            }
            player.take_damage(damage);
            if !player.is_alive() {
                return false;
            }
        }
        // At the end so it's never heavy in first round and can't be heavy twice in a row.
        heavy = !heavy && rand::random_range(0..100) < 30;
    }
}
// RNG so fights are less predictable.
// Base damage +- SPREAD, never below 1.
fn rng(base: u32) -> u32 {
    // Asked help for handling rng
    let low = if base > SPREAD { base - SPREAD } else { 1 };
    rand::random_range(low..=base + SPREAD)
}
