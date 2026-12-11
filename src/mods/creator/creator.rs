use rand::seq::{IndexedRandom, SliceRandom};
use rand::Rng;

use std::collections::HashMap;

use crate::mods::common::constants::*;
use crate::mods::common::enums::*;
use crate::mods::common::structs::*;
use crate::mods::common::types::*;
use crate::mods::solver::solver::Solver;

#[derive(Debug, Clone)]
pub struct GeneratedBoard {
    pub n: usize,
    pub rooms: Table,
    pub objects: Table,
    /// Ordered list of (person_char, row, col). Index 0 is always the Victim.
    pub people: Vec<(char, usize, usize)>,
    pub victim_char: char,
    pub killer_char: char,
    pub crime_room: char,
}

impl GeneratedBoard {
    /// Generates a complete, rule-compliant solved Murdoku board of size `n x n`.
    pub fn generate<R: Rng>(n: usize, rng: &mut R) -> Result<Self, String> {
        if !(MIN_SIZE..=MAX_SIZE).contains(&n) {
            return Err(format!("Board size must be between {MIN_SIZE} and {MAX_SIZE}"));
        }

        // Aim for roughly `n` rooms (between 3 and 26, ensuring enough rooms for n-2 suspects outside the crime room)
        let max_rooms = (n + 2).min(26);
        let min_rooms = (n / 2).max(2).min(max_rooms);
        let num_rooms = rng.random_range(min_rooms..=max_rooms);

        // Retry loop in the rare event random rooms don't allow a valid n-rook + crime-room split
        for _attempt in 0..100 {
            let rooms = generate_connected_rooms(n, num_rooms, rng);

            if let Some((placements, crime_room)) = place_people_validly(n, &rooms, rng) {
                let objects = generate_objects(n, &rooms, &placements, rng);

                // Assign unique lowercase initials 'a'..='z' to the `n` placed people
                let mut initials: Vec<char> = ('a'..='z').collect();
                initials.shuffle(rng);
                initials.truncate(n);
                initials.sort_unstable(); // Clean alphabetical order for suspects/victim

                // Pick which index in `placements` is victim (0) and killer (1)
                // `place_people_validly` puts victim at index 0 and killer at index 1
                let mut people = Vec::with_capacity(n);
                for (i, &(r, c)) in placements.iter().enumerate() {
                    people.push((initials[i], r, c));
                }

                let victim_char = people[0].0;
                let killer_char = people[1].0;

                return Ok(Self {
                    n,
                    rooms,
                    objects,
                    people,
                    victim_char,
                    killer_char,
                    crime_room,
                });
            }
        }

        Err("Failed to generate a valid board configuration after 100 attempts".into())
    }



