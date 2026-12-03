use std::collections::HashMap;
use std::io::{self, Write};
use rand::seq::SliceRandom;
use crate::mods::common::constants::*;
use crate::mods::common::types::*;
use crate::mods::common::enums::*;
use crate::mods::common::structs::*;
use crate::mods::common::fns::general::*;


pub struct Solver {
    n: usize,
    rooms: Table,
    //objects: Table,
    people: Vec<char>,
    victim_idx: usize,
    clues: Vec<Vec<Clue>>,
    initial_masks: Vec<Bitboard>,
}

impl Solver {
    pub fn new(
        game: &Game
    ) -> Result<Self, String> {

        let n = game.size;
        let location = &game.maps;
        let clues_map = &game.clues;

        let rooms = *location.get("rooms").ok_or("Missing 'rooms' table")?;
        let objects = *location.get("objects").ok_or("Missing 'objects' table")?;

        // Sort people alphabetically so indexing is deterministic
        let mut people: Vec<char> = clues_map.keys().copied().collect();
        people.sort();

        if people.len() != n {
            return Err(format!("Expected {n} people, found {}", people.len()));
        }

        let mut victim_idx = None;
        let mut clues = Vec::with_capacity(n);

        for (idx, &p) in people.iter().enumerate() {
            let p_clues = clues_map[&p].clone();
            if p_clues.contains(&Clue::Victim) {
                if victim_idx.is_some() {
                    return Err("Multiple victims found".into());
                }
                victim_idx = Some(idx);
            }
            clues.push(p_clues);
        }

        let victim_idx = victim_idx.ok_or("No victim defined in clues")?;

        // 1. Base walkable squares (empty '_' or lowercase object)
        let mut base_free: Bitboard = [0; MAX_SIZE];
        for r in 0..n {
            for c in 0..n {
                let obj = objects[r][c];
                if obj == '_' || obj.is_ascii_lowercase() {
                    base_free[r] |= 1 << c;
                }
            }
        }

        // 2. Precompute Wall & Corner bitboards
        let (wall_mask, corner_mask) = compute_walls_and_corners(n, &rooms);

        // 3. Apply all unary clues to shrink each person's initial valid squares
        let mut initial_masks = vec![base_free; n];

        for (idx, p_clues) in clues.iter().enumerate() {
            for clue in p_clues {
                match *clue {
                    Clue::On(obj) => {
                        let mut m: Bitboard = [0; MAX_SIZE];
                        for r in 0..n {
                            for c in 0..n {
                                if objects[r][c] == obj {
                                    m[r] |= 1 << c;
                                }
                            }
                        }
                        mask_and(&mut initial_masks[idx], &m);
                    }
                    Clue::Beside(obj) => {
                        let mut m: Bitboard = [0; MAX_SIZE];
                        let dirs = [(-1isize, 0), (1, 0), (0, -1), (0, 1)];
                        for r in 0..n {
                            for c in 0..n {
                                if objects[r][c] == obj {
                                    let room = rooms[r][c];
                                    for (dr, dc) in dirs {
                                        let nr = r as isize + dr;
                                        let nc = c as isize + dc;
                                        if nr >= 0 && nr < n as isize && nc >= 0 && nc < n as isize
                                        {
                                            let (nr, nc) = (nr as usize, nc as usize);
                                            if rooms[nr][nc] == room {
                                                m[nr] |= 1 << nc;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        mask_and(&mut initial_masks[idx], &m);
                    }
                    Clue::InRoom(target_room) => {
                        let m = room_mask(n, &rooms, target_room);
                        mask_and(&mut initial_masks[idx], &m);
                    }
                    Clue::NotInRoom(target_room) => {
                        let m = room_mask(n, &rooms, target_room);
                        mask_and_not(&mut initial_masks[idx], &m);
                    }
                    Clue::TouchingWall => mask_and(&mut initial_masks[idx], &wall_mask),
                    Clue::NotTouchingWall => mask_and_not(&mut initial_masks[idx], &wall_mask),
                    Clue::InCorner => mask_and(&mut initial_masks[idx], &corner_mask),
                    Clue::NotInCorner => mask_and_not(&mut initial_masks[idx], &corner_mask),
                    Clue::RoomHas { object, count } => {
                        // Count how many times `object` appears in each room
                        let mut counts_by_room: HashMap<char, usize> = HashMap::new();
                        for r in 0..n {
                            for c in 0..n {
                                if objects[r][c] == object {
                                    *counts_by_room.entry(rooms[r][c]).or_insert(0) += 1;
                                }
                            }
                        }

                        // Build bitmask of all cells belonging to matching rooms
                        let mut m: Bitboard = [0; MAX_SIZE];
                        for r in 0..n {
                            for c in 0..n {
                                let room = rooms[r][c];
                                let actual = counts_by_room.get(&room).copied().unwrap_or(0);
                                let matches = match count {
                                    None => actual >= 1,
                                    Some(expected) => actual == expected,
                                };
                                if matches {
                                    m[r] |= 1 << c;
                                }
                            }
                        }
                        mask_and(&mut initial_masks[idx], &m);
                    }
                    Clue::BoardSide(dir) => {
                        let mut m: Bitboard = [0; MAX_SIZE];
                        match dir {
                            Direction::North => m[0] = (1 << n) - 1,     // Top row
                            Direction::South => m[n - 1] = (1 << n) - 1, // Bottom row
                            Direction::West => {
                                for r in 0..n {
                                    m[r] |= 1 << 0; // Leftmost column
                                }
                            }
                            Direction::East => {
                                for r in 0..n {
                                    m[r] |= 1 << (n - 1); // Rightmost column
                                }
                            }
                        }
                        mask_and(&mut initial_masks[idx], &m);
                    }
                    Clue::RoomSide { dir, room } => {
                        // 1. Find the bounding box (min/max row and col) of `room`
                        let mut min_r = usize::MAX;
                        let mut max_r = 0;
                        let mut min_c = usize::MAX;
                        let mut max_c = 0;

                        for r in 0..n {
                            for c in 0..n {
                                if rooms[r][c] == room {
                                    min_r = min_r.min(r);
                                    max_r = max_r.max(r);
                                    min_c = min_c.min(c);
                                    max_c = max_c.max(c);
                                }
                            }
                        }

                        // 2. Select all cells of `room` sitting on that extreme coordinate
                        let mut m: Bitboard = [0; MAX_SIZE];
                        if min_r != usize::MAX {
                            for r in 0..n {
                                for c in 0..n {
                                    if rooms[r][c] != room {
                                        continue;
                                    }
                                    let on_extreme = match dir {
                                        Direction::North => r == min_r, // top
                                        Direction::South => r == max_r, // bottom
                                        Direction::West => c == min_c,  // left
                                        Direction::East => c == max_c,  // right
                                    };
                                    if on_extreme {
                                        m[r] |= 1 << c;
                                    }
                                }
                            }
                        }
                        mask_and(&mut initial_masks[idx], &m);
                    }

                    _ => {} // Relational clues checked during backtracking
                }
            }
        }

        Ok(Self {
            n,
            rooms,
            //objects,
            people,
            victim_idx,
            clues,
            initial_masks,
        })
    }

    /// Finds the solution and returns placements sorted: suspects first, victim last.
    pub fn solve(&self) -> Option<Vec<Placement>> {
        let mut placements: Vec<Option<(usize, usize)>> = vec![None; self.n];
        let masks = self.initial_masks.clone();

        if self.backtrack(&mut placements, &masks, 0, 0, 0) {
            let mut result = Vec::with_capacity(self.n);

            // Add all suspects first (already sorted alphabetically)
            for idx in 0..self.n {
                if idx != self.victim_idx {
                    let (r, c) = placements[idx].unwrap();
                    result.push(Placement {
                        person: self.people[idx],
                        row: r,
                        col: c,
                        is_victim: false,
                    });
                }
            }

            // Add victim last
            let (vr, vc) = placements[self.victim_idx].unwrap();
            result.push(Placement {
                person: self.people[self.victim_idx],
                row: vr,
                col: vc,
                is_victim: true,
            });

            Some(result)
        } else {
            None
        }
    }

    fn backtrack(
        &self,
        placements: &mut [Option<(usize, usize)>],
        masks: &[Bitboard],
        used_rows: u32,
        used_cols: u32,
        placed_count: usize,
    ) -> bool {
        if placed_count == self.n {
            return self.verify_final_room_rules(placements);
        }

        // MRV Heuristic: Pick unplaced person with fewest valid cells left
        let mut best_idx = None;
        let mut min_options = u32::MAX;

        for idx in 0..self.n {
            if placements[idx].is_none() {
                let count = count_bits(&masks[idx]);
                if count == 0 {
                    return false; // Dead end!
                }
                if count < min_options {
                    min_options = count;
                    best_idx = Some(idx);
                }
            }
        }

        let idx = best_idx.unwrap();

        // Try each valid (r, c) in masks[idx]
        for r in 0..self.n {
            if (used_rows & (1 << r)) != 0 {
                continue;
            }
            let mut row_bits = masks[idx][r] & !used_cols;
            while row_bits != 0 {
                let c = row_bits.trailing_zeros() as usize;
                row_bits &= row_bits - 1; // Clear lowest set bit

                placements[idx] = Some((r, c));

                if self.is_consistent_so_far(idx, r, c, placements) {
                    // Clone masks and remove row `r` & col `c` for all remaining people
                    let mut next_masks = masks.to_vec();
                    for other in 0..self.n {
                        if placements[other].is_none() {
                            next_masks[other][r] = 0;
                            for row_mask in &mut next_masks[other][..self.n] {
                                *row_mask &= !(1 << c);
                            }
                        }
                    }

                    // Propagate `Alone` immediately if `idx` is alone in their room
                    let placed_room = self.rooms[r][c];
                    if self.clues[idx].contains(&Clue::Alone) {
                        let r_mask = room_mask(self.n, &self.rooms, placed_room);
                        for other in 0..self.n {
                            if placements[other].is_none() {
                                mask_and_not(&mut next_masks[other], &r_mask);
                            }
                        }
                    }

                    if self.backtrack(
                        placements,
                        &next_masks,
                        used_rows | (1 << r),
                        used_cols | (1 << c),
                        placed_count + 1,
                    ) {
                        return true;
                    }
                }

                placements[idx] = None;
            }
        }

        false
    }

    /// Checks relational clues involving the newly placed person `idx` at `(r, c)`
    fn is_consistent_so_far(
        &self,
        idx: usize,
        r: usize,
        c: usize,
        placements: &[Option<(usize, usize)>],
    ) -> bool {
        let my_room = self.rooms[r][c];

        // 1. Check `Alone` for `idx` against already placed people
        if self.clues[idx].contains(&Clue::Alone) {
            for (other_idx, pos) in placements.iter().enumerate() {
                if other_idx != idx {
                    if let Some((or, oc)) = *pos {
                        if self.rooms[or][oc] == my_room {
                            return false;
                        }
                    }
                }
            }
        }

        // 2. Check all clues where idx is either the owner or the target
        for p_idx in 0..self.n {
            let Some((pr, pc)) = placements[p_idx] else {
                continue;
            };
            for clue in &self.clues[p_idx] {
                match *clue {
                    Clue::SameRoom(target_char) => {
                        let t_idx = self.person_index(target_char);
                        if let Some((tr, tc)) = placements[t_idx] {
                            if self.rooms[pr][pc] != self.rooms[tr][tc] {
                                return false;
                            }
                        }
                    }
                    Clue::Direction {
                        dir,
                        target,
                        distance,
                    } => {
                        let t_idx = self.person_index(target);
                        if let Some((tr, tc)) = placements[t_idx] {
                            if !check_direction((pr, pc), (tr, tc), dir, distance) {
                                return false;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        // 3. Early pruning for Victim's room: never allow > 2 people (victim + 1 suspect)
        if let Some((vr, vc)) = placements[self.victim_idx] {
            let v_room = self.rooms[vr][vc];
            let count_in_v_room = placements
                .iter()
                .flatten()
                .filter(|&&(or, oc)| self.rooms[or][oc] == v_room)
                .count();
            if count_in_v_room > 2 {
                return false;
            }
        }
        true
    }
    /// Final check once all n people are placed: Victim's room must have EXACTLY 2 people.
    fn verify_final_room_rules(&self, placements: &[Option<(usize, usize)>]) -> bool {
        let (vr, vc) = placements[self.victim_idx].unwrap();
        let v_room = self.rooms[vr][vc];
        let count_in_v_room = placements
            .iter()
            .flatten()
            .filter(|&&(r, c)| self.rooms[r][c] == v_room)
            .count();
        count_in_v_room == 2
    }
    fn person_index(&self, ch: char) -> usize {
        self.people.iter().position(|&p| p == ch).unwrap()
    }



    /// Step-by-step interactive reveal: shows 1 person at a time, waiting for Enter.
    pub fn reveal_solution(&self, solution: &[Placement]) {
        // Shuffle ALL people (including the victim) so ENTER picks anyone at random
        let mut remaining: Vec<Placement> = solution.to_vec();
        remaining.shuffle(&mut rand::rng());

        let total = solution.len();
        let mut revealed: Vec<Placement> = Vec::with_capacity(total);

        println!("\nSolution ready! ({total} people to reveal)");

        while !remaining.is_empty() {
            print!(
                "\nPress [Enter] for a random person, or type a person's initial (e.g. 'a') + [Enter]: "
            );
            io::stdout().flush().unwrap();

            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            let trimmed = input.trim();

            let chosen_pos = if trimmed.is_empty() {
                // User pressed Enter -> pick the next random person from the shuffled list
                Some(0)
            } else if trimmed.chars().count() == 1 {
                let target_ch = trimmed.chars().next().unwrap().to_ascii_lowercase();

                if revealed.iter().any(|p| p.person == target_ch) {
                    println!("'{}' has already been revealed!", target_ch.to_ascii_uppercase());
                    None
                } else if let Some(idx) = remaining.iter().position(|p| p.person == target_ch) {
                    Some(idx)
                } else {
                    println!("No player starting with '{}'.", target_ch.to_ascii_uppercase());
                    None
                }
            } else {
                println!("Please press [Enter] or enter a single letter.");
                None
            };

            if let Some(idx) = chosen_pos {
                let placement = remaining.remove(idx);
                revealed.push(placement);

                println!(
                    "\n--- Step {}/{}: {} '{}' placed at (row {}, col {}) ---",
                    revealed.len(),
                    total,
                    if placement.is_victim { "VICTIM" } else { "Suspect" },
                    placement.person.to_ascii_uppercase(),
                    placement.row + 1,
                    placement.col + 1
                );

                self.print_board_with_placements(&revealed);
            }
        }

        // All players revealed -> announce the killer
        let victim = revealed.iter().find(|p| p.is_victim).unwrap();
        let v_room = self.rooms[victim.row][victim.col];
        let killer = revealed
            .iter()
            .find(|p| !p.is_victim && self.rooms[p.row][p.col] == v_room)
            .unwrap();

        println!(
            "\nCase closed! The killer is '{}' (in room '{}' with victim '{}').",
            killer.person.to_ascii_uppercase(),
            v_room,
            victim.person.to_ascii_uppercase()
        );
    }


    fn print_board_with_placements(&self, placed: &[Placement]) {
        for r in 0..self.n {
            for c in 0..self.n {
                if let Some(p) = placed.iter().find(|p| p.row == r && p.col == c) {
                    if p.is_victim {
                        print!("[{}]", p.person.to_ascii_uppercase());
                    } else {
                        print!(" {} ", p.person.to_ascii_uppercase());
                    }
                } else {
                    print!(" . ");
                }
            }
            println!();
        }
    }

    /* 
    ********************************************************************************
    UNIQUENESS FUNCTIONS

    The functions below are used to ensure, that a created game has exatly 1 solution.

    ********************************************************************************
    */


    /// Returns `true` if the puzzle has **exactly one** valid solution.
    /// Stops searching immediately as soon as a 2nd solution is found.
    pub fn has_unique_solution(&self) -> bool {
        self.count_solutions(2) == 1
    }

    /// Counts valid solutions up to `limit`.
    pub fn count_solutions(&self, limit: usize) -> usize {
        if limit == 0 {
            return 0;
        }

        let mut placements = [None; MAX_SIZE];
        let mut count = 0;

        // Note: replace `&self.masks` with whatever field name `self.solve()` passes to `self.backtrack`
        self.backtrack_count(
            &mut placements[..self.n],
            &self.initial_masks,
            0,
            0,
            0,
            &mut count,
            limit,
        );

        count
    }

    fn backtrack_count(
        &self,
        placements: &mut [Option<(usize, usize)>],
        masks: &[Bitboard],
        used_rows: u32,
        used_cols: u32,
        placed_count: usize,
        count: &mut usize,
        limit: usize,
    ) {
        if *count >= limit {
            return;
        }

        if placed_count == self.n {
            if self.verify_final_room_rules(placements) {
                *count += 1;
            }
            return;
        }

        // MRV: pick unassigned person with fewest remaining valid cells
        let mut best_idx = None;
        let mut min_candidates = u32::MAX;

        for idx in 0..self.n {
            if placements[idx].is_some() {
                continue;
            }

            let mut candidates = 0;
            for r in 0..self.n {
                if (used_rows & (1 << r)) != 0 {
                    continue;
                }
                candidates += (masks[idx][r] & !used_cols).count_ones();
            }

            if candidates == 0 {
                return; // Dead end
            }

            if candidates < min_candidates {
                min_candidates = candidates;
                best_idx = Some(idx);
                if min_candidates == 1 {
                    break;
                }
            }
        }

        let idx = best_idx.unwrap();

        for r in 0..self.n {
            if (used_rows & (1 << r)) != 0 {
                continue;
            }

            let mut row_bits = masks[idx][r] & !used_cols;
            while row_bits != 0 {
                let c = row_bits.trailing_zeros() as usize;
                row_bits &= row_bits - 1;

                placements[idx] = Some((r, c));

                if self.is_consistent_so_far(idx, r, c, placements) {
                    self.backtrack_count(
                        placements,
                        masks,
                        used_rows | (1 << r),
                        used_cols | (1 << c),
                        placed_count + 1,
                        count,
                        limit,
                    );
                }

                placements[idx] = None;

                if *count >= limit {
                    return;
                }
            }

        }
    }
}




// --- Helper Functions ---
fn check_direction(
    pos: (usize, usize),
    target: (usize, usize),
    dir: Direction,
    distance: Option<usize>,
) -> bool {
    let (r, c) = pos;
    let (tr, tc) = target;
    match (dir, distance) {
        (Direction::North, None) => r < tr,
        (Direction::North, Some(d)) => r + d == tr,
        (Direction::South, None) => r > tr,
        (Direction::South, Some(d)) => tr + d == r,
        (Direction::West, None) => c < tc,
        (Direction::West, Some(d)) => c + d == tc,
        (Direction::East, None) => c > tc,
        (Direction::East, Some(d)) => tc + d == c,
    }
}
fn compute_walls_and_corners(n: usize, rooms: &Table) -> (Bitboard, Bitboard) {
    let mut walls: Bitboard = [0; MAX_SIZE];
    let mut corners: Bitboard = [0; MAX_SIZE];
    for r in 0..n {
        for c in 0..n {
            let room = rooms[r][c];
            let wall_n = r == 0 || rooms[r - 1][c] != room;
            let wall_s = r + 1 == n || rooms[r + 1][c] != room;
            let wall_w = c == 0 || rooms[r][c - 1] != room;
            let wall_e = c + 1 == n || rooms[r][c + 1] != room;
            if wall_n || wall_s || wall_w || wall_e {
                walls[r] |= 1 << c;
            }
            // Two perpendicular walls form a corner
            if (wall_n && wall_w) || (wall_n && wall_e) || (wall_s && wall_w) || (wall_s && wall_e)
            {
                corners[r] |= 1 << c;
            }
        }
    }
    (walls, corners)
}
fn room_mask(n: usize, rooms: &Table, target_room: char) -> Bitboard {
    let mut m: Bitboard = [0; MAX_SIZE];
    for r in 0..n {
        for c in 0..n {
            if rooms[r][c] == target_room {
                m[r] |= 1 << c;
            }
        }
    }
    m
}
