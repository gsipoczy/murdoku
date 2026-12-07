use std::collections::HashMap;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelOptionDto {
    pub value: String, // e.g. "ollama::qwen3-coder:30b"
    pub label: String, // e.g. "ollama / qwen3-coder:30b"
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupOptionsDto {
    pub eras: Vec<String>,
    pub geo_locs: Vec<String>,
    pub closer_locs: Vec<String>,
    pub text_models: Vec<ModelOptionDto>,
    pub image_models: Vec<ModelOptionDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonDto {
    pub code: char,
    pub name: String,
    pub sex: String,
    pub avatar_url: String,
    pub is_victim: bool,
    pub clues: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PuzzleDto {
    pub size: usize,
    pub rooms: Vec<Vec<char>>,
    pub objects: Vec<Vec<char>>,
    pub room_names: HashMap<char, String>,
    pub object_names: HashMap<char, String>,
    pub object_images: HashMap<char, String>,
    pub setting_summary: String,
    pub story: String,
    pub people: Vec<PersonDto>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckResultDto {
    pub solved: bool,
    pub correct: Vec<char>,
    pub incorrect: Vec<char>,
    pub missing: Vec<char>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HintDto {
    pub person: char,
    pub row: usize,
    pub col: usize,
}

#[server(GetSetupOptions, "/api")]
pub async fn get_setup_options() -> Result<SetupOptionsDto, ServerFnError> {
    use std::sync::{Arc, Mutex};
    use llm_client::mods::client::get_available_models;
    use crate::state::ServerState;

    let state = expect_context::<Arc<Mutex<ServerState>>>();
    let (eras, geo_locs, closer_locs) = state.lock().unwrap().settings_template.get_presets();

    let available = get_available_models().await;
    let mut text_models = Vec::new();
    let mut image_models = Vec::new();

    for (provider, models) in available {
        for m in models.text {
            text_models.push(ModelOptionDto {
                value: format!("{provider}::{m}"),
                label: format!("{provider} / {m}"),
            });
        }
        for m in models.images {
            image_models.push(ModelOptionDto {
                value: format!("{provider}::{m}"),
                label: format!("{provider} / {m}"),
            });
        }
    }

    Ok(SetupOptionsDto {
        eras,
        geo_locs,
        closer_locs,
        text_models,
        image_models,
    })
}

#[server(GeneratePuzzle, "/api")]
pub async fn generate_puzzle(
    size: usize,
    era: String,
    geo_loc: String,
    closer_loc: String,
    text_choice: String,
    image_choice: String,
) -> Result<PuzzleDto, ServerFnError> {
    use std::sync::{Arc, Mutex};
    use murdoku::mods::common::enums::Clue;
    use murdoku::mods::common::structs::Context;
    use murdoku::mods::context::assets::populate_context_sprites;
    use murdoku::mods::context::setting::{build_theme_prompt, fetch_llm_theme, sanitize_payload};
    use murdoku::mods::generator::GeneratedBoard;
    use murdoku::mods::solver::Solver;
    use crate::state::ServerState;

    let state = expect_context::<Arc<Mutex<ServerState>>>();
    let n = size.clamp(4, 14);

    let (mut game, solution, setting) = {
        let mut rng = rand::rng();
        let g = GeneratedBoard::generate_unique_game(n, &mut rng)
            .map_err(|e| ServerFnError::new(e))?;
        let solver = Solver::new(&g).map_err(|e| ServerFnError::new(e))?;
        let sol = solver.solve().ok_or_else(|| ServerFnError::new("Solver failed"))?;
        let set = state.lock().unwrap().settings_template.build_custom_setting(
            Some(&era),
            Some(&geo_loc),
            Some(&closer_loc),
            &mut rng,
        );
        (g, sol, set)
    };

    // Parse "provider::model" for text generation
    if let Some((provider, model)) = text_choice.split_once("::") {
        let prompt = build_theme_prompt(&game, &setting);
        if let Ok(raw) = fetch_llm_theme(&prompt, provider, model).await {
            let payload = sanitize_payload(&game, raw);
            game.context = Context::from_llm_payload(&game, setting, payload);
        } else {
            game.context = crate::state::fallback_context(&game, setting);
        }
    } else {
        game.context = crate::state::fallback_context(&game, setting);
    }

    // Parse "provider::model" for image generation (still uses cached sprites if "none")
    let img_pair = image_choice.split_once("::");
    populate_context_sprites(&mut game.context, img_pair).await;

    let mut rooms = vec![vec!['_'; n]; n];
    let mut objects = vec![vec!['_'; n]; n];
    for r in 0..n {
        for c in 0..n {
            rooms[r][c] = game.maps["rooms"][r][c];
            objects[r][c] = game.maps["objects"][r][c];
        }
    }

    let mut codes: Vec<char> = game.clues.keys().copied().collect();
    codes.sort_unstable();

    let mut people = Vec::with_capacity(n);
    for code in codes {
        let is_victim = game.clues[&code].contains(&Clue::Victim);
        let info = game.context.people.get(&code).cloned();
        let clues = game.context.clue_texts.get(&code).cloned().unwrap_or_default();
        people.push(PersonDto {
            code,
            name: info.as_ref().map(|i| i.name.clone()).unwrap_or_else(|| code.to_string()),
            sex: info.as_ref().map(|i| format!("{:?}", i.sex)).unwrap_or_default(),
            avatar_url: info.map(|i| i.avatar_url).unwrap_or_default(),
            is_victim,
            clues,
        });
    }

    let dto = PuzzleDto {
        size: n,
        rooms,
        objects,
        room_names: game.context.rooms.clone(),
        object_names: game.context.objects.clone(),
        object_images: game.context.object_images.clone(),
        setting_summary: format!(
            "{} — {}, {}",
            game.context.setting.historical_age,
            game.context.setting.geographical_location,
            game.context.setting.closer_location
        ),
        story: game.context.story.clone(),
        people,
    };

    let mut guard = state.lock().unwrap();
    guard.current_game = Some(game);
    guard.current_solution = Some(solution);

        let mut warnings = Vec::new();

    if let Some((provider, model)) = text_choice.split_once("::") {
        let prompt = build_theme_prompt(&game, &setting);
        match fetch_llm_theme(&prompt, provider, model).await {
            Ok(raw) => {
                let payload = sanitize_payload(&game, raw);
                game.context = Context::from_llm_payload(&game, setting, payload);
            }
            Err(e) => {
                warnings.push(format!(
                    "Story model '{provider} / {model}' failed ({e}). Loaded fallback names—please pick another model or retry."
                ));
                game.context = crate::state::fallback_context(&game, setting);
            }
        }
    } else {
        game.context = crate::state::fallback_context(&game, setting);
    }

    let img_pair = image_choice.split_once("::");
    let img_warnings = populate_context_sprites(&mut game.context, img_pair).await;
    warnings.extend(img_warnings);


    Ok(dto)
}

#[server(CheckSolution, "/api")]
pub async fn check_solution(
    placements: HashMap<char, (usize, usize)>,
) -> Result<CheckResultDto, ServerFnError> {
    use std::sync::{Arc, Mutex};
    use crate::state::ServerState;

    let state = expect_context::<Arc<Mutex<ServerState>>>();
    let guard = state.lock().unwrap();
    let solution = guard
        .current_solution
        .as_ref()
        .ok_or_else(|| ServerFnError::new("No active puzzle"))?;
    let game = guard.current_game.as_ref().unwrap();

    let mut correct = Vec::new();
    let mut incorrect = Vec::new();
    let mut missing = Vec::new();

    for p in solution {
        match placements.get(&p.person) {
            Some(&(r, c)) if r == p.row && c == p.col => correct.push(p.person),
            Some(_) => incorrect.push(p.person),
            None => missing.push(p.person),
        }
    }

    let solved = incorrect.is_empty() && missing.is_empty();
    let message = if solved {
        let victim = solution.iter().find(|p| p.is_victim).unwrap();
        let v_room = game.maps["rooms"][victim.row][victim.col];
        let killer = solution
            .iter()
            .find(|p| !p.is_victim && game.maps["rooms"][p.row][p.col] == v_room)
            .unwrap();
        let killer_name = game
            .context
            .people
            .get(&killer.person)
            .map(|i| i.name.clone())
            .unwrap_or_else(|| killer.person.to_ascii_uppercase().to_string());
        let room_name = game
            .context
            .rooms
            .get(&v_room)
            .cloned()
            .unwrap_or_else(|| v_room.to_string());
        format!("Case Solved! The killer is {killer_name} in the {room_name}!")
    } else {
        format!(
            "{} correct, {} misplaced, {} unplaced.",
            correct.len(),
            incorrect.len(),
            missing.len()
        )
    };

    Ok(CheckResultDto {
        solved,
        correct,
        incorrect,
        missing,
        message,
    })
}

#[server(GetHint, "/api")]
pub async fn get_hint(
    placements: HashMap<char, (usize, usize)>,
) -> Result<HintDto, ServerFnError> {
    use std::sync::{Arc, Mutex};
    use crate::state::ServerState;

    let state = expect_context::<Arc<Mutex<ServerState>>>();
    let guard = state.lock().unwrap();
    let solution = guard
        .current_solution
        .as_ref()
        .ok_or_else(|| ServerFnError::new("No active puzzle"))?;

    let target = solution
        .iter()
        .find(|p| match placements.get(&p.person) {
            Some(&(r, c)) => r != p.row || c != p.col,
            None => true,
        })
        .unwrap_or(&solution[0]);

    Ok(HintDto {
        person: target.person,
        row: target.row,
        col: target.col,
    })
}
