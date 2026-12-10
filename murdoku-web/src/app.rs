use std::collections::{BTreeSet, HashMap};
use leptos::ev;
use leptos::html::*;
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};

use crate::api::{
    check_solution, generate_puzzle, get_hint, get_setup_options, ModelOptionDto, PersonDto,
    PuzzleDto, SetupOptionsDto,
};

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

#[derive(Clone, Copy)]
struct GameSignals {
    size: RwSignal<usize>,
    selected_era: RwSignal<String>,
    selected_geo: RwSignal<String>,
    selected_loc: RwSignal<String>,
    selected_text_model: RwSignal<String>,
    selected_image_model: RwSignal<String>,
    reuse_objects: RwSignal<bool>,
    loading: RwSignal<bool>,
    puzzle: RwSignal<Option<PuzzleDto>>,
    selected_person: RwSignal<Option<char>>,
    pencil_mode: RwSignal<bool>,
    placements: RwSignal<HashMap<char, (usize, usize)>>,
    notes: RwSignal<HashMap<(usize, usize), BTreeSet<char>>>,
    checked_clues: RwSignal<BTreeSet<(char, usize)>>,
    status_msg: RwSignal<String>,
    llm_warnings: RwSignal<Vec<String>>,
}

impl GameSignals {
    fn new() -> Self {
        Self {
            size: RwSignal::new(6),
            selected_era: RwSignal::new(String::new()),
            selected_geo: RwSignal::new(String::new()),
            selected_loc: RwSignal::new(String::new()),
            selected_text_model: RwSignal::new(String::new()),
            selected_image_model: RwSignal::new(String::new()),
            reuse_objects: RwSignal::new(true),
            loading: RwSignal::new(false),
            puzzle: RwSignal::new(None),
            selected_person: RwSignal::new(None),
            pencil_mode: RwSignal::new(false),
            placements: RwSignal::new(HashMap::new()),
            notes: RwSignal::new(HashMap::new()),
            checked_clues: RwSignal::new(BTreeSet::new()),
            status_msg: RwSignal::new(String::new()),
            llm_warnings: RwSignal::new(Vec::new()),
        }
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let sig = GameSignals::new();
    let setup_res = Resource::new(|| (), |_| async move { get_setup_options().await });
    let defaults_applied = RwSignal::new(false);

    Effect::new(move |_| {
        if defaults_applied.get() {
            return;
        }
        if let Some(Ok(opts)) = setup_res.get() {
            let default_text = opts
                .text_models
                .first()
                .map(|m| m.value.clone())
                .unwrap_or_else(|| "none".to_string());
            let default_img = opts
                .image_models
                .first()
                .map(|m| m.value.clone())
                .unwrap_or_else(|| "none".to_string());

            sig.selected_text_model.set(default_text);
            sig.selected_image_model.set(default_img);
            defaults_applied.set(true);
        }
    });

    (
        Stylesheet(
            leptos_meta::StylesheetProps::builder()
                .id("leptos")
                .href("/pkg/murdoku-web.css")
                .build(),
        ),
        Title(
            leptos_meta::TitleProps::builder()
                .text("Murdoku — Detective Grid Mystery")
                .build(),
        ),
        div().class("container").child((
            TopBar(TopBarProps { sig }),
            Suspense(
                SuspenseProps::builder()
                    .fallback(|| {
                        div()
                            .class("setup-panel")
                            .child("Loading available AI models & settings...")
                    })
                    .children(ToChildren::to_children(move || {
                        SetupSection(SetupSectionProps { setup_res, sig })
                    }))
                    .build(),
            ),
            ErrorModal(ErrorModalProps {
                warnings: sig.llm_warnings,
            }),
            StatusBanner(StatusBannerProps {
                status_msg: sig.status_msg,
            }),
            PlayArea(PlayAreaProps { sig }),
        )),
    )
}

#[component]
fn TopBar(sig: GameSignals) -> impl IntoView {
    let on_new_game = move |_| {
        if sig.loading.get() {
            return;
        }
        sig.loading.set(true);
        sig.llm_warnings.set(Vec::new());
        sig.status_msg
            .set("Generating mystery, story & pixel sprites...".to_string());

        let (n, era, geo, loc, text_choice, image_choice, reuse) = (
            sig.size.get(),
            sig.selected_era.get(),
            sig.selected_geo.get(),
            sig.selected_loc.get(),
            sig.selected_text_model.get(),
            sig.selected_image_model.get(),
            sig.reuse_objects.get(),
        );

        leptos::task::spawn_local(async move {
            match generate_puzzle(n, era, geo, loc, text_choice, image_choice, reuse).await {
                Ok(dto) => {
                    sig.selected_person.set(dto.people.first().map(|p| p.code));
                    sig.placements.set(HashMap::new());
                    sig.notes.set(HashMap::new());
                    sig.checked_clues.set(BTreeSet::new());
                    sig.status_msg.set(String::new());
                    sig.llm_warnings.set(dto.warnings.clone());
                    sig.puzzle.set(Some(dto));
                }
                Err(e) => {
                    sig.status_msg.set(String::new());
                    sig.llm_warnings
                        .set(vec![format!("Puzzle generation failed: {e}")]);
                }
            }
            sig.loading.set(false);
        });
    };

    let on_check = move |_| {
        let current = sig.placements.get();
        leptos::task::spawn_local(async move {
            match check_solution(current).await {
                Ok(res) => sig.status_msg.set(res.message),
                Err(e) => sig.status_msg.set(format!("Check failed: {e}")),
            }
        });
    };

    let on_hint = move |_| {
        let current = sig.placements.get();
        let people = sig.puzzle.get().map(|p| p.people).unwrap_or_default();

        leptos::task::spawn_local(async move {
            match get_hint(current).await {
                Ok(h) => {
                    sig.placements.update(|map| {
                        map.retain(|_, pos| *pos != (h.row, h.col));
                        map.insert(h.person, (h.row, h.col));
                    });
                    let full_name = people
                        .iter()
                        .find(|p| p.code == h.person)
                        .map(|p| format!("{} ({})", p.name, h.person.to_ascii_uppercase()))
                        .unwrap_or_else(|| h.person.to_ascii_uppercase().to_string());

                    sig.status_msg.set(format!(
                        "Hint: placed {full_name} at row {}, col {}.",
                        h.row + 1,
                        h.col + 1
                    ));
                }
                Err(e) => sig.status_msg.set(format!("Hint failed: {e}")),
            }
        });
    };

    header().class("topbar").child((
        h1().child("MURDOKU"),
        div().class("action-buttons").child((
            button()
                .class("btn primary")
                .disabled(move || sig.loading.get())
                .on(ev::click, on_new_game)
                .child(move || {
                    if sig.loading.get() {
                        "Generating..."
                    } else {
                        "New Mystery"
                    }
                }),
            label().class("checkbox-label").child((
                input()
                    .attr("type", "checkbox")
                    .prop("checked", move || sig.reuse_objects.get())
                    .on(ev::change, move |e| {
                        sig.reuse_objects.set(event_target_checked(&e))
                    }),
                " Reuse object images if possible",
            )),
            move || {
                sig.puzzle.get().is_some().then(|| {
                    (
                        button()
                            .class(move || {
                                if sig.pencil_mode.get() {
                                    "btn active"
                                } else {
                                    "btn"
                                }
                            })
                            .on(ev::click, move |_| sig.pencil_mode.update(|m| *m = !*m))
                            .child(move || {
                                if sig.pencil_mode.get() {
                                    "Pencil: ON"
                                } else {
                                    "Pencil: OFF"
                                }
                            }),
                        button()
                            .class("btn")
                            .on(ev::click, on_hint)
                            .child("Hint"),
                        button()
                            .class("btn success")
                            .on(ev::click, on_check)
                            .child("Check Solution"),
                    )
                })
            },
        )),
    ))
}

#[component]
fn SetupSection(
    setup_res: Resource<Result<SetupOptionsDto, ServerFnError>>,
    sig: GameSignals,
) -> impl IntoView {
    section().class("setup-panel").child(move || match setup_res.get() {
        None => div()
            .class("setup-loading")
            .child("Discovering settings & available AI models...")
            .into_any(),
        Some(Err(e)) => div()
            .class("setup-loading")
            .child(format!("Failed to load setup options: {e}"))
            .into_any(),
        Some(Ok(opts)) => div()
            .class("setup-grid")
            .child((
                string_select("Era", "🎲 Random Era", opts.eras, sig.selected_era),
                string_select(
                    "Geographical Location",
                    "🎲 Random Location",
                    opts.geo_locs,
                    sig.selected_geo,
                ),
                string_select(
                    "Closer Location",
                    "🎲 Random Venue",
                    opts.closer_locs,
                    sig.selected_loc,
                ),
                model_select(
                    "Story and Characters by",
                    "None (Generic Fallback Names)",
                    opts.text_models,
                    sig.selected_text_model,
                ),
                model_select(
                    "Illustration by",
                    "None (Cached / Letters Only)",
                    opts.image_models,
                    sig.selected_image_model,
                ),
                size_select(sig.size),
            ))
            .into_any(),
    })
}

fn string_select(
    title: &'static str,
    random_label: &'static str,
    items: Vec<String>,
    target: RwSignal<String>,
) -> impl IntoView {
    div().class("field-group").child((
        label().child(title),
        select()
            .on(ev::change, move |e| target.set(event_target_value(&e)))
            .child((
                option().value("").child(random_label),
                items
                    .into_iter()
                    .map(|item| {
                        let val = item.clone();
                        option().value(val).child(item)
                    })
                    .collect_view(),
            )),
    ))
}

fn model_select(
    title: &'static str,
    none_label: &'static str,
    models: Vec<ModelOptionDto>,
    target: RwSignal<String>,
) -> impl IntoView {
    div().class("field-group").child((
        label().child(title),
        select()
            .prop("value", move || target.get())
            .on(ev::change, move |e| target.set(event_target_value(&e)))
            .child((
                models
                    .into_iter()
                    .map(|m| option().value(m.value).child(m.label))
                    .collect_view(),
                option().value("none").child(none_label),
            )),
    ))
}

fn size_select(size: RwSignal<usize>) -> impl IntoView {
    let sizes = [
        ("4", "4 x 4 (Quick)"),
        ("6", "6 x 6 (Standard)"),
        ("8", "8 x 8 (Challenging)"),
        ("10", "10 x 10 (Expert)"),
        ("12", "12 x 12 (Master)"),
    ];
    div().class("field-group").child((
        label().child("Game size"),
        select()
            .prop("value", move || size.get().to_string())
            .on(ev::change, move |e| {
                if let Ok(v) = event_target_value(&e).parse::<usize>() {
                    size.set(v);
                }
            })
            .child(
                sizes
                    .into_iter()
                    .map(|(val, text)| option().value(val).child(text))
                    .collect_view(),
            ),
    ))
}

#[component]
fn ErrorModal(warnings: RwSignal<Vec<String>>) -> impl IntoView {
    move || {
        let list = warnings.get();
        (!list.is_empty()).then(|| {
            div().class("modal-backdrop").child(
                div().class("error-modal").child((
                    h3().child("AI Provider Warning"),
                    p().child("One or more selected AI models could not complete the request. You can play with the fallback setup or pick a different provider/model above:"),
                    ul().child(
                        list.into_iter()
                            .map(|w| li().child(w))
                            .collect_view(),
                    ),
                    button()
                        .class("btn primary")
                        .on(ev::click, move |_| warnings.set(Vec::new()))
                        .child("OK, Select Another Model"),
                )),
            )
        })
    }
}

#[component]
fn StatusBanner(status_msg: RwSignal<String>) -> impl IntoView {
    move || {
        let msg = status_msg.get();
        (!msg.is_empty()).then(|| div().class("status-banner").child(msg))
    }
}

#[component]
fn PlayArea(sig: GameSignals) -> impl IntoView {
    move || match sig.puzzle.get() {
        None => div()
            .class("welcome")
            .child(p().child("Choose your setting and AI models above, then click 'New Mystery' to generate a uniquely solvable Murdoku case."))
            .into_any(),
        Some(dto) => (
            section().class("story-box").child((
                div().class("setting-tag").child(dto.setting_summary.clone()),
                p().class("story-text").child(dto.story.clone()),
            )),
            SuspectBar(SuspectBarProps {
                people: dto.people.clone(),
                sig,
            }),
            main().class("playfield").child((
                BoardGrid(BoardGridProps {
                    puzzle: dto.clone(),
                    sig,
                }),
                CluesPanel(CluesPanelProps {
                    people: dto.people,
                    checked_clues: sig.checked_clues,
                }),
            )),
        )
            .into_any(),
    }
}

#[component]
fn SuspectBar(people: Vec<PersonDto>, sig: GameSignals) -> impl IntoView {
    div().class("suspect-bar").child(
        people
            .into_iter()
            .map(|person| {
                let code = person.code;
                button()
                    .class(move || {
                        format!(
                            "suspect-chip {} {} {}",
                            if sig.selected_person.get() == Some(code) { "selected" } else { "" },
                            if sig.placements.get().contains_key(&code) { "placed" } else { "" },
                            if person.is_victim { "victim" } else { "" }
                        )
                    })
                    .on(ev::click, move |_| sig.selected_person.set(Some(code)))
                    .child((
                        if !person.avatar_url.is_empty() {
                            img()
                                .src(person.avatar_url)
                                .class("pixel-sprite avatar")
                                .into_any()
                        } else {
                            span()
                                .class("badge")
                                .child(code.to_ascii_uppercase().to_string())
                                .into_any()
                        },
                        span().class("suspect-name").child(person.name),
                        person.is_victim.then(|| span().class("victim-tag").child("VICTIM")),
                    ))
            })
            .collect_view(),
    )
}

#[component]
fn BoardGrid(puzzle: PuzzleDto, sig: GameSignals) -> impl IntoView {
    let n = puzzle.size;
    div()
        .class("board-grid")
        .style(format!("grid-template-columns: repeat({n}, 56px);"))
        .child(
            (0..n)
                .flat_map(|r| (0..n).map(move |c| (r, c)))
                .map(|(r, c)| {
                    let rm = puzzle.rooms[r][c];
                    let obj = puzzle.objects[r][c];
                    let blocking = obj.is_ascii_uppercase();
                    let room_title = puzzle.room_names.get(&rm).cloned().unwrap_or_default();
                    let obj_title = puzzle.object_names.get(&obj).cloned().unwrap_or_default();
                    let obj_img = puzzle.object_images.get(&obj).cloned();
                    let people_lookup = puzzle.people.clone();

                    let wall_t = if r == 0 || puzzle.rooms[r - 1][c] != rm { "wall-t" } else { "" };
                    let wall_b = if r + 1 == n || puzzle.rooms[r + 1][c] != rm { "wall-b" } else { "" };
                    let wall_l = if c == 0 || puzzle.rooms[r][c - 1] != rm { "wall-l" } else { "" };
                    let wall_r = if c + 1 == n || puzzle.rooms[r][c + 1] != rm { "wall-r" } else { "" };
                    let room_hue = ((rm as u32) * 47) % 360;

                    let tooltip = if obj != '_' {
                        format!("{room_title} | {obj_title}")
                    } else {
                        room_title
                    };

                    let on_click = move |_| {
                        if blocking {
                            return;
                        }
                        let existing = sig
                            .placements
                            .get()
                            .into_iter()
                            .find(|(_, pos)| *pos == (r, c))
                            .map(|(ch, _)| ch);

                        if let Some(ch) = existing {
                            sig.placements.update(|map| {
                                map.remove(&ch);
                            });
                            return;
                        }

                        let Some(sel) = sig.selected_person.get() else {
                            return;
                        };

                        if sig.pencil_mode.get() {
                            sig.notes.update(|map| {
                                let set = map.entry((r, c)).or_default();
                                if !set.remove(&sel) {
                                    set.insert(sel);
                                }
                            });
                        } else {
                            sig.placements.update(|map| {
                                map.insert(sel, (r, c));
                            });
                        }
                    };

                    let on_right_click = move |e: ev::MouseEvent| {
                        e.prevent_default();
                        sig.placements.update(|map| {
                            map.retain(|_, pos| *pos != (r, c));
                        });
                        sig.notes.update(|map| {
                            map.remove(&(r, c));
                        });
                    };

                    div()
                        .class(format!(
                            "cell {wall_t} {wall_b} {wall_l} {wall_r} {}",
                            if blocking { "blocking" } else { "" }
                        ))
                        .style(format!("background-color: hsl({room_hue}, 24%, 20%);"))
                        .title(tooltip)
                        .on(ev::click, on_click)
                        .on(ev::contextmenu, on_right_click)
                        .child((
                            match obj_img {
                                Some(url) => img().src(url).class("pixel-sprite obj-sprite").into_any(),
                                None if obj != '_' => span().class("obj-letter").child(obj.to_string()).into_any(),
                                _ => ().into_any(),
                            },
                            move || {
                                let placed = sig
                                    .placements
                                    .get()
                                    .into_iter()
                                    .find(|(_, pos)| *pos == (r, c))
                                    .map(|(ch, _)| ch);

                                if let Some(ch) = placed {
                                    let avatar = people_lookup
                                        .iter()
                                        .find(|p| p.code == ch)
                                        .map(|p| p.avatar_url.clone())
                                        .unwrap_or_default();
                                    if !avatar.is_empty() {
                                        img()
                                            .src(avatar)
                                            .class("pixel-sprite placed-avatar")
                                            .into_any()
                                    } else {
                                        div()
                                            .class("placed-token")
                                            .child(ch.to_ascii_uppercase().to_string())
                                            .into_any()
                                    }
                                } else {
                                    let cell_notes =
                                        sig.notes.get().get(&(r, c)).cloned().unwrap_or_default();
                                    if !cell_notes.is_empty() {
                                        let text: String = cell_notes
                                            .iter()
                                            .map(|c| c.to_ascii_uppercase())
                                            .collect();
                                        div().class("notes").child(text).into_any()
                                    } else {
                                        ().into_any()
                                    }
                                }
                            },
                        ))
                })
                .collect_view(),
        )
}

#[component]
fn CluesPanel(
    people: Vec<PersonDto>,
    checked_clues: RwSignal<BTreeSet<(char, usize)>>,
) -> impl IntoView {
    aside().class("clues-panel").child((
        h2().child("Clues"),
        people
            .into_iter()
            .map(|person| {
                let code = person.code;
                div()
                    .class(if person.is_victim {
                        "clue-card victim"
                    } else {
                        "clue-card"
                    })
                    .child((
                        div().class("clue-header").child((
                            strong().child(format!(
                                "{} ({})",
                                person.name,
                                code.to_ascii_uppercase()
                            )),
                            person.is_victim.then(|| span().class("victim-tag").child("VICTIM")),
                        )),
                        ul().child(
                            person
                                .clues
                                .into_iter()
                                .enumerate()
                                .map(|(idx, line)| {
                                    li()
                                        .class(move || {
                                            if checked_clues.get().contains(&(code, idx)) {
                                                "done"
                                            } else {
                                                ""
                                            }
                                        })
                                        .on(ev::click, move |_| {
                                            checked_clues.update(|s| {
                                                if !s.remove(&(code, idx)) {
                                                    s.insert((code, idx));
                                                }
                                            });
                                        })
                                        .child(line)
                                })
                                .collect_view(),
                        ),
                    ))
            })
            .collect_view(),
    ))
}
