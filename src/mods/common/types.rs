use crate::mods::common::constants::*;

///Fixed 24x24 grid where only the top-left `n x n` region is populated.
pub type Table = [[char; MAX_SIZE]; MAX_SIZE];