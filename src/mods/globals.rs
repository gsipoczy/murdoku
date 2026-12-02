use serde::Deserialize;
use std::collections::HashMap;
use std::fmt;
use thiserror::Error;

/// minumum and maximum size of the play table (n x n)
pub const MAX_SIZE: usize = 25;
pub const MIN_SIZE: usize = 2;

///Fixed 24x24 grid where only the top-left `n x n` region is populated.
pub type Table = [[char; MAX_SIZE]; MAX_SIZE];

/// Enum for directions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

/// Enum for clue types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clue {
    Victim,       // victim
    On(char),     // on <object>
    Beside(char), // beside <object>
    Direction {
        dir: Direction,
        target: char,            // <person>
        distance: Option<usize>, // optional <distance>
    },
    InRoom(char),    // in_room <room>
    NotInRoom(char), // not_in_room <room>
    SameRoom(char),  // same_room <person>
    Alone,           // alone
    TouchingWall,    // touching_wall
    NotTouchingWall, // not_touching_wall
    InCorner,        // in_corner
    NotInCorner,     // not_in_corner
    RoomHas {
        object: char,         // preserves case ('a' = walkable, 'O' = blocking)
        count: Option<usize>, // None = at least 1, Some(k) = exact count k
    },
    BoardSide(Direction), // top (North), bottom (South), left (West), right (East)
    RoomSide {
        dir: Direction, // top/bottom/left/right
        room: char,     // lowercase room initial
    },
}

/// Helper struct matching the top-level YAML structure
#[derive(Deserialize)]
pub struct RawPuzzleFile {
    pub location: HashMap<String, String>,
    /// Option<Vec<String>> handles `cecil:` (null) as well as `cecil: []`
    #[serde(default)]
    pub clues: HashMap<String, Option<Vec<String>>>,
}

/// Input errors
#[derive(Error, Debug)]
pub enum LoadError {
    #[error("Failed to read file from disk: {0}")]
    Io(#[from] std::io::Error),

    #[error("Failed to parse YAML format: {0}")]
    YamlParse(#[from] serde_yml::Error),

    #[error("'location' section contains no tables")]
    EmptyLocation,

    #[error("Table '{key}' has invalid dimension {size} (must be {MIN_SIZE}..={MAX_SIZE})")]
    DimensionOutOfBounds { key: String, size: usize },

    #[error("Table '{key}' row {row_idx} has length {actual}, expected {expected}")]
    NonSquareRow {
        key: String,
        row_idx: usize,
        actual: usize,
        expected: usize,
    },

    #[error("Table '{key}' has size {actual}, expected {expected}")]
    InconsistentTableSizes {
        key: String,
        actual: usize,
        expected: usize,
    },

    #[error("Table '{key}' has invalid char '{ch}' at ({row}, {col})")]
    InvalidCharacter {
        key: String,
        row: usize,
        col: usize,
        ch: char,
    },

    #[error("Invalid person name '{name}' in clues (must start with 'a'..='z')")]
    InvalidPersonName { name: String },

    #[error("Duplicate person initial '{initial}' for '{name}'")]
    DuplicatePersonInitial { initial: char, name: String },

    #[error("Invalid clue for '{person}': '{raw_clue}' ({reason})")]
    InvalidClue {
        person: String,
        raw_clue: String,
        reason: String,
    },

    #[error("Incorrect number of persons. Expected {expected}, actual {actual}.")]
    InvalidPersonCount { expected: usize, actual: usize },

    #[error("Incorrect number of victims. Expected 1, actual {count}.")]
    InvalidVictimCount { count: usize },

    #[error(
        "Clue for '{person}' references '{clue}', but object '{found}' on the map is uppercase (blocking)"
    )]
    ObjectCaseMismatch {
        person: char,
        clue: Clue,
        found: char,
    },

    #[error("Clue for '{person}' references '{clue}', which does not exist on the '{layer}' map")]
    MissingMapElement {
        person: char,
        clue: Clue,
        layer: &'static str,
    },
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Direction::North => "north",
            Direction::East => "east",
            Direction::South => "south",
            Direction::West => "west",
        };
        write!(f, "{name}")
    }
}

impl fmt::Display for Clue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Clue::Victim => write!(f, "VICTIM"),
            Clue::On(obj) => write!(f, "on '{obj}'"),
            Clue::Beside(obj) => write!(f, "beside '{obj}'"),
            Clue::Direction {
                dir,
                target,
                distance: Some(d),
            } => write!(f, "{dir} of '{target}' by {d}"),
            Clue::Direction {
                dir,
                target,
                distance: None,
            } => write!(f, "{dir} of '{target}'"),
            Clue::InRoom(room) => write!(f, "in room '{room}'"),
            Clue::NotInRoom(room) => write!(f, "not in room '{room}'"),
            Clue::SameRoom(person) => write!(f, "in same room as '{person}'"),
            Clue::Alone => write!(f, "alone in room"),
            Clue::TouchingWall => write!(f, "touching wall"),
            Clue::NotTouchingWall => write!(f, "not touching wall"),
            Clue::InCorner => write!(f, "in corner"),
            Clue::NotInCorner => write!(f, "not in corner"),
            Clue::RoomHas {
                object,
                count: Some(d),
            } => write!(f, "room has {d} of '{object}'"),
            Clue::RoomHas {
                object,
                count: None,
            } => write!(f, "room has '{object}'"),
            Clue::BoardSide(dir) => write!(f, "on {dir} side of board"),
            Clue::RoomSide { dir, room } => write!(f, "on {dir} side of room '{room}'"),
        }
    }
}

pub fn print_tables(n: usize, tables: &HashMap<String, Table>, clues: &HashMap<char, Vec<Clue>>) {
    // 1. Print location tables
    let mut table_keys: Vec<&String> = tables.keys().collect();
    table_keys.sort();

    for key in table_keys {
        println!("=== {} ({}x{}) ===", key, n, n);
        let table = &tables[key];
        for row in &table[..n] {
            let line: String = row[..n].iter().collect();
            println!("{line}");
        }
        println!();
    }

    // 2. Print people & clues
    println!("=== Clues ({} people) ===", clues.len());
    let mut person_keys: Vec<&char> = clues.keys().collect();
    person_keys.sort();

    for &person in person_keys {
        let person_clues = &clues[&person];
        let is_victim = person_clues.contains(&Clue::Victim);
        let role = if is_victim { " [VICTIM]" } else { "" };

        if person_clues.is_empty() {
            println!("  '{person}'{role}: (no clues)");
        } else {
            let formatted: Vec<String> = person_clues
                .iter()
                .filter(|c| !matches!(c, Clue::Victim)) // Already shown in header tag
                .map(|c| c.to_string())
                .collect();

            if formatted.is_empty() {
                println!("  '{person}'{role}");
            } else {
                println!("  '{person}'{role}: {}", formatted.join(", "));
            }
        }
    }
    println!();
}
