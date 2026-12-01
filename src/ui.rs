use std::io::{self, Write};
use crate::player::Player;
use crate::world::Room;

pub enum Command {
    Go(String),
    Look,
    Take(String),
    Banish,
    Heal,
    Help,
    Quit,
    Invalid(String),
}

pub fn read_command() -> Command {
    print!("\n> ");
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return Command::Invalid("Failed to read input.".to_string());
    }

    let trimmed = input.trim().to_lowercase();
    if trimmed.is_empty() {
        return Command::Invalid("Please enter a command.".to_string());
    }

    let mut parts = trimmed.splitn(2, ' ');
    let action = parts.next().unwrap_or("");
    let arg = parts.next().unwrap_or("").trim();

    match action {
        "go" | "move" => {
            if arg.is_empty() {
                Command::Invalid("Go where? Example: go north".to_string())
            } else {
                Command::Go(arg.to_string())
            }
        }
        "look" | "l" => Command::Look,
        "take" | "get" => {
            if arg.is_empty() {
                Command::Invalid("Take what? Example: take lantern".to_string())
            } else {
                Command::Take(arg.to_string())
            }
        }
        "banish" | "attack" | "hit" => Command::Banish,
        "heal" | "shard" => Command::Heal,
        "help" | "?" => Command::Help,
        "quit" | "exit" => Command::Quit,
        _ => Command::Invalid(format!("Unknown command '{}'. Type 'help' for options.", trimmed)),
    }
}

pub fn print_status(player: &Player, room: &Room) {
    println!("\n------------------------------------------");
    println!("Location: {}", room.name);
    println!(
        "HP: {}/{} | Spirit Power: {} | Items: {:?}",
        player.hp,
        player.max_hp,
        player.spirit_power(),
        player.inventory
    );
    println!("------------------------------------------");
}

pub fn describe_room(room: &Room) {
    println!("{}", room.description);

    let exits: Vec<&String> = room.exits.keys().collect();
    println!("Exits: {:?}", exits);

    if !room.items.is_empty() {
        println!("Items visible: {:?}", room.items);
    }

    if let Some(spirit) = &room.spirit {
        println!(
            "WARNING! {} haunts this area! (HP: {}, Power: {})",
            spirit.name, spirit.hp, spirit.attack
        );
    }
}

pub fn print_help() {
    println!("Commands:");
    println!("  go <direction>  - Travel to another area (e.g., 'go north')");
    println!("  look            - Look around the area");
    println!("  take <item>     - Pick up an item (e.g., 'take lantern')");
    println!("  banish          - Confront and banish a spirit (also 'attack')");
    println!("  heal            - Use a Soul Shard to restore HP");
    println!("  help            - Show commands");
    println!("  quit            - Leave the game");
}