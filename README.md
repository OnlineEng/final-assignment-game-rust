# Elden Ring inspired dungeon crawler

A small turn-based text adventure in Rust, the final assignment of the Rust course.
Explore four areas around a Site of Grace, find the Stone Key and defeat Margit, the Fell Omen.

## Run

```
caro run
```

## How to play

| Command | Effect |
|---|---|
| `go <north/south/east/west>` | Move to another area |
| `take` | Pick up the item in the area (only once its enemy is defeated) |
| `look` | Describe the area again |
| `rest` | At the Site of Grace: restore HP and Estus Flasks |
| `help` | List commands |
| `quit` | Leave the game |

In combat, choose by number: **1** attack, **2** parry, **3** drink Estus.
Enemies sometimes wind up a heavy attack: it hits twice as hard, but is much easier to parry,
and a successful parry ripostes for triple damage.

**Map:** the Site of Grace (start) connects north to the Catacombs, west to the Ruins, east to the Archive,
and south to the Boss Arena, which is sealed until you carry the Stone Key.
You win by defeating Margit and lose if your HP reaches 0.

## Structure

| File | Contents |
|---|---|
| `src/main.rs` | Game loop: prints the status, reads a command and handles it |
| `src/player.rs` | `Player` struct and methods (`new`, `take_damage`, `heal`, `has_item`, `equip`, ...) |
| `src/world.rs` | `Room` and `Enemy` structs, `build_world()` returning a `HashMap<String, Room>` |
| `src/combat.rs` | `fight()`: the attack/parry/Estus loop, heavy attacks, damage variance |
| `src/ui.rs` | Input, the `Command` enum and `parse_command()`, status and help output |

**Course requirements:**
- **Modules:** four modules in separate files.
- **Structs with `&self`, `&mut self` and `new`:** `Player`, `Enemy`, `Room`.
- **Enum with data and an exhaustive `match`:** `Command` (`Go(String)`, `Unknown(String)`).
- **Collections:** the rooms are a `HashMap<String, Room>` with a `HashMap` of exits each, and the inventory is a `HashMap<String, u32>`.
- **Error handling:**
    - Unknown commands become `Command::Unknown`.
    - Combat input is handled with `match` on `parse()`, so bad input asks again instead of crashing.
    - `u32` underflow is guarded in `take_damage` and in the flask checks.
- **Ownership:** `fight` borrows the player and the enemy mutably. Room data is read with `get` and changed with `get_mut`, and only small `String`s are cloned.

Uses the `rand` crate for parry rolls, heavy attacks and damage variance.

## Use of AI

I used Claude as a tutor and guiding programmer throughout. 

- **Design:** I chose the theme, map, items and combat ideas (parry, heavy attacks, Estus refills at the
  Site of Grace). After making a plan I checked with AI that it would meet the task requirements.
- **Code:**
    - I typed everything out myself.
    - Most of this project reused patterns from earlier assignments, so I used AI to point me to the relevant earlier tasks and course files.
    - I wrote `src/main.rs` from an outline AI gave, with help on the `Go` command and the borrowing around `get_mut`.
    - I wrote the first version of `src/combat.rs`. AI helped add heavy attacks and the rng function, and reviewed my fixes.
    - Used AI to hint with control flow, particularly in `src/combat.rs`.
    - Used AI to simulate combat rules over thousands of runs to compare win rates for different stats and strategies. This I used to tune the balance before testing it myself.
    - Used AI to help format the README.
- **What I learned:**
    - The difference between `get` and `get_mut` on a `HashMap`, and why the borrow checker forced a
      flag instead of removing an enemy while it was still borrowed.
    - Matching on `parse()` results instead of `expect`, so bad input can't crash the game.
    - Matching two words at once with a tuple of `Option`s in `parse_command`.
    - Why typos inside string literals (room names, commands) compile fine and only show up when testing.