    /// Full pipeline: generates a solved board, harvests all true clues,
    /// and greedily prunes redundant clues until a minimal, uniquely solvable `Game` remains.
    pub fn generate_unique_game<R: Rng>(n: usize, rng: &mut R) -> Result<Game, String> {
        for _attempt in 0..50 {
            let board = Self::generate(n, rng)?;
            let clues_map = board.harvest_true_clues();

            let mut maps = HashMap::new();
            maps.insert("rooms".to_string(), board.rooms);
            maps.insert("objects".to_string(), board.objects);

            let mut game = Game::new_basic(n, maps, clues_map.clone());

            // Check that the full clue set uniquely identifies the solution
            let solver = Solver::new(&game)?;
            if !solver.has_unique_solution() {
                continue;
            }

            // Build a flat list of all removable clues (everything except Clue::Victim)
            let mut removable: Vec<(char, Clue)> = Vec::new();
            for (&person, p_clues) in &clues_map {
                for clue in p_clues {
                    if *clue != Clue::Victim {
                        removable.push((person, clue.clone()));
                    }
                }
            }
            //removable.shuffle(rng);

                        // Shuffle first so clues within the same priority tier are pruned in random order
            removable.shuffle(rng);

            // Prune boring/repetitive clues FIRST so flavorful object & room clues survive LAST
            removable.sort_by_key(|(_, clue)| match clue {
                // Tier 0 (Pruned first): Over-abundant negative & exact-distance clues
                Clue::NotInRoom(_)
                | Clue::NotTouchingWall
                | Clue::NotInCorner
                | Clue::Direction { distance: Some(_), .. } => 0,

                // Tier 1: General direction & room-side clues
                Clue::Direction { distance: None, .. }
                | Clue::RoomSide { .. }
                | Clue::BoardSide(_) => 1,

                // Tier 2: Direct room & wall clues
                Clue::InRoom(_)
                | Clue::SameRoom(_)
                | Clue::TouchingWall
                | Clue::InCorner => 2,

                // Tier 3 (Pruned last -> most likely to survive!): Objects & isolation
                Clue::On(_)
                | Clue::Beside(_)
                | Clue::RoomHas { .. }
                | Clue::Alone => 3,

                Clue::Victim => 4,
            });


            // Greedily prune any clue whose removal keeps the solution unique
            for (person, clue) in removable {
                let p_list = game.clues.get_mut(&person).unwrap();
                let pos = p_list.iter().position(|c| *c == clue).unwrap();
                p_list.remove(pos);

                let still_unique = Solver::new(&game)
                    .map(|s| s.has_unique_solution())
                    .unwrap_or(false);

                if !still_unique {
                    // Load-bearing clue: restore it
                    game.clues.get_mut(&person).unwrap().push(clue);
                }
            }

            // Sort each person's surviving clues cleanly for deterministic output
            for p_clues in game.clues.values_mut() {
                p_clues.sort_by_key(|c| format!("{c:?}"));
            }

            return Ok(game);
        }

        Err("Could not generate a uniquely solvable puzzle after 50 board attempts".into())
    }

