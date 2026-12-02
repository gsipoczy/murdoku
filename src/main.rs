pub mod mods;
use std::process;

use crate::mods::fileio::*;
use crate::mods::globals::*;
use crate::mods::solver::*;

fn main() {
    println!("Input file: {:?}", input_file_path());

    let (game_size, locations, clues) = match load_data(input_file_path()) {
        Ok((n, loc, clu)) => (n, loc, clu),
        Err(err) => {
            // Prints the clean message defined by `#[error(...)]` in LoadError
            eprintln!("Error loading puzzle file: {err}");
            process::exit(1);
        }
    };

    println!("********************************************************************************");
    println!("********************************************************************************");
    println!("********************************************************************************");
    println!("\n\nLoaded Game:\n\n");
    print_tables(game_size, &locations, &clues);

    let solver = match Solver::new(game_size, &locations, &clues) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Error initializing solver: {err}");
            process::exit(1);
        }
    };

    println!("********************************************************************************");
    println!("********************************************************************************");
    println!("********************************************************************************");
    println!("\n\nSolution:\n\n");

    match solver.solve() {
        Some(solution) => solver.reveal_solution(&solution),
        None => println!("No valid solution found! Double-check your clues and map."),
    }
}
