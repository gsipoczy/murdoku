


/// YAML file name to load a game from
pub const GAME_YAML: &str = "killer.yaml";
pub const SETTINGS_YAML: &str = "settings.yaml";

/// minumum and maximum size of the play table (n x n)
pub const MAX_SIZE: usize = 25;
pub const MIN_SIZE: usize = 2;

// Different default setting lists
pub fn get_default_settings() -> (Vec<String>, Vec<String>, Vec<String>, String) {

    let ages: Vec<String> = vec![
            "18th Century".to_string(),
            "19th Century Victorian Era".to_string(),
            "Roaring 1920s".to_string(),
            "During World War 2".to_string(),
            "1970s Cold War".to_string(),
            "Now (Modern Day)".to_string(),
        ];
    let geolocs: Vec<String> = vec![
            "Basel, Switzerland".to_string(),
            "High in the Swiss Alps".to_string(),
            "London, England".to_string(),
            "Paris, France".to_string(),
            "East Africa".to_string(),
            "Rural New England".to_string(),
            "Kyoto, Japan".to_string(),
        ];
    let locs: Vec<String> = vec! [
            "grand hotel".to_string(),
            "alpine sanatorium".to_string(),
            "family house and garden".to_string(),
            "office building".to_string(),
            "remote train station".to_string(),
            "manor estate and courtyard".to_string(),
            "riverboat".to_string(),
        ];

    let raw_prompt = r#"You are designing the narrative setting for a Murdoku logic puzzle.

Setting details:
- Historical age: "{age}"
- Geographical location: "{geo}"
- Specific venue / closer location: "{closer}"

Generate a short, atmospheric murder mystery introduction (3–4 sentences) fitting this exact era and location, and invent fitting names for every code below.

Strict Rules:
1. PEOPLE: Every character's name MUST fit the historical age and geographical location, and their first name MUST start with their uppercase key letter (e.g. 'a' -> "Albert Meyer"). Specify "sex" as either "male" or "female". Character '{victim_code}' is the MURDER VICTIM.
2. ROOMS / ZONES: Each room code represents a distinct area of the "{closer}" (for example: indoor rooms, corridors, gardens, terraces, courtyards, or a car park—whatever naturally fits the era and venue).
3. WALKABLE OBJECTS (lowercase keys: [{walkable_list}]): Seats, resting spots, or floor items a person can sit/lie/stand ON or beside, fitting the era (e.g., wooden chair, plush armchair, velvet sofa, four-poster bed, bar stool, park bench, Persian rug, trapdoor, cobblestone grate).
4. BLOCKING OBJECTS (uppercase keys: [{blocking_list}]): Tall or solid obstacles a person cannot occupy, only stand beside, fitting the era (e.g., tiled stove, oak desk, bookshelf, grandfather clock, grand piano, marble fountain, parked motorcar, statue).

Return ONLY valid JSON matching this schema:
{{
  "story": "...",
  "people": {{ {people_schema} }},
  "rooms": {{ {rooms_schema} }},
  "objects": {{ {objects_schema} }}
}}"#;

    let prompt: String = raw_prompt.to_string();

    (ages, geolocs, locs, prompt)
}