    /// Evaluates every clue type against the solved board and returns all factually true clues.
    pub fn harvest_true_clues(&self) -> HashMap<char, Vec<Clue>> {
        let n = self.n;
        let mut result: HashMap<char, Vec<Clue>> = HashMap::with_capacity(n);

        // Precompute object counts per room for `RoomHas`
        let mut room_obj_counts: HashMap<(char, char), usize> = HashMap::new();
        for r in 0..n {
            for c in 0..n {
                let obj = self.objects[r][c];
                if obj != '_' {
                    *room_obj_counts.entry((self.rooms[r][c], obj)).or_insert(0) += 1;
                }
            }
        }

        // Precompute bounding boxes per room for `RoomSide`
        let mut room_bounds: HashMap<char, (usize, usize, usize, usize)> = HashMap::new();
        for r in 0..n {
            for c in 0..n {
                let rm = self.rooms[r][c];
                let entry = room_bounds
                    .entry(rm)
                    .or_insert((usize::MAX, 0, usize::MAX, 0));
                entry.0 = entry.0.min(r); // min_r
                entry.1 = entry.1.max(r); // max_r
                entry.2 = entry.2.min(c); // min_c
                entry.3 = entry.3.max(c); // max_c
            }
        }

        let dirs = [(-1isize, 0), (1, 0), (0, -1), (0, 1)];

        for (i, &(person, r, c)) in self.people.iter().enumerate() {
            let mut clues = Vec::new();

            if i == 0 {
                clues.push(Clue::Victim);
            }

            let my_room = self.rooms[r][c];
            let my_obj = self.objects[r][c];

            // 1. On(obj)
            if my_obj.is_ascii_lowercase() {
                clues.push(Clue::On(my_obj));
            }

            // 2. Beside(obj) - orthogonal neighbors in the exact same room
            let mut beside_objs = Vec::new();
            for (dr, dc) in dirs {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr >= 0 && nr < n as isize && nc >= 0 && nc < n as isize {
                    let (ur, uc) = (nr as usize, nc as usize);
                    if self.rooms[ur][uc] == my_room {
                        let adj_obj = self.objects[ur][uc];
                        if adj_obj != '_' && !beside_objs.contains(&adj_obj) {
                            beside_objs.push(adj_obj);
                            clues.push(Clue::Beside(adj_obj));
                        }
                    }
                }
            }

            // 3. InRoom / NotInRoom
            clues.push(Clue::InRoom(my_room));
            for &other_room in room_bounds.keys() {
                if other_room != my_room {
                    clues.push(Clue::NotInRoom(other_room));
                }
            }

            // 4. Alone
            let room_occupants = self
                .people
                .iter()
                .filter(|&&(_, pr, pc)| self.rooms[pr][pc] == my_room)
                .count();
            if room_occupants == 1 {
                clues.push(Clue::Alone);
            }

            // 5. Wall & Corner
            let wall_n = r == 0 || self.rooms[r - 1][c] != my_room;
            let wall_s = r + 1 == n || self.rooms[r + 1][c] != my_room;
            let wall_w = c == 0 || self.rooms[r][c - 1] != my_room;
            let wall_e = c + 1 == n || self.rooms[r][c + 1] != my_room;

            if wall_n || wall_s || wall_w || wall_e {
                clues.push(Clue::TouchingWall);
            } else {
                clues.push(Clue::NotTouchingWall);
            }

            if (wall_n && wall_w) || (wall_n && wall_e) || (wall_s && wall_w) || (wall_s && wall_e) {
                clues.push(Clue::InCorner);
            } else {
                clues.push(Clue::NotInCorner);
            }

            // 6. RoomHas { object, count }
            for (&(rm, obj), &cnt) in &room_obj_counts {
                if rm == my_room {
                    clues.push(Clue::RoomHas {
                        object: obj,
                        count: None,
                    });
                    clues.push(Clue::RoomHas {
                        object: obj,
                        count: Some(cnt),
                    });
                }
            }

            // 7. BoardSide
            if r == 0 {
                clues.push(Clue::BoardSide(Direction::North));
            }
            if r + 1 == n {
                clues.push(Clue::BoardSide(Direction::South));
            }
            if c == 0 {
                clues.push(Clue::BoardSide(Direction::West));
            }
            if c + 1 == n {
                clues.push(Clue::BoardSide(Direction::East));
            }

            // 8. RoomSide
            let (min_r, max_r, min_c, max_c) = room_bounds[&my_room];
            if r == min_r {
                clues.push(Clue::RoomSide {
                    dir: Direction::North,
                    room: my_room,
                });
            }
            if r == max_r {
                clues.push(Clue::RoomSide {
                    dir: Direction::South,
                    room: my_room,
                });
            }
            if c == min_c {
                clues.push(Clue::RoomSide {
                    dir: Direction::West,
                    room: my_room,
                });
            }
            if c == max_c {
                clues.push(Clue::RoomSide {
                    dir: Direction::East,
                    room: my_room,
                });
            }

            // 9. Relational clues against every other person (SameRoom & Direction)
            for (j, &(other_person, or, oc)) in self.people.iter().enumerate() {
                if i == j {
                    continue;
                }

                if self.rooms[or][oc] == my_room {
                    clues.push(Clue::SameRoom(other_person));
                }

                if r < or {
                    clues.push(Clue::Direction {
                        dir: Direction::North,
                        target: other_person,
                        distance: None,
                    });
                    clues.push(Clue::Direction {
                        dir: Direction::North,
                        target: other_person,
                        distance: Some(or - r),
                    });
                } else if r > or {
                    clues.push(Clue::Direction {
                        dir: Direction::South,
                        target: other_person,
                        distance: None,
                    });
                    clues.push(Clue::Direction {
                        dir: Direction::South,
                        target: other_person,
                        distance: Some(r - or),
                    });
                }

                if c < oc {
                    clues.push(Clue::Direction {
                        dir: Direction::West,
                        target: other_person,
                        distance: None,
                    });
                    clues.push(Clue::Direction {
                        dir: Direction::West,
                        target: other_person,
                        distance: Some(oc - c),
                    });
                } else if c > oc {
                    clues.push(Clue::Direction {
                        dir: Direction::East,
                        target: other_person,
                        distance: None,
                    });
                    clues.push(Clue::Direction {
                        dir: Direction::East,
                        target: other_person,
                        distance: Some(c - oc),
                    });
                }
            }
            result.insert(person, clues);
        }
        result
    }
}


