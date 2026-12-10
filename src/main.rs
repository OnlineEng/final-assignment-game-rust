mod combat;
mod player;
mod ui;
mod world;

fn main() {
    let p = player::Player::new("Tarnished");
    println!("{} has {} HP and a {}", p.name, p.hp, p.weapon);
    world::test();
    combat::test();
    ui::test();
    // Quick check that rand works: prints a number from 0 to 99
    println!("roll: {}", rand::random_range(0..100));
}