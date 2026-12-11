use std::fs;
use std::path::{Path, PathBuf};
use rand::seq::IndexedRandom;
use rand::seq::SliceRandom;

use crate::mods::context::setting::*;

const OBJECTS_DIR: &str = "assets/objects";
const PORTRAITS_DIR: &str = "assets/portraits";
const MAX_PORTRAIT_POOL: usize = 10;
const OBJECT_SPRITE_SIZE: u32 = 48;
const PORTRAIT_SPRITE_SIZE: u32 = 64;

/// Ensures all objects and characters in `context` have cached pixel-art PNG sprites on disk,
/// generating missing sprites via `llm_client` and assigning their `/assets/...` URLs.
pub async fn populate_context_sprites(
    context: &mut Context,
    image_model: Option<(&str, &str)>,
) -> Vec<String> {
    let _ = fs::create_dir_all(OBJECTS_DIR);
    let _ = fs::create_dir_all(format!("{PORTRAITS_DIR}/male"));
    let _ = fs::create_dir_all(format!("{PORTRAITS_DIR}/female"));
    let mut warnings = Vec::new();

    // 1. Resolve or generate object sprites (`assets/objects/<slug>.png`)
    let obj_entries: Vec<(char, String)> = context
        .objects
        .iter()
        .map(|(&code, name)| (code, name.clone()))
        .collect();

    for (code, obj_name) in obj_entries {
        let slug = slugify(&obj_name);
        let file_path = Path::new(OBJECTS_DIR).join(format!("{slug}.png"));
        let web_url = format!("/assets/objects/{slug}.png");

        if let (false, Some((provider, model))) = (file_path.exists(), image_model) {
            let is_blocking = code.is_ascii_uppercase();
            let kind_hint = if is_blocking {
                "solid tall furniture, wall fixture, or obstacle"
            } else {
                "chair, armchair, bed, bench, stool, or flat floor item"
            };

            let prompt = format!(
                "16-bit retro pixel art top-down game tile sprite of a {obj_name} ({kind_hint}), \
                crisp pixel edges, centered, isolated on a plain solid white background, no text"
            );

            match llm_client::mods::util::generate_image_for_model(
                provider,
                model,
                &prompt,
                OBJECT_SPRITE_SIZE,
            )
            .await {
                Ok(png_bytes) => {
                    if let Err(e) = fs::write(&file_path, png_bytes) {
                        eprintln!("Failed to save sprite {}: {e}", file_path.display());
                    } else {
                        println!("Generated new object sprite: {}", file_path.display());
                    }
                }
                Err(e) => {
                    warnings.push(format!("Object sprite '{obj_name}' failed: {e}"));
                }
            }
        }

        if file_path.exists() {
            context.object_images.insert(code, web_url);
        }
    }

    /*
    // 2. Assign random cached portraits (generating a new one until pool reaches MAX_PORTRAIT_POOL)
    let people_keys: Vec<char> = context.people.keys().copied().collect();
    let age_hint = context.setting.historical_age.clone();

    for code in people_keys {
        let sex = context.people[&code].sex;
        let sub_dir = match sex {
            Sex::Male => "male",
            Sex::Female => "female",
        };
        let folder = Path::new(PORTRAITS_DIR).join(sub_dir);

        let mut existing = list_png_files(&folder);

        if let (true, Some((provider, model))) = (existing.len() < MAX_PORTRAIT_POOL, image_model) {

            let idx = existing.len() + 1;
            let new_file = folder.join(format!("{sub_dir}_{idx:02}.png"));
            let sex_word = match sex {
                Sex::Male => "man",
                Sex::Female => "woman",
            };

            let prompt = {
                let mut rng = rand::rng();
                let ages = ["young adult", "middle-aged", "elderly", "in their 30s", "in their 50s"];
                let skin_tones = ["pale skin", "warm olive skin", "medium brown skin", "deep dark skin", "freckled fair skin"];
                let hair_styles = match sex {
                    Sex::Male => [
                        "short slicked black hair and a neat mustache",
                        "balding gray hair and round spectacles",
                        "curly dark brown hair and a full beard",
                        "messy blond hair and clean-shaven face",
                        "silver side-parted hair and thick eyebrows",
                    ],
                    Sex::Female => [
                        "braided auburn hair and small spectacles",
                        "short wavy black hair and pearl earrings",
                        "tight silver bun and stern expression",
                        "long curly dark brown hair",
                        "blonde pinned-up hair and a high collar",
                    ],
                };
                let outfits = [
                    "wearing a dark tweed coat",
                    "wearing a formal vest and cravat",
                    "wearing a high-collared woolen jacket",
                    "wearing a uniform tunic",
                    "wearing a knitted cardigan and scarf",
                ];

                let age_desc = ages.choose(&mut rng).unwrap();
                let skin_desc = skin_tones.choose(&mut rng).unwrap();
                let hair_desc = hair_styles.choose(&mut rng).unwrap();
                let outfit_desc = outfits.choose(&mut rng).unwrap();

                format!(
                    "16-bit retro pixel art character portrait bust of a {age_desc} {sex_word} from {age_hint}, \
                     {skin_desc}, {hair_desc}, {outfit_desc}, crisp pixel edges, \
                     solid dark slate background, no text"
                )
            };


            match llm_client::mods::util::generate_image_for_model(
                provider,
                model,
                &prompt,
                PORTRAIT_SPRITE_SIZE,
            )
            .await {
                Ok(png_bytes) => {
                    if fs::write(&new_file, png_bytes).is_ok() {
                        println!("Generated new portrait sprite: {}", new_file.display());
                        existing.push(new_file);
                    }
                }
                Err(e) => {
                    warnings.push(format!("AI portrait generation failed for '{code}': {e}"));
                }
            }
        }

        if !existing.is_empty() {
            let mut rng = rand::rng();
            let chosen = existing.choose(&mut rng).unwrap();
            if let Some(file_name) = chosen.file_name().and_then(|n| n.to_str()) {
                if let Some(person) = context.people.get_mut(&code) {
                    person.avatar_url = format!("/assets/portraits/{sub_dir}/{file_name}");
                }
            }
        }
    }
    */

        // 2. Ensure portrait pools up to MAX_PORTRAIT_POOL, then assign UNIQUE faces per game
    let mut male_pool = list_png_files(&Path::new(PORTRAITS_DIR).join("male"));
    let mut female_pool = list_png_files(&Path::new(PORTRAITS_DIR).join("female"));

    let mut needed_males = 0usize;
    let mut needed_females = 0usize;
    for p in context.people.values() {
        match p.sex {
            Sex::Male => needed_males += 1,
            Sex::Female => needed_females += 1,
        }
    }

    // Generate new portraits only until the pool reaches MAX_PORTRAIT_POOL (or enough for the current cast)
    let target_male_pool = MAX_PORTRAIT_POOL.max(needed_males);
    let target_female_pool = MAX_PORTRAIT_POOL.max(needed_females);

    if let Some((provider, model)) = image_model {
        while male_pool.len() < target_male_pool {
            let idx = male_pool.len() + 1;
            let new_file = Path::new(PORTRAITS_DIR).join("male").join(format!("male_{idx:02}.png"));
            let prompt = build_random_portrait_prompt("man", &context.setting.historical_age);
            match llm_client::mods::util::generate_image_for_model(provider, model, &prompt, PORTRAIT_SPRITE_SIZE).await {
                Ok(bytes) => {
                    if fs::write(&new_file, bytes).is_ok() {
                        male_pool.push(new_file);
                    } else {
                        break;
                    }
                }
                Err(e) => {
                    warnings.push(format!("Male portrait generation failed: {e}"));
                    break;
                }
            }
        }
        while female_pool.len() < target_female_pool {
            let idx = female_pool.len() + 1;
            let new_file = Path::new(PORTRAITS_DIR).join("female").join(format!("female_{idx:02}.png"));
            let prompt = build_random_portrait_prompt("woman", &context.setting.historical_age);
            match llm_client::mods::util::generate_image_for_model(provider, model, &prompt, PORTRAIT_SPRITE_SIZE).await {
                Ok(bytes) => {
                    if fs::write(&new_file, bytes).is_ok() {
                        female_pool.push(new_file);
                    } else {
                        break;
                    }
                }
                Err(e) => {
                    warnings.push(format!("Female portrait generation failed: {e}"));
                    break;
                }
            }
        }
    }

    // Shuffle both pools once and pop without replacement so no two characters share a face!
    {
        let mut rng = rand::rng();
        male_pool.shuffle(&mut rng);
        female_pool.shuffle(&mut rng);
    }

    let mut people_keys: Vec<char> = context.people.keys().copied().collect();
    people_keys.sort_unstable();

    for code in people_keys {
        let sex = context.people[&code].sex;
        let (sub_dir, chosen_path) = match sex {
            Sex::Male => ("male", male_pool.pop()),
            Sex::Female => ("female", female_pool.pop()),
        };

        if let Some(path) = chosen_path {
            if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                if let Some(person) = context.people.get_mut(&code) {
                    person.avatar_url = format!("/assets/portraits/{sub_dir}/{file_name}");
                }
            }
        }
    }

    warnings

}

