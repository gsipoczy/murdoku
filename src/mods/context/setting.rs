use std::collections::{BTreeSet, HashMap};
use rand::seq::IndexedRandom;
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};
use rig::schemars::JsonSchema;
use llm_client::mods::client::*;
use llm_client::mods::util::*;

use crate::mods::common::constants::*;
use crate::mods::common::fns::load_game::*;
use crate::mods::common::enums::*;
use crate::mods::common::structs::*;

#[derive(Debug, Deserialize)]
pub struct RawSettingsFile {
    pub ages: Vec<String>,
    pub geolocs: Vec<String>,
    pub locs: Vec<String>,
    pub prompt: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(crate = "rig::schemars")]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    Male,
    Female,
}

impl Sex {
    pub fn subj(self) -> &'static str {
        match self {
            Sex::Male => "He",
            Sex::Female => "She",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(crate = "rig::schemars")]
pub struct PersonInfo {
    pub name: String,
    pub sex: Sex,
    #[serde(default)]
    pub avatar_url: String,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(crate = "rig::schemars")]
pub struct LlmThemePayload {
    pub story: String,
    pub people: HashMap<char, PersonInfo>,
    pub rooms: HashMap<char, String>,
    pub objects: HashMap<char, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Setting {
    pub historical_age: String,
    pub geographical_location: String,
    pub closer_location: String,
    #[serde(skip)]
    ages: Vec<String>,
    #[serde(skip)]
    geolocs: Vec<String>,
    #[serde(skip)]
    locs: Vec<String>,
    #[serde(skip)]
    pub prompt: String,
}

impl Setting {
    pub fn init() -> Self {
        let (ages, geolocs, locs, prompt) = load_settings_file();
        Self {
            historical_age: "".to_string(),
            geographical_location: "".to_string(),
            closer_location:  "".to_string(),
            ages,
            geolocs,
            locs,
            prompt,
        }
    }
    /// Picks a random combination from built-in presets (or users can supply their own).
    pub fn random_preset<R: Rng>(&mut self, rng: &mut R) {


        self.historical_age = (*self.ages.choose(rng).unwrap()).to_string();
        self.geographical_location = (*self.geolocs.choose(rng).unwrap()).to_string();
        self.closer_location = (*self.locs.choose(rng).unwrap()).to_string();

    }

        /// Returns the loaded lists of eras, geographical locations, and closer locations.
    pub fn get_presets(&self) -> (Vec<String>, Vec<String>, Vec<String>) {
        (self.ages.clone(), self.geolocs.clone(), self.locs.clone())
    }

    /// Builds a `Setting` using explicit choices where provided, falling back to random presets.
    pub fn build_custom_setting<R: Rng>(
        &self,
        era: Option<&str>,
        geo: Option<&str>,
        loc: Option<&str>,
        rng: &mut R,
    ) -> Setting {
        let mut chosen = self.clone();
        chosen.random_preset(rng);

        if let Some(e) = era.filter(|s| !s.trim().is_empty()) {
            chosen.historical_age = e.to_string();
        }
        if let Some(g) = geo.filter(|s| !s.trim().is_empty()) {
            chosen.geographical_location = g.to_string();
        }
        if let Some(l) = loc.filter(|s| !s.trim().is_empty()) {
            chosen.closer_location = l.to_string();
        }
        chosen
    }

}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    pub setting: Setting,
    pub story: String,
    pub people: HashMap<char, PersonInfo>,
    pub rooms: HashMap<char, String>,
    pub objects: HashMap<char, String>,
    #[serde(default)]
    pub object_images: HashMap<char, String>,
    pub clue_texts: HashMap<char, Vec<String>>,
}

impl Context {
    pub fn init(size: usize) -> Self {
        Self {
            setting: Setting::default(),
            story: String::new(),
            people: HashMap::with_capacity(size),
            rooms: HashMap::with_capacity(size),
            objects: HashMap::with_capacity(size),
            object_images: HashMap::new(),
            clue_texts: HashMap::with_capacity(size),
        }
    }

