use crate::mods::common::types::*;
use crate::mods::common::constants::*;

/// Extracts the lowercase first character if it is `'a'..='z'`.
pub fn extract_initial(word: &str) -> Option<char> {
    word.trim()
        .chars()
        .next()
        .map(|c| c.to_ascii_lowercase())
        .filter(|c| matches!(c, 'a'..='z'))
}

/// For objects keep small and capital
pub fn extract_object_initial(word: &str) -> Option<char> {
    word.trim()
        .chars()
        .next()
        .filter(|c| matches!(c, 'a'..='z' | 'A'..='Z'))
}

pub fn mask_and(target: &mut Bitboard, other: &Bitboard) {
    for r in 0..MAX_SIZE {
        target[r] &= other[r];
    }
}
pub fn mask_and_not(target: &mut Bitboard, other: &Bitboard) {
    for r in 0..MAX_SIZE {
        target[r] &= !other[r];
    }
}
pub fn count_bits(board: &Bitboard) -> u32 {
    board.iter().map(|row| row.count_ones()).sum()
}
