use std::collections::HashMap;

pub struct Spirit {
    pub name: String,
    pub hp: i32,
    pub attack: i32,
    pub is_elder: bool,
}

impl Spirit {
    pub fn new(name: &str, hp: i32, attack: i32, is_elder: bool) -> Self {
        Spirit {
            name: name.to_string(),
            hp,
            attack,
            is_elder,
        }
    }

    pub fn is_active(&self) -> bool {
        self.hp > 0
    }
}

pub struct Room {
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub items: Vec<String>,
    pub spirit: Option<Spirit>,
}

impl Room {
    pub fn new(name: &str, description: &str) -> Self {
        Room {
            name: name.to_string(),
            description: description.to_string(),
            exits: HashMap::new(),
            items: Vec::new(),
            spirit: None,
        }
    }
}

pub fn build_world() -> HashMap<String, Room> {
    let mut rooms = HashMap::new();

    let mut clearing = Room::new(
        "Misty Clearing",
        "Pale blue wisps drift silently between ancient trees. Paths lead north and east.",
    );
    clearing.exits.insert("north".to_string(), "shrine".to_string());
    clearing.exits.insert("east".to_string(), "ruins".to_string());

    let mut ruins = Room::new(
        "Whispering Ruins",
        "Crumbling stone arches hum with faint energy. A glowing lantern rests on a pedestal.",
    );
    ruins.exits.insert("west".to_string(), "clearing".to_string());
    ruins.items.push("lantern".to_string());
    ruins.items.push("shard".to_string());

    let mut shrine = Room::new(
        "Forgotten Shrine",
        "Flickering ghost lights circle a stone altar. A heavy mist blocks the northern arch.",
    );
    shrine.exits.insert("south".to_string(), "clearing".to_string());
    shrine.exits.insert("north".to_string(), "sanctum".to_string());
    shrine.spirit = Some(Spirit::new("Restless Wisp", 35, 8, false));

    let mut sanctum = Room::new(
        "Phantom Sanctum",
        "Cold shadows swirl around the core of the haunted woods.",
    );
    sanctum.exits.insert("south".to_string(), "shrine".to_string());
    sanctum.spirit = Some(Spirit::new("Elder Ghost", 80, 15, true));

    rooms.insert("clearing".to_string(), clearing);
    rooms.insert("ruins".to_string(), ruins);
    rooms.insert("shrine".to_string(), shrine);
    rooms.insert("sanctum".to_string(), sanctum);

    rooms
}