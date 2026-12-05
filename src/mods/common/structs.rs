use serde::Deserialize;
use std::collections::HashMap;
use crate::mods::common::types::*;
use crate::mods::common::enums::*;
use crate::mods::context::setting::*;

/// Helper struct matching the top-level YAML structure
#[derive(Deserialize)]
pub struct RawPuzzleFile {
    pub location: HashMap<String, String>,
    /// Option<Vec<String>> handles `cecil:` (null) as well as `cecil: []`
    #[serde(default)]
    pub clues: HashMap<String, Option<Vec<String>>>,
}

#[derive(Debug, Deserialize)]
pub struct RawSettingsFile {
    pub ages: Vec<String>,
    pub geolocs: Vec<String>,
    pub locs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Game {
    pub size: usize,
    pub maps: HashMap<String, Table>,
    pub clues: HashMap<char, Vec<Clue>>,
    pub context: Context,
}

impl Game {
    pub fn new_basic(
        size: usize,
        maps: HashMap<String, Table>,
        clues: HashMap<char, Vec<Clue>>,
    ) -> Self {
        Self {
            size, 
            maps, 
            clues,
            context: Context::init(size),
        }
    }

    pub fn new_full(
        size: usize,
        maps: HashMap<String, Table>,
        clues: HashMap<char, Vec<Clue>>,
        context: Context,
    ) -> Self {
        Self {
            size, 
            maps, 
            clues,
            context,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub person: char,
    pub row: usize,
    pub col: usize,
    pub is_victim: bool,
}