    pub fn from_llm_payload(game: &Game, setting: Setting, payload: LlmThemePayload) -> Self {
        let mut clue_texts: HashMap<char, Vec<String>> = HashMap::with_capacity(game.size);

        for (&person_ch, clues) in &game.clues {
            let subj = payload
                .people
                .get(&person_ch)
                .map(|p| p.sex.subj())
                .unwrap_or("They");

            let mut sentences = Vec::with_capacity(clues.len());
            for clue in clues {
                sentences.push(render_clue_sentence(
                    subj,
                    clue,
                    &payload.people,
                    &payload.rooms,
                    &payload.objects,
                ));
            }
            clue_texts.insert(person_ch, sentences);
        }

        Self {
            setting,
            story: payload.story,
            people: payload.people,
            rooms: payload.rooms,
            objects: payload.objects,
            object_images: HashMap::new(),
            clue_texts,
        }
    }        

    pub fn print_report(&self) {
        println!(
            "Setting: {}, {}, {}.\n",
            self.setting.historical_age,
            self.setting.geographical_location,
            self.setting.closer_location
        );

        println!("Story:\n{}\n", self.story);

        println!("People:");
        let mut people_keys: Vec<char> = self.people.keys().copied().collect();
        people_keys.sort_unstable();
        for code in &people_keys {
            let info = &self.people[code];
            println!("    {} - {}, {:?}", code, info.name, info.sex);
        }
        println!();

        println!("Locations:");
        let mut room_keys: Vec<char> = self.rooms.keys().copied().collect();
        room_keys.sort_unstable();
        for code in room_keys {
            println!("    {} - {}", code, self.rooms[&code]);
        }
        println!();

        println!("Objects:");
        let mut obj_keys: Vec<char> = self.objects.keys().copied().collect();
        obj_keys.sort_unstable();
        for code in obj_keys {
            println!("    {} - {}", code, self.objects[&code]);
        }
        println!();

        println!("Clues:");
        for code in people_keys {
            let info = &self.people[&code];
            println!("{} ({:?}):", info.name, info.sex);
            if let Some(clues) = self.clue_texts.get(&code) {
                for line in clues {
                    println!("  - {line}");
                }
            }
        }
    }
}

fn load_settings_file() -> (Vec<String>, Vec<String>, Vec<String>, String) {

    let yaml_string = match load_yaml_file(input_file_path(SETTINGS_YAML)) {
        Ok(ys) => ys,
        Err(_) => {
            println!("Failed to parse settings YAML file. Using default settings.");
            return get_default_settings();
        }
    };

    parse_settings_yaml(yaml_string)

}

fn parse_settings_yaml(yaml_string: String) -> (Vec<String>, Vec<String>, Vec<String>, String) {
    let raw: RawSettingsFile = match serde_yml::from_str(&yaml_string) {
        Ok(r) => r,
        Err(_) => {
            println!("Failed to parse settings YAML file. Using default settings.");
            return get_default_settings();
        }
    };

    let ages = raw.ages;
    let geolocs = raw.geolocs;
    let locs = raw.locs;
    let prompt = raw.prompt;

    (ages, geolocs, locs, prompt)
}

pub fn build_theme_prompt(game: &Game, setting: &Setting) -> String {
    let n = game.size;
    let rooms = &game.maps["rooms"];
    let objects = &game.maps["objects"];

    let mut people_codes: Vec<char> = game.clues.keys().copied().collect();
    people_codes.sort_unstable();

    let victim_code = game
        .clues
        .iter()
        .find(|(_, clues)| clues.contains(&Clue::Victim))
        .map(|(&p, _)| p)
        .unwrap_or('a');

    let mut room_codes = BTreeSet::new();
    let mut walkable_codes = BTreeSet::new();
    let mut blocking_codes = BTreeSet::new();

    for r in 0..n {
        for c in 0..n {
            if rooms[r][c] != '_' {
                room_codes.insert(rooms[r][c]);
            }
            let obj = objects[r][c];
            if obj.is_ascii_lowercase() {
                walkable_codes.insert(obj);
            } else if obj.is_ascii_uppercase() {
                blocking_codes.insert(obj);
            }
        }
    }

    let walkable_list = walkable_codes
            .iter()
            .map(|c| format!("'{c}'"))
            .collect::<Vec<_>>()
            .join(", ");

    let blocking_list = blocking_codes
            .iter()
            .map(|c| format!("'{c}'"))
            .collect::<Vec<_>>()
            .join(", ");

    // Pre-assign ~50% male and ~50% female randomly so every cast is balanced
    let mut rng = rand::rng();
    let mut genders: Vec<&str> = (0..people_codes.len())
        .map(|i| if i % 2 == 0 { "male" } else { "female" })
        .collect();
    genders.shuffle(&mut rng);

    let people_schema = people_codes
        .iter()
        .zip(genders.iter())
        .map(|(c, sex)| format!("\"{c}\": {{ \"name\": \"\", \"sex\": \"{sex}\" }}"))
        .collect::<Vec<_>>()
        .join(", ");

    let rooms_schema = room_codes
            .iter()
            .map(|c| format!("\"{c}\": \"\""))
            .collect::<Vec<_>>()
            .join(", ");

    let objects_schema = walkable_codes
            .iter()
            .chain(blocking_codes.iter())
            .map(|c| format!("\"{c}\": \"\""))
            .collect::<Vec<_>>()
            .join(", ");

    let formatted_prompt = setting
        .prompt
        .replace("{age}", &setting.historical_age)
        .replace("{geo}", &setting.geographical_location)
        .replace("{closer}", &setting.closer_location)
        .replace("{victim_code}", &victim_code.to_string())
        .replace("{walkable_list}", &walkable_list)
        .replace("{blocking_list}", &blocking_list)
        .replace("{people_schema}", &people_schema)
        .replace("{rooms_schema}", &rooms_schema)
        .replace("{objects_schema}", &objects_schema);

    

    formatted_prompt
}


fn render_clue_sentence(
    subj: &str,
    clue: &Clue,
    people: &HashMap<char, PersonInfo>,
    rooms: &HashMap<char, String>,
    objects: &HashMap<char, String>,
) -> String {
    let person_name = |ch: char| -> String {
        people
            .get(&ch)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| ch.to_ascii_uppercase().to_string())
    };
    let room_name = |ch: char| -> String {
        rooms
            .get(&ch)
            .cloned()
            .unwrap_or_else(|| format!("area '{}'", ch))
    };
    let obj_name = |ch: char| -> String {
        objects
            .get(&ch)
            .cloned()
            .unwrap_or_else(|| format!("object '{}'", ch))
    };