/// Grows `num_rooms` connected regions simultaneously so every room is guaranteed 4-connected.
fn generate_connected_rooms<R: Rng>(n: usize, num_rooms: usize, rng: &mut R) -> Table {
    let mut rooms = [['_'; MAX_SIZE]; MAX_SIZE];

    let mut all_cells: Vec<(usize, usize)> = Vec::with_capacity(n * n);
    for r in 0..n {
        for c in 0..n {
            all_cells.push((r, c));
        }
    }
    all_cells.shuffle(rng);

    let room_labels: Vec<char> = ('a'..='z').take(num_rooms).collect();
    let mut frontiers: Vec<Vec<(usize, usize)>> = vec![Vec::new(); num_rooms];

    // Seed each room with 1 distinct cell
    for (idx, &label) in room_labels.iter().enumerate() {
        let (r, c) = all_cells[idx];
        rooms[r][c] = label;
        frontiers[idx].push((r, c));
    }

    let mut unassigned = n * n - num_rooms;
    let dirs: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    while unassigned > 0 {
        // Pick a random room that still has frontier cells
        let active: Vec<usize> = (0..num_rooms)
            .filter(|&i| !frontiers[i].is_empty())
            .collect();

        let room_idx = *active.choose(rng).unwrap();
        let label = room_labels[room_idx];

        // Pick a random cell in this room's frontier
        let f_idx = rng.random_range(0..frontiers[room_idx].len());
        let (r, c) = frontiers[room_idx][f_idx];

        // Find empty orthogonal neighbors
        let mut neighbors = Vec::with_capacity(4);
        for (dr, dc) in dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr >= 0 && nr < n as isize && nc >= 0 && nc < n as isize {
                let (ur, uc) = (nr as usize, nc as usize);
                if rooms[ur][uc] == '_' {
                    neighbors.push((ur, uc));
                }
            }
        }

        if neighbors.is_empty() {
            frontiers[room_idx].swap_remove(f_idx);
        } else {
            let (nr, nc) = *neighbors.choose(rng).unwrap();
            rooms[nr][nc] = label;
            frontiers[room_idx].push((nr, nc));
            unassigned -= 1;
        }
    }

    rooms
}

/// Finds a valid n-rook placement where `crime_room` contains exact 2 people (indices 0 & 1),
/// and all other `n - 2` people are placed outside `crime_room`.
fn place_people_validly<R: Rng>(
    n: usize,
    rooms: &Table,
    rng: &mut R,
) -> Option<(Vec<(usize, usize)>, char)> {
    // Collect cells per room
    let mut room_cells: Vec<(char, Vec<(usize, usize)>)> = Vec::new();
    for ch in 'a'..='z' {
        let mut cells = Vec::new();
        for r in 0..n {
            for c in 0..n {
                if rooms[r][c] == ch {
                    cells.push((r, c));
                }
            }
        }
        if !cells.is_empty() {
            room_cells.push((ch, cells));
        }
    }
    room_cells.shuffle(rng);

    for (crime_room, cells) in room_cells {
        // Find all valid pairs of non-attacking cells inside `crime_room`
        let mut pairs = Vec::new();
        for i in 0..cells.len() {
            for j in (i + 1)..cells.len() {
                let (r1, c1) = cells[i];
                let (r2, c2) = cells[j];
                if r1 != r2 && c1 != c2 {
                    pairs.push(((r1, c1), (r2, c2)));
                }
            }
        }
        pairs.shuffle(rng);

        for (p_victim, p_killer) in pairs {
            let mut placements = vec![p_victim, p_killer];
            let used_rows = (1u32 << p_victim.0) | (1u32 << p_killer.0);
            let used_cols = (1u32 << p_victim.1) | (1u32 << p_killer.1);

            if fill_remaining_rooks(n, rooms, crime_room, used_rows, used_cols, &mut placements, rng) {
                return Some((placements, crime_room));
            }
        }
    }

    None
}

