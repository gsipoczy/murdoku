use murdoku::mods::creator::creator::*;
use murdoku::mods::context::setting::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rng = rand::rng();

    // 1. Generate a uniquely solvable board
    let mut game = GeneratedBoard::generate_unique_game(8, &mut rng)?;

    // 2. Pick random setting & build prompt from settings.yaml template
    let mut setting = Setting::init();
    setting.random_preset(&mut rng);
    let prompt = build_theme_prompt(&game, &setting);

    // 3. Query your llm_client crate & populate Context
    let raw_payload = fetch_llm_theme(&prompt).await?;
    let payload = sanitize_payload(&game, raw_payload);
    game.context = Context::from_llm_payload(&game, setting, payload);

    println!("=== STORY ===\n{}\n", game.context.story);
    for (person, clues) in &game.context.clue_texts {
        let info = &game.context.people[person];
        println!("{} ({:?}):", info.name, info.sex);
        for line in clues {
            println!("  - {line}");
        }
    }

    Ok(())
}
