use std::collections::HashMap;
use crate::combat::{execute_turn, CombatOutcome};
use crate::player::Player;
use crate::ui::{describe_room, print_help, print_status, read_command, Command};
use crate::world::{build_world, Room};

pub enum GameState {
    Playing,
    Won,
    Lost,
    Quit,
}

pub struct Game {
    pub player: Player,
    pub rooms: HashMap<String, Room>,
    pub current_room: String,
    pub state: GameState,
}

impl Game {
    pub fn new() -> Self {
        Game {
            player: Player::new(),
            rooms: build_world(),
            current_room: "clearing".to_string(),
            state: GameState::Playing,
        }
    }

    pub fn run(&mut self) {
        println!("Welcome to Wisp Sanctuary! Banish the Elder Ghost to restore peace.");
        print_help();

        if let Some(room) = self.rooms.get(&self.current_room) {
            describe_room(room);
        }

        while let GameState::Playing = self.state {
            if let Some(room) = self.rooms.get(&self.current_room) {
                print_status(&self.player, room);
            }

            let command = read_command();
            self.handle_command(command);
        }

        match self.state {
            GameState::Won => println!("\n*** VICTORY! The Elder Ghost has been banished and the sanctuary is calm! ***"),
            GameState::Lost => println!("\n*** GAME OVER! Your spirit faded into the mist... ***"),
            GameState::Quit => println!("\nGoodbye, traveler."),
            GameState::Playing => {}
        }
    }

    fn handle_command(&mut self, command: Command) {
        match command {
            Command::Help => print_help(),
            Command::Quit => self.state = GameState::Quit,
            Command::Look => {
                if let Some(room) = self.rooms.get(&self.current_room) {
                    describe_room(room);
                }
            }
            Command::Go(direction) => {
                if let Some(room) = self.rooms.get(&self.current_room) {
                    // Jos huoneessa aktiivinen vihollinen ja pelaaja yrittää poistua, Tie on estetty
                    if room.spirit.is_some() && direction == "north" {
                        println!("The spirit blocks your path north! You must banish it first or retreat south.");
                        return;
                    }
                }

                let next_room_key = self
                    .rooms
                    .get(&self.current_room)
                    .and_then(|r| r.exits.get(&direction))
                    .cloned();

                match next_room_key {
                    Some(key) => {
                        self.current_room = key;
                        if let Some(new_room) = self.rooms.get(&self.current_room) {
                            describe_room(new_room);
                        }
                    }
                    None => println!("You cannot go '{}' from here.", direction),
                }
            }
            Command::Take(item_name) => {
                if let Some(room) = self.rooms.get_mut(&self.current_room) {
                    if let Some(pos) = room.items.iter().position(|x| x == &item_name) {
                        let item = room.items.remove(pos);
                        println!("You collected: {}", item);
                        self.player.add_item(item);
                    } else {
                        println!("There is no '{}' here.", item_name);
                    }
                }
            }
            Command::Heal => {
                if self.player.use_shard() {
                    println!("You absorbed a Soul Shard! HP restored to {}/{}.", self.player.hp, self.player.max_hp);
                } else {
                    println!("You have no Soul Shards left!");
                }
            }
            Command::Banish => {
                if let Some(room) = self.rooms.get_mut(&self.current_room) {
                    if let Some(spirit) = room.spirit.as_mut() {
                        match execute_turn(&mut self.player, spirit) {
                            CombatOutcome::Ongoing => {}
                            CombatOutcome::SpiritBanished { was_elder } => {
                                room.spirit = None;
                                if was_elder {
                                    self.state = GameState::Won;
                                }
                            }
                            CombatOutcome::PlayerFaded => {
                                self.state = GameState::Lost;
                            }
                        }
                    } else {
                        println!("There are no spirits to banish here.");
                    }
                }
            }
            Command::Invalid(msg) => println!("{}", msg),
        }
    }
}