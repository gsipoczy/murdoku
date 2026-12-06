//use std::collections::{BTreeSet, HashMap};
use std::collections::HashMap;
use rand::seq::IndexedRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::mods::common::constants::*;
use crate::mods::common::fns::load_game::*;

#[derive(Debug, Deserialize)]
pub struct RawSettingsFile {
    pub ages: Vec<String>,
    pub geolocs: Vec<String>,
    pub locs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonInfo {
    pub name: String,
    pub sex: Sex,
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
}

impl Setting {
    pub fn init() -> Self {
        let (ages, geolocs, locs) = load_settings_file();
        Self {
            historical_age: "".to_string(),
            geographical_location: "".to_string(),
            closer_location:  "".to_string(),
            ages,
            geolocs,
            locs,
        }
    }
    /// Picks a random combination from built-in presets (or users can supply their own).
    pub fn random_preset<R: Rng>(&mut self, rng: &mut R) {


        self.historical_age = (*self.ages.choose(rng).unwrap()).to_string();
        self.geographical_location = (*self.geolocs.choose(rng).unwrap()).to_string();
        self.closer_location = (*self.locs.choose(rng).unwrap()).to_string();

    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    pub setting: Setting,
    pub story: String,
    pub people: HashMap<char, PersonInfo>,
    pub rooms: HashMap<char, String>,
    pub objects: HashMap<char, String>,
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
            clue_texts: HashMap::with_capacity(size),
        }
    }
}

fn load_settings_file() -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut ages: Vec<String> = vec![];
    let mut geolocs: Vec<String> = vec![];
    let mut locs: Vec<String> = vec![];

    let yaml_string = match load_yaml_file(input_file_path(SETTINGS_YAML)) {
        Ok(ys) => ys,
        Err(_) => {
            return get_default_settings();
        }
    };

    println!("\n\nLoaded settings from YAML file:\n\n {}\n\n", yaml_string);

    (ages, geolocs, locs) = parse_settings_yaml(yaml_string);

    (ages, geolocs, locs)
}

fn parse_settings_yaml(yaml_string: String) -> (Vec<String>, Vec<String>, Vec<String>) {
    let raw: RawSettingsFile = match serde_yml::from_str(&yaml_string) {
        Ok(r) => r,
        Err(_) => {
            println!("Failed to parse settings YAML file. Using default settings.");
            return get_default_settings();
        }
    };

    println!("\n\nParsed settings from YAML file:\n\n {:?}\n\n", raw);

    let ages = raw.ages;
    let geolocs = raw.geolocs;
    let locs = raw.locs;

    (ages, geolocs, locs)
}