fn fill_remaining_rooks<R: Rng>(
    n: usize,
    rooms: &Table,
    crime_room: char,
    used_rows: u32,
    used_cols: u32,
    placements: &mut Vec<(usize, usize)>,
    rng: &mut R,
) -> bool {
    if placements.len() == n {
        return true;
    }

    // Pick the first unused row (or MRV over unused rows for speed)
    let mut best_row = None;
    let mut best_cols: Vec<usize> = Vec::new();

    for r in 0..n {
        if (used_rows & (1 << r)) != 0 {
            continue;
        }
        let mut valid_cols = Vec::new();
        for c in 0..n {
            if (used_cols & (1 << c)) == 0 && rooms[r][c] != crime_room {
                valid_cols.push(c);
            }
        }
        if valid_cols.is_empty() {
            return false;
        }
        if best_row.is_none() || valid_cols.len() < best_cols.len() {
            best_row = Some(r);
            best_cols = valid_cols;
        }
    }

    let r = best_row.unwrap();
    best_cols.shuffle(rng);

    for c in best_cols {
        placements.push((r, c));
        if fill_remaining_rooks(
            n,
            rooms,
            crime_room,
            used_rows | (1 << r),
            used_cols | (1 << c),
            placements,
            rng,
        ) {
            return true;
        }
        placements.pop();
    }

    false
}

/// Populates walkable ('a'..='z') and blocking ('A'..='Z') objects.
/// Blocking objects are never placed on occupied squares.
fn generate_objects<R: Rng>(
    n: usize,
    rooms: &Table,
    placements: &[(usize, usize)],
    rng: &mut R,
) -> Table {
    let mut objects = [['_'; MAX_SIZE]; MAX_SIZE];
    let max_per_object = (n / 3).max(1);
    let mut counts: std::collections::HashMap<char, usize> = std::collections::HashMap::new();

    let num_walkable = (n / 2).clamp(1, 10);
    let num_blocking = (n / 2).clamp(1, 10);

    let mut walkable_chars: Vec<char> = ('a'..='z').collect();
    walkable_chars.shuffle(rng);
    walkable_chars.truncate(num_walkable);

    let mut blocking_chars: Vec<char> = ('A'..='Z').collect();
    blocking_chars.shuffle(rng);
    blocking_chars.truncate(num_blocking);

    // 1. Place walkable objects under ~40% of people (respecting max_per_object)
    for &(r, c) in placements {
        if rng.random_bool(0.4) {
            let available: Vec<char> = walkable_chars
                .iter()
                .copied()
                .filter(|ch| counts.get(ch).copied().unwrap_or(0) < max_per_object)
                .collect();
            if let Some(&chosen) = available.choose(rng) {
                objects[r][c] = chosen;
                *counts.entry(chosen).or_insert(0) += 1;
            }
        }
    }

    // 2. Scatter additional walkable & blocking objects across unoccupied cells (~18% density)
    for r in 0..n {
        for c in 0..n {
            if placements.contains(&(r, c)) || rooms[r][c] == '_' {
                continue;
            }
            if rng.random_bool(0.18) {
                let pool = if rng.random_bool(0.55) {
                    &blocking_chars
                } else {
                    &walkable_chars
                };
                let available: Vec<char> = pool
                    .iter()
                    .copied()
                    .filter(|ch| counts.get(ch).copied().unwrap_or(0) < max_per_object)
                    .collect();
                if let Some(&chosen) = available.choose(rng) {
                    objects[r][c] = chosen;
                    *counts.entry(chosen).or_insert(0) += 1;
                }
            }
        }
    }

    objects
}

