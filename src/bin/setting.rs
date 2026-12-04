use murdoku::mods::context::setting::*;

fn main() {
    let mut setting = Setting::init();
    //println!("{:?}\n\n", setting);

    let mut rng = rand::rng();
    setting.random_preset(&mut rng);
    println!("{}, {}, {}", setting.historical_age, setting.geographical_location, setting.closer_location);



}