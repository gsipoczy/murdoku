use std::collections::{BTreeSet, HashMap};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};

use crate::api::{check_solution, generate_puzzle, get_hint, get_setup_options, PuzzleDto};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let setup_res = Resource::new(|| (), |_| async move { get_setup_options().await });

    let size = RwSignal::new(6usize);
    let selected_era = RwSignal::new(String::new());
    let selected_geo = RwSignal::new(String::new());
    let selected_loc = RwSignal::new(String::new());
    let selected_text_model = RwSignal::new(String::new());
    let selected_image_model = RwSignal::new(String::new());
    let defaults_applied = RwSignal::new(false);

    Effect::new(move |_| {
        if defaults_applied.get() {
            return;
        }
        if let Some(Ok(opts)) = setup_res.get() {
            if let Some(first_t) = opts.text_models.first() {
                selected_text_model.set(first_t.value.clone());
            } else {
                selected_text_model.set("none".to_string());
            }
            if let Some(first_i) = opts.image_models.first() {
                selected_image_model.set(first_i.value.clone());
            } else {
                selected_image_model.set("none".to_string());
            }
            defaults_applied.set(true);
        }
    });

    let loading = RwSignal::new(false);
    let puzzle = RwSignal::new(Option::<PuzzleDto>::None);
    let selected_person = RwSignal::new(Option::<char>::None);
    let pencil_mode = RwSignal::new(false);

    let placements = RwSignal::new(HashMap::<char, (usize, usize)>::new());
    let notes = RwSignal::new(HashMap::<(usize, usize), BTreeSet<char>>::new());
    let checked_clues = RwSignal::new(BTreeSet::<(char, usize)>::new());
    let status_msg = RwSignal::new(String::new());
    let llm_warnings = RwSignal::new(Vec::<String>::new());
    let reuse_objects = RwSignal::new(true);



    let on_new_game = move |_| {
        if loading.get() {
            return;
        }
        loading.set(true);
        llm_warnings.set(Vec::new());
        status_msg.set("Generating mystery, story & pixel sprites...".to_string());

        let n = size.get();
        let era = selected_era.get();
        let geo = selected_geo.get();
        let loc = selected_loc.get();
        let text_choice = selected_text_model.get();
        let image_choice = selected_image_model.get();
        let reuse = reuse_objects.get();

        leptos::task::spawn_local(async move {
            match generate_puzzle(n, era, geo, loc, text_choice, image_choice, reuse).await {
                Ok(dto) => {
                    let first_char = dto.people.first().map(|p| p.code);
                    selected_person.set(first_char);
                    placements.set(HashMap::new());
                    notes.set(HashMap::new());
                    checked_clues.set(BTreeSet::new());
                    status_msg.set(String::new());
                    llm_warnings.set(dto.warnings.clone());
                    puzzle.set(Some(dto));
                }
                Err(e) => {
                    status_msg.set(String::new());
                    llm_warnings.set(vec![format!("Puzzle generation failed: {e}")]);
                }
            }
            loading.set(false);
        });
    };

    let on_check = move |_| {
        let current = placements.get();
        leptos::task::spawn_local(async move {
            match check_solution(current).await {
                Ok(res) => status_msg.set(res.message),
                Err(e) => status_msg.set(format!("Check failed: {e}")),
            }
        });
    };

    let on_hint = move |_| {
        let current = placements.get();
        let person_name_lookup = puzzle.get().map(|p| p.people).unwrap_or_default();

        leptos::task::spawn_local(async move {
            match get_hint(current).await {
                Ok(h) => {
                    placements.update(|map| {
                        map.retain(|_, pos| *pos != (h.row, h.col));
                        map.insert(h.person, (h.row, h.col));
                    });
                    let full_name = person_name_lookup
                        .iter()
                        .find(|p| p.code == h.person)
                        .map(|p| format!("{} ({})", p.name, h.person.to_ascii_uppercase()))
                        .unwrap_or_else(|| h.person.to_ascii_uppercase().to_string());

                    status_msg.set(format!(
                        "Hint: placed {full_name} at row {}, col {}.",
                        h.row + 1,
                        h.col + 1
                    ));
                }
                Err(e) => status_msg.set(format!("Hint failed: {e}")),
            }
        });
    };

    view! {
        <Stylesheet id="leptos" href="/pkg/murdoku-web.css"/>
        <Title text="Murdoku — Detective Grid Mystery"/>

        <div class="container">
            <header class="topbar">
                <h1>"MURDOKU"</h1>
                <div class="action-buttons">
                    <button class="btn primary" on:click=on_new_game disabled=move || loading.get()>
                        {move || if loading.get() { "Generating..." } else { "New Mystery" }}
                    </button>
                    <label class="checkbox-label">
                        <input
                            type="checkbox"
                            prop:checked=move || reuse_objects.get()
                            on:change=move |ev| reuse_objects.set(event_target_checked(&ev))
                        />
                        " Reuse object images if possible"
                    </label>
                    <Show when=move || puzzle.get().is_some()>
                        <button
                            class=move || if pencil_mode.get() { "btn active" } else { "btn" }
                            on:click=move |_| pencil_mode.update(|m| *m = !*m)
                        >
                            {move || if pencil_mode.get() { "Pencil: ON" } else { "Pencil: OFF" }}
                        </button>
                        <button class="btn" on:click=on_hint>"Hint"</button>
                        <button class="btn success" on:click=on_check>"Check Solution"</button>
                    </Show>
                </div>
            </header>

            <Suspense fallback=move || view! { <div class="setup-panel">"Loading available AI models & settings..."</div> }>
                <section class="setup-panel">
                    {move || match setup_res.get() {
                        None => view! { <div class="setup-loading">"Discovering settings & available AI models..."</div> }.into_any(),
                        Some(Err(e)) => view! { <div class="setup-loading">{format!("Failed to load setup options: {e}")}</div> }.into_any(),
                        Some(Ok(opts)) => {
                            let eras = opts.eras.clone();
                            let geo_locs = opts.geo_locs.clone();
                            let closer_locs = opts.closer_locs.clone();
                            let text_models = opts.text_models.clone();
                            let image_models = opts.image_models.clone();

                            view! {
                                <div class="setup-grid">
                                    <div class="field-group">
                                        <label>"Era"</label>
                                        <select on:change=move |ev| selected_era.set(event_target_value(&ev))>
                                            <option value="">"🎲 Random Era"</option>
                                            {eras.into_iter().map(|e| {
                                                let val = e.clone();
                                                view! { <option value=val>{e}</option> }
                                            }).collect_view()}
                                        </select>
                                    </div>

                                    <div class="field-group">
                                        <label>"Geographical Location"</label>
                                        <select on:change=move |ev| selected_geo.set(event_target_value(&ev))>
                                            <option value="">"🎲 Random Location"</option>
                                            {geo_locs.into_iter().map(|g| {
                                                let val = g.clone();
                                                view! { <option value=val>{g}</option> }
                                            }).collect_view()}
                                        </select>
                                    </div>

                                    <div class="field-group">
                                        <label>"Closer Location"</label>
                                        <select on:change=move |ev| selected_loc.set(event_target_value(&ev))>
                                            <option value="">"🎲 Random Venue"</option>
                                            {closer_locs.into_iter().map(|l| {
                                                let val = l.clone();
                                                view! { <option value=val>{l}</option> }
                                            }).collect_view()}
                                        </select>
                                    </div>

                                    <div class="field-group">
                                        <label>"Story and Characters by"</label>
                                        <select
                                            prop:value=move || selected_text_model.get()
                                            on:change=move |ev| selected_text_model.set(event_target_value(&ev))
                                        >
                                            {text_models.into_iter().map(|m| {
                                                view! { <option value=m.value>{m.label}</option> }
                                            }).collect_view()}
                                            <option value="none">"None (Generic Fallback Names)"</option>
                                        </select>
                                    </div>

                                    <div class="field-group">
                                        <label>"Illustration by"</label>
                                        <select
                                            prop:value=move || selected_image_model.get()
                                            on:change=move |ev| selected_image_model.set(event_target_value(&ev))
                                        >
                                            {image_models.into_iter().map(|m| {
                                                view! { <option value=m.value>{m.label}</option> }
                                            }).collect_view()}
                                            <option value="none">"None (Cached / Letters Only)"</option>
                                        </select>
                                    </div>

                                    <div class="field-group">
                                        <label>"Game size"</label>
                                        <select on:change=move |ev| {
                                            if let Ok(v) = event_target_value(&ev).parse::<usize>() {
                                                size.set(v);
                                            }
                                        }>
                                            <option value="4">"4 x 4 (Quick)"</option>
                                            <option value="6" selected>"6 x 6 (Standard)"</option>
                                            <option value="8">"8 x 8 (Challenging)"</option>
                                            <option value="10">"10 x 10 (Expert)"</option>
                                            <option value="12">"12 x 12 (Master)"</option>
                                        </select>
                                    </div>
                                </div>
                            }.into_any()
                        }
                    }}
                </section>
            </Suspense>

            <Show when=move || !llm_warnings.get().is_empty()>
                <div class="modal-backdrop">
                    <div class="error-modal">
                        <h3>"AI Provider Warning"</h3>
                        <p>"One or more selected AI models could not complete the request. You can play with the fallback setup or pick a different provider/model above:"</p>
                        <ul>
                            {move || llm_warnings.get().into_iter().map(|w| view! { <li>{w}</li> }).collect_view()}
                        </ul>
                        <button class="btn primary" on:click=move |_| llm_warnings.set(Vec::new())>
                            "OK, Select Another Model"
                        </button>
                    </div>
                </div>
            </Show>

            <Show when=move || !status_msg.get().is_empty()>
                <div class="status-banner">{move || status_msg.get()}</div>
            </Show>

            {move || match puzzle.get() {
                None => view! {
                    <div class="welcome">
                        <p>"Choose your setting and AI models above, then click 'New Mystery' to generate a uniquely solvable Murdoku case."</p>
                    </div>
                }.into_any(),
                Some(p) => {
                    let n = p.size;
                    let people_list = p.people.clone();
                    let people_cards = p.people.clone();
                    let grid_p = p.clone();

                    view! {
                        <section class="story-box">
                            <div class="setting-tag">{p.setting_summary.clone()}</div>
                            <p class="story-text">{p.story.clone()}</p>
                        </section>

                        <div class="suspect-bar">
                            {people_list.into_iter().map(|person| {
                                let code = person.code;
                                let is_placed = move || placements.get().contains_key(&code);
                                let is_sel = move || selected_person.get() == Some(code);
                                view! {
                                    <button
                                        class=move || format!(
                                            "suspect-chip {} {} {}",
                                            if is_sel() { "selected" } else { "" },
                                            if is_placed() { "placed" } else { "" },
                                            if person.is_victim { "victim" } else { "" }
                                        )
                                        on:click=move |_| selected_person.set(Some(code))
                                    >
                                        {if !person.avatar_url.is_empty() {
                                            view! { <img src=person.avatar_url.clone() class="pixel-sprite avatar"/> }.into_any()
                                        } else {
                                            view! { <span class="badge">{code.to_ascii_uppercase().to_string()}</span> }.into_any()
                                        }}
                                        <span class="suspect-name">{person.name.clone()}</span>
                                        {if person.is_victim {
                                            view! { <span class="victim-tag">"VICTIM"</span> }.into_any()
                                        } else {
                                            view! { <span/> }.into_any()
                                        }}
                                    </button>
                                }
                            }).collect_view()}
                        </div>

                        <main class="playfield">
                            <div
                                class="board-grid"
                                style=format!("grid-template-columns: repeat({n}, 56px);")
                            >
                                {(0..n).flat_map(|r| (0..n).map(move |c| (r, c))).map(|(r, c)| {
                                    let rm = grid_p.rooms[r][c];
                                    let obj = grid_p.objects[r][c];
                                    let blocking = obj.is_ascii_uppercase();
                                    let room_title = grid_p.room_names.get(&rm).cloned().unwrap_or_default();
                                    let obj_title = grid_p.object_names.get(&obj).cloned().unwrap_or_default();
                                    let obj_img = grid_p.object_images.get(&obj).cloned();
                                    let people_lookup = grid_p.people.clone();

                                    let wall_t = if r == 0 || grid_p.rooms[r - 1][c] != rm { "wall-t" } else { "" };
                                    let wall_b = if r + 1 == n || grid_p.rooms[r + 1][c] != rm { "wall-b" } else { "" };
                                    let wall_l = if c == 0 || grid_p.rooms[r][c - 1] != rm { "wall-l" } else { "" };
                                    let wall_r = if c + 1 == n || grid_p.rooms[r][c + 1] != rm { "wall-r" } else { "" };
                                    let room_hue = ((rm as u32) * 47) % 360;

                                    let on_cell_click = move |_| {
                                        if blocking {
                                            return;
                                        }

                                        let existing_person = placements
                                            .get()
                                            .into_iter()
                                            .find(|(_, pos)| *pos == (r, c))
                                            .map(|(ch, _)| ch);

                                        if let Some(ch) = existing_person {
                                            placements.update(|map| {
                                                map.remove(&ch);
                                            });
                                            return;
                                        }

                                        let Some(sel) = selected_person.get() else { return; };

                                        if pencil_mode.get() {
                                            notes.update(|map| {
                                                let set = map.entry((r, c)).or_default();
                                                if !set.remove(&sel) {
                                                    set.insert(sel);
                                                }
                                            });
                                        } else {
                                            placements.update(|map| {
                                                map.insert(sel, (r, c));
                                            });
                                        }
                                    };

                                    let on_cell_right_click = move |ev: leptos::ev::MouseEvent| {
                                        ev.prevent_default();
                                        placements.update(|map| {
                                            map.retain(|_, pos| *pos != (r, c));
                                        });
                                        notes.update(|map| {
                                            map.remove(&(r, c));
                                        });
                                    };

                                    let tooltip = if obj != '_' {
                                        format!("{room_title} | {obj_title}")
                                    } else {
                                        room_title
                                    };

                                    view! {
                                        <div
                                            class=format!("cell {wall_t} {wall_b} {wall_l} {wall_r} {}", if blocking { "blocking" } else { "" })
                                            style=format!("background-color: hsl({room_hue}, 24%, 20%);")
                                            title=tooltip
                                            on:click=on_cell_click
                                            on:contextmenu=on_cell_right_click
                                        >
                                            {match obj_img {
                                                Some(url) => view! { <img src=url class="pixel-sprite obj-sprite"/> }.into_any(),
                                                None if obj != '_' => view! { <span class="obj-letter">{obj.to_string()}</span> }.into_any(),
                                                _ => view! { <span/> }.into_any(),
                                            }}

                                            {move || {
                                                let placed_here = placements.get().into_iter()
                                                    .find(|(_, pos)| *pos == (r, c))
                                                    .map(|(ch, _)| ch);
                                                if let Some(ch) = placed_here {
                                                    let avatar = people_lookup.iter()
                                                        .find(|p| p.code == ch)
                                                        .map(|p| p.avatar_url.clone())
                                                        .unwrap_or_default();
                                                    if !avatar.is_empty() {
                                                        view! { <img src=avatar class="pixel-sprite placed-avatar"/> }.into_any()
                                                    } else {
                                                        view! { <div class="placed-token">{ch.to_ascii_uppercase().to_string()}</div> }.into_any()
                                                    }
                                                } else {
                                                    let cell_notes = notes.get().get(&(r, c)).cloned().unwrap_or_default();
                                                    if !cell_notes.is_empty() {
                                                        let text: String = cell_notes.iter().map(|c| c.to_ascii_uppercase()).collect();
                                                        view! { <div class="notes">{text}</div> }.into_any()
                                                    } else {
                                                        view! { <span/> }.into_any()
                                                    }
                                                }
                                            }}
                                        </div>
                                    }
                                }).collect_view()}
                            </div>

                            <aside class="clues-panel">
                                <h2>"Clues"</h2>
                                {people_cards.into_iter().map(|person| {
                                    let code = person.code;
                                    view! {
                                        <div class=if person.is_victim { "clue-card victim" } else { "clue-card" }>
                                            <div class="clue-header">
                                                <strong>{format!("{} ({})", person.name, code.to_ascii_uppercase())}</strong>
                                                {if person.is_victim {
                                                    view! { <span class="victim-tag">"VICTIM"</span> }.into_any()
                                                } else {
                                                    view! { <span/> }.into_any()
                                                }}
                                            </div>
                                            <ul>
                                                {person.clues.into_iter().enumerate().map(|(idx, line)| {
                                                    let is_done = move || checked_clues.get().contains(&(code, idx));
                                                    view! {
                                                        <li
                                                            class=move || if is_done() { "done" } else { "" }
                                                            on:click=move |_| checked_clues.update(|s| {
                                                                if !s.remove(&(code, idx)) {
                                                                    s.insert((code, idx));
                                                                }
                                                            })
                                                        >
                                                            {line}
                                                        </li>
                                                    }
                                                }).collect_view()}
                                            </ul>
                                        </div>
                                    }
                                }).collect_view()}
                            </aside>
                        </main>
                    }.into_any()
                }
            }}
        </div>
    }
}
