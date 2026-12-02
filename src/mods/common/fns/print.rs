use std::collections::HashMap;
use crate::mods::common::types::*;
use crate::mods::common::enums::*;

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
