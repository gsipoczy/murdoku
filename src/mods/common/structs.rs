use serde::Deserialize;
use std::collections::HashMap;
use crate::mods::common::types::*;
use crate::mods::common::enums::*;

/// Helper struct matching the top-level YAML structure
#[derive(Deserialize)]
pub struct RawPuzzleFile {
    pub location: HashMap<String, String>,
    /// Option<Vec<String>> handles `cecil:` (null) as well as `cecil: []`
    #[serde(default)]
    pub clues: HashMap<String, Option<Vec<String>>>,
}

#[derive(Debug, Clone)]
pub struct Context {
    pub setting: String,
    pub story: String,
    pub clue_texts: HashMap<char, Vec<String>>,
}

impl Context {
    pub fn init(size: usize) -> Self {
        Self {
            setting: String::from(""), 
            story: String::from(""),
            clue_texts: HashMap::with_capacity(size),
        }
    }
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

