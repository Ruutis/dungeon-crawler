use crate::player::Player;
use crate::world::Spirit;

pub enum CombatOutcome {
    Ongoing,
    SpiritBanished { was_elder: bool },
    PlayerFaded,
}

pub fn execute_turn(player: &mut Player, spirit: &mut Spirit) -> CombatOutcome {
    let damage = player.spirit_power();
    spirit.hp -= damage;
    println!("You channel spirit energy into {} for {} damage!", spirit.name, damage);

    if !spirit.is_active() {
        println!("{} fades away peacefully!", spirit.name);
        return CombatOutcome::SpiritBanished {
            was_elder: spirit.is_elder,
        };
    }

    player.take_damage(spirit.attack);
    println!(
        "{} drains {} energy from you! (Your HP: {})",
        spirit.name, spirit.attack, player.hp
    );

    if !player.is_alive() {
        return CombatOutcome::PlayerFaded;
    }

    CombatOutcome::Ongoing
}