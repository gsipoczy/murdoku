
use murdoku::mods::creator::creator::*;
use murdoku::mods::context::setting::*;

fn main() {
    let mut rng = rand::rng();

    let game = GeneratedBoard::generate_unique_game(8, &mut rng).unwrap();

    let mut setting = Setting::init();
    setting.random_preset(&mut rng);
    //println!("{}, {}, {}", setting.historical_age, setting.geographical_location, setting.closer_location);

    let formatted_prompt = build_theme_prompt(&game, &setting);

    println!("\n\nFormatted prompt:\n\n {:?}\n\n", formatted_prompt);



}