fn slugify(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_underscore = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_underscore = false;
        } else if !prev_underscore && !out.is_empty() {
            out.push('_');
            prev_underscore = true;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    if out.is_empty() {
        "unknown_item".to_string()
    } else {
        out
    }
}

fn list_png_files(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("png"))
        .collect()
}

/// Scans `assets/objects/*.png` and returns a comma-separated list of already-cached
/// object names (e.g. `"iron railing, worn rug"`) so the LLM can reuse existing sprites.
pub fn get_cached_object_names() -> String {
    let mut names: Vec<String> = list_png_files(Path::new(OBJECTS_DIR))
        .into_iter()
        .filter_map(|p| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .map(|stem| stem.replace('_', " "))
        })
        .collect();

    names.sort_unstable();
    names.join(", ")
}

fn build_random_portrait_prompt(sex_word: &str, age_hint: &str) -> String {
    let mut rng = rand::rng();
    let ages = [
        "young adult",
        "middle-aged",
        "elderly",
        "in their 30s",
        "in their 50s",
    ];
    let skin_tones = [
        "pale skin",
        "warm olive skin",
        "medium brown skin",
        "deep dark skin",
        "freckled fair skin",
    ];
    let hair_styles = if sex_word == "man" {
        [
            "short slicked black hair and a neat mustache",
            "balding gray hair and round spectacles",
            "curly dark brown hair and a full beard",
            "messy blond hair and clean-shaven face",
            "silver side-parted hair and thick eyebrows",
        ]
    } else {
        [
            "braided auburn hair and small spectacles",
            "short wavy black hair and pearl earrings",
            "tight silver bun and stern expression",
            "long curly dark brown hair",
            "blonde pinned-up hair and a high collar",
        ]
    };
    let outfits = [
        "wearing a dark tweed coat",
        "wearing a formal vest and cravat",
        "wearing a high-collared woolen jacket",
        "wearing a uniform tunic",
        "wearing a knitted cardigan and scarf",
    ];

    let age_desc = ages.choose(&mut rng).unwrap();
    let skin_desc = skin_tones.choose(&mut rng).unwrap();
    let hair_desc = hair_styles.choose(&mut rng).unwrap();
    let outfit_desc = outfits.choose(&mut rng).unwrap();

    format!(
        "16-bit retro pixel art character portrait bust of a {age_desc} {sex_word} from {age_hint}, \
         {skin_desc}, {hair_desc}, {outfit_desc}, crisp pixel edges, \
         solid dark slate background, no text"
    )
}

