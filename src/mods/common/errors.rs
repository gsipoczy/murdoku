use thiserror::Error;
use crate::mods::common::constants::*;
use crate::mods::common::enums::*;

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
