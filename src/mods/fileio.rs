use crate::mods::clue::*;
use crate::mods::general::*;
use crate::mods::globals::*;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

pub fn app_base_dir() -> PathBuf {
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn input_file_path() -> PathBuf {
    let base = app_base_dir();
    let file_path = base.join("killer.yaml");
    file_path
}

/// Reads a YAML file and parses its keys into a HashMap of 24x24 char tables.
/// Returns `Ok((n, map))` where `n` is the validated `n x n` dimension shared across all tables.
/// Loads the YAML file and returns:
/// `(n, location_tables, parsed_clues_by_person_initial)`
pub fn load_data(
    path: PathBuf,
) -> Result<(usize, HashMap<String, Table>, HashMap<char, Vec<Clue>>), LoadError> {
    let content = fs::read_to_string(&path)?;
    let raw: RawPuzzleFile = serde_yml::from_str(&content)?;

    // 1. Parse `location` tables
    if raw.location.is_empty() {
        return Err(LoadError::EmptyLocation);
    }

    let mut location_map = HashMap::with_capacity(raw.location.len());
    let mut expected_n: Option<usize> = None;

    for (key, grid_str) in raw.location {
        let lines: Vec<&str> = grid_str.trim().lines().collect();
        let n = lines.len();

        if !(MIN_SIZE..=MAX_SIZE).contains(&n) {
            return Err(LoadError::DimensionOutOfBounds { key, size: n });
        }

        match expected_n {
            Some(prev_n) if prev_n != n => {
                return Err(LoadError::InconsistentTableSizes {
                    key,
                    actual: n,
                    expected: prev_n,
                });
            }
            None => expected_n = Some(n),
            _ => {}
        }

        let mut table: Table = [['\0'; MAX_SIZE]; MAX_SIZE];

        for (row_idx, line) in lines.iter().enumerate() {
            let clean_line = line.trim_end();
            let col_count = clean_line.chars().count();
            if col_count != n {
                return Err(LoadError::NonSquareRow {
                    key,
                    row_idx,
                    actual: col_count,
                    expected: n,
                });
            }

            for (col_idx, ch) in clean_line.chars().enumerate() {
                if !matches!(ch, 'a'..='z' | 'A'..='Z' | '_') {
                    return Err(LoadError::InvalidCharacter {
                        key,
                        row: row_idx,
                        col: col_idx,
                        ch,
                    });
                }
                // Preserve case ONLY for the "objects" table; normalize others to lowercase
                table[row_idx][col_idx] = if key == "objects" {
                    ch
                } else {
                    ch.to_ascii_lowercase()
                };
            }
        }

        location_map.insert(key, table);
    }

    // 2. Parse `clues` section
    let mut clues_map: HashMap<char, Vec<Clue>> = HashMap::with_capacity(raw.clues.len());

    for (person_name, maybe_clue_list) in raw.clues {
        let initial =
            extract_initial(&person_name).ok_or_else(|| LoadError::InvalidPersonName {
                name: person_name.clone(),
            })?;

        if clues_map.contains_key(&initial) {
            return Err(LoadError::DuplicatePersonInitial {
                initial,
                name: person_name,
            });
        }

        let mut parsed_clues = Vec::new();
        if let Some(raw_clues) = maybe_clue_list {
            for raw_clue in raw_clues {
                let clue =
                    parse_single_clue(&raw_clue).map_err(|reason| LoadError::InvalidClue {
                        person: person_name.clone(),
                        raw_clue: raw_clue.clone(),
                        reason,
                    })?;
                parsed_clues.push(clue);
            }
        }

        clues_map.insert(initial, parsed_clues);
    }

    // Validate that total people == n, and exactly 1 person is marked as Victim
    if clues_map.len() != expected_n.unwrap() {
        return Err(LoadError::InvalidPersonCount {
            expected: expected_n.unwrap(),
            actual: clues_map.len(),
        });
    }

    let victim_count = clues_map
        .values()
        .filter(|clues| clues.contains(&Clue::Victim))
        .count();

    if victim_count != 1 {
        return Err(LoadError::InvalidVictimCount {
            count: victim_count,
        });
    }

    // 3. Cross-validate clues against the actual `objects` and `rooms` tables
    let n = expected_n.unwrap();

    if let Some(objects_table) = location_map.get("objects") {
        let mut present_objects = std::collections::HashSet::new();
        for r in 0..n {
            for c in 0..n {
                let ch = objects_table[r][c];
                if ch != '_' {
                    present_objects.insert(ch);
                }
            }
        }

        for (&person, person_clues) in &clues_map {
            for clue in person_clues {
                match *clue {
                    Clue::On(obj) => {
                        let upper = obj.to_ascii_uppercase();
                        if present_objects.contains(&upper) {
                            return Err(LoadError::ObjectCaseMismatch {
                                person,
                                clue: clue.clone(),
                                found: upper,
                            });
                        }
                        if !present_objects.contains(&obj) {
                            return Err(LoadError::MissingMapElement {
                                person,
                                clue: clue.clone(),
                                layer: "objects",
                            });
                        }
                    }
                    Clue::Beside(obj) => {
                        let opposite_case = if obj.is_ascii_lowercase() {
                            obj.to_ascii_uppercase()
                        } else {
                            obj.to_ascii_lowercase()
                        };

                        if !present_objects.contains(&obj) {
                            if present_objects.contains(&opposite_case) {
                                return Err(LoadError::ObjectCaseMismatch {
                                    person,
                                    clue: clue.clone(),
                                    found: opposite_case,
                                });
                            }
                            return Err(LoadError::MissingMapElement {
                                person,
                                clue: clue.clone(),
                                layer: "objects",
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    Ok((expected_n.unwrap(), location_map, clues_map))
}
