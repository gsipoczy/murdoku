use std::collections::{BTreeSet, HashMap};
use rand::seq::IndexedRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::mods::common::enums::*;
use crate::mods::common::structs::*;
use crate::mods::common::constants::*;
use crate::mods::common::fns::load_game::*;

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    pub historical_age: String,         // e.g. "18th Century", "During World War 2", "Now"
    pub geographical_location: String,  // e.g. "In the Alps", "Basel, Switzerland", "Africa"
    pub closer_location: String,        // e.g. "hotel", "sanatorium", "family house and garden"
    ages: Vec<String>,
    geolocs: Vec<String>,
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

fn load_settings_file() -> (Vec<String>, Vec<String>, Vec<String>) {
    let ages: Vec<String> = vec![];
    let geolocs: Vec<String> = vec![];
    let locs: Vec<String> = vec![];

    let yaml_string = match load_yaml_file(input_file_path(SETTINGS_YAML)) {
        Ok(ys) => ys,
        Err(_) => {
            return get_defaults();
        }
    };

    (ages, geolocs, locs)
}

fn get_defaults() -> (Vec<String>, Vec<String>, Vec<String>) {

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