/*

After having src/bin/solve.rs, the simple

> cargo run

does not work anymore.
Even this main() must be run as

> cargo run --bin murdoku

(or whatever is the crate's name in Cargo.toml)

*/


fn main() {
   println!("Under construction.");
   println!("\n");
   println!("You can run the solver itself with");
   println!("\n");
   println!("> cargo run --bin solve");
   println!("\n");
}
