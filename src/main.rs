mod combat;
mod game;
mod player;
mod ui;
mod world;

use game::Game;

fn main() {
    let mut game = Game::new();
    game.run();
}