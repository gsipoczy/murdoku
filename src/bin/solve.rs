/*

Run it:

> cargo run --bin solve

*/
use std::process;

use murdoku::mods::common::constants::GAME_YAML;
use murdoku::mods::solver::solver::*;
use murdoku::mods::common::fns::print_functions::*;
use murdoku::mods::common::fns::load_game::*;
use murdoku::mods::common::structs::*;

fn main() {
    println!("Input file: {:?}", input_file_path(GAME_YAML
));
    let yaml = match load_yaml_file(input_file_path(GAME_YAML)) {
        Ok(yaml) => yaml,
        Err(err) => {
            // Prints the clean message defined by `#[error(...)]` in LoadError
            eprintln!("Error loading puzzle file: {err}");
            process::exit(1);
        }
    };

    let game: Game = match load_data(yaml) {
        Ok(game) => game,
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
    print_tables(game.size, &game.maps, &game.clues);

    let solver = match Solver::new(&game) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Error initializing solver: {err}");
            process::exit(1);
        }
    };

    println!("********************************************************************************");
    println!("********************************************************************************");
    println!("********************************************************************************");
    println!("\n\nNumber of solutions: {}\n\n", solver.count_solutions(100));

    println!("********************************************************************************");
    println!("********************************************************************************");
    println!("********************************************************************************");
    println!("\n\nSolution:\n\n");

    match solver.solve() {
        Some(solution) => solver.reveal_solution(&solution),
        None => println!("No valid solution found! Double-check your clues and map."),
    }
}
