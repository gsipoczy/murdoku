


/// YAML file name to load a game from
pub const GAME_YAML: &str = "killer.yaml";
pub const SETTINGS_YAML: &str = "settings.yaml";

/// minumum and maximum size of the play table (n x n)
pub const MAX_SIZE: usize = 25;
pub const MIN_SIZE: usize = 2;

// Different default setting lists
pub fn get_default_settings() -> (Vec<String>, Vec<String>, Vec<String>) {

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

    (ages, geolocs, locs)
}