    match *clue {
        Clue::Victim => format!("{subj} was the victim of the murder."),
        Clue::On(obj) => format!("{subj} was standing on the {}.", obj_name(obj)),
        Clue::Beside(obj) => format!("{subj} was right beside the {}.", obj_name(obj)),
        Clue::InRoom(rm) => format!("{subj} was in the {}.", room_name(rm)),
        Clue::NotInRoom(rm) => format!("{subj} was not in the {}.", room_name(rm)),
        Clue::SameRoom(target) => {
            format!("{subj} was in the same area as {}.", person_name(target))
        }
        Clue::Alone => format!("{subj} was completely alone in the area."),
        Clue::TouchingWall => format!("{subj} was beside a wall."),
        Clue::NotTouchingWall => format!("{subj} was not touching any wall."),
        Clue::InCorner => format!("{subj} was in a corner."),
        Clue::NotInCorner => format!("{subj} was not in a corner."),
        Clue::RoomHas { object, count } => match count {
            None => format!("{subj} was in an area with at least one {}.", obj_name(object)),
            Some(1) => format!("{subj} was in an area with exactly 1 {}.", obj_name(object)),
            Some(n) => format!("{subj} was in an area with exactly {n} {}s.", obj_name(object)),
        },
        Clue::BoardSide(dir) => {
            let side = match dir {
                Direction::North => "northern (top)",
                Direction::South => "southern (bottom)",
                Direction::West => "western (left)",
                Direction::East => "eastern (right)",
            };
            format!("{subj} was on the {side} edge of the map.")
        }
        Clue::RoomSide { dir, room } => {
            let side = match dir {
                Direction::North => "northern",
                Direction::South => "southern",
                Direction::West => "western",
                Direction::East => "eastern",
            };
            format!("{subj} was on the {side} side of the {}.", room_name(room))
        }
        Clue::Direction {
            dir,
            target,
            distance,
        } => {
            let dir_word = match dir {
                Direction::North => "north",
                Direction::South => "south",
                Direction::West => "west",
                Direction::East => "east",
            };
            let t_name = person_name(target);
            match distance {
                None => format!("{subj} was somewhere {dir_word} of {t_name}."),
                Some(1) => format!("{subj} was 1 row/column {dir_word} of {t_name}."),
                Some(d) => format!("{subj} was {d} rows/columns {dir_word} of {t_name}."),
            }
        }
    }
}

