use murdoku::mods::solver::solver::*;
use murdoku::mods::creator::creator::*;


fn main() {

    let mut rng = rand::rng();

    let game = GeneratedBoard::generate_unique_game(8, &mut rng).unwrap();

    let solver = Solver::new(&game).unwrap();

    println!("\n\nNumber of solutions: {}\n\n", solver.count_solutions(100));

    println!("Generated unique 8x8 puzzle! Clues: {:#?}\n\n", game.clues);

    match solver.solve() {
        Some(solution) => solver.reveal_solution(&solution),
        None => println!("No valid solution found! Double-check your clues and map."),
    }
}