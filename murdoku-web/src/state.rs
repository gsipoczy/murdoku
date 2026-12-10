use std::collections::HashMap;
use murdoku::mods::common::structs::*;
//use murdoku::mods::common::enums::*;
use murdoku::mods::context::setting::*;

pub struct ServerState {
    pub settings_template: Setting,
    pub current_game: Option<Game>,
    pub current_solution: Option<Vec<Placement>>,
}

pub fn fallback_context(game: &Game, setting: Setting) -> Context {
    let mut people = HashMap::new();
    for &p in game.clues.keys() {
        people.insert(
            p,
            PersonInfo {
                name: format!("Suspect {}", p.to_ascii_uppercase()),
                sex: Sex::Male,
                avatar_url: String::new(),
            },
        );
    }

    let payload = sanitize_payload(
        game,
        LlmThemePayload {
            story: format!(
                "A murder occurred during {} in {} ({}). Deduce where each person was standing.",
                setting.historical_age, setting.geographical_location, setting.closer_location
            ),
            people,
            rooms: HashMap::new(),
            objects: HashMap::new(),
        },
    );

    Context::from_llm_payload(game, setting, payload)
}