pub async fn fetch_llm_theme(
    prompt: &str,
    provider: &str,
    model: &str,
) -> Result<LlmThemePayload, String> {


    let agent = build_text_agent(provider, model)
        .await
        .map_err(|e| format!("LLM client error: {e}"))?
        .preamble(
            "You are a creative writer and structured data generator. \
            Respond ONLY with valid raw JSON matching the requested schema. \
            Do not include markdown code fences (```json) or any extra commentary.",
        )
        .build();

    let agent = builder(&client)
        .preamble(
            "You are a creative writer and structured data generator. \
            Respond ONLY with valid raw JSON matching the requested schema. \
            Do not include markdown code fences (```json) or any extra commentary.",
        )
        .build();

    let raw_response = agent
        .prompt(prompt)
        .await
        .map_err(|e| format!("LLM prompt failed: {e}"))?;

    let response_text = raw_response.to_string();

    // Strip markdown ```json ... ``` fences just in case a local model adds them
    let cleaned_json = response_text
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    serde_json::from_str::<LlmThemePayload>(cleaned_json)
        .map_err(|e| format!("Failed to parse LLM JSON: {e}\nRaw output:\n{raw_response}"))
}



pub fn sanitize_payload(
    game: &Game,
    mut payload: LlmThemePayload,
) -> LlmThemePayload {
    // 1. Ensure every person exists and starts with their assigned initial
    for &p_char in game.clues.keys() {
        let upper = p_char.to_ascii_uppercase();
        let entry = payload.people.entry(p_char).or_insert_with(|| PersonInfo {
            name: format!("{upper}. Unknown"),
            sex: Sex::Male,
            avatar_url: "".to_string(),
        });
        if !entry.name.trim().to_ascii_uppercase().starts_with(upper) {
            entry.name = format!("{upper}. {}", entry.name.trim());
        }
    }

    // 2. Ensure every active room & object code has a fallback name
    let n = game.size;
    for r in 0..n {
        for c in 0..n {
            let rm = game.maps["rooms"][r][c];
            if rm != '_' {
                payload
                    .rooms
                    .entry(rm)
                    .or_insert_with(|| format!("Room {}", rm.to_ascii_uppercase()));
            }
            let obj = game.maps["objects"][r][c];
            if obj != '_' {
                payload
                    .objects
                    .entry(obj)
                    .or_insert_with(|| format!("Object {}", obj));
            }
        }
    }

    payload
}
