pub struct Player {
    pub hp: i32,
    pub max_hp: i32,
    pub base_power: i32,
    pub inventory: Vec<String>,
}

impl Player {
    pub fn new() -> Self {
        Player {
            hp: 100,
            max_hp: 100,
            base_power: 12,
            inventory: vec![String::from("shard")],
        }
    }

    // Lantern nostaa attack poweria
    pub fn spirit_power(&self) -> i32 {
        if self.has_item("lantern") {
            self.base_power + 18
        } else {
            self.base_power
        }
    }

    pub fn has_item(&self, item_name: &str) -> bool {
        self.inventory.iter().any(|i| i == item_name)
    }

    pub fn add_item(&mut self, item: String) {
        self.inventory.push(item);
    }

    pub fn take_damage(&mut self, amount: i32) {
        self.hp -= amount;
        if self.hp < 0 {
            self.hp = 0;
        }
    }

    // Shard HP nostoon
    pub fn use_shard(&mut self) -> bool {
        if let Some(pos) = self.inventory.iter().position(|x| x == "shard") {
            self.inventory.remove(pos);
            self.hp = (self.hp + 35).min(self.max_hp);
            true
        } else {
            false
        }
    }

    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }
}