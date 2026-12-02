use std::fmt;

/// Enum for directions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Direction::North => "north",
            Direction::East => "east",
            Direction::South => "south",
            Direction::West => "west",
        };
        write!(f, "{name}")
    }
}

/// Enum for clue types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clue {
    Victim,       // victim
    On(char),     // on <object>
    Beside(char), // beside <object>
    Direction {
        dir: Direction,
        target: char,            // <person>
        distance: Option<usize>, // optional <distance>
    },
    InRoom(char),    // in_room <room>
    NotInRoom(char), // not_in_room <room>
    SameRoom(char),  // same_room <person>
    Alone,           // alone
    TouchingWall,    // touching_wall
    NotTouchingWall, // not_touching_wall
    InCorner,        // in_corner
    NotInCorner,     // not_in_corner
    RoomHas {
        object: char,         // preserves case ('a' = walkable, 'O' = blocking)
        count: Option<usize>, // None = at least 1, Some(k) = exact count k
    },
    BoardSide(Direction), // top (North), bottom (South), left (West), right (East)
    RoomSide {
        dir: Direction, // top/bottom/left/right
        room: char,     // lowercase room initial
    },
}

impl fmt::Display for Clue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Clue::Victim => write!(f, "VICTIM"),
            Clue::On(obj) => write!(f, "on '{obj}'"),
            Clue::Beside(obj) => write!(f, "beside '{obj}'"),
            Clue::Direction {
                dir,
                target,
                distance: Some(d),
            } => write!(f, "{dir} of '{target}' by {d}"),
            Clue::Direction {
                dir,
                target,
                distance: None,
            } => write!(f, "{dir} of '{target}'"),
            Clue::InRoom(room) => write!(f, "in room '{room}'"),
            Clue::NotInRoom(room) => write!(f, "not in room '{room}'"),
            Clue::SameRoom(person) => write!(f, "in same room as '{person}'"),
            Clue::Alone => write!(f, "alone in room"),
            Clue::TouchingWall => write!(f, "touching wall"),
            Clue::NotTouchingWall => write!(f, "not touching wall"),
            Clue::InCorner => write!(f, "in corner"),
            Clue::NotInCorner => write!(f, "not in corner"),
            Clue::RoomHas {
                object,
                count: Some(d),
            } => write!(f, "room has {d} of '{object}'"),
            Clue::RoomHas {
                object,
                count: None,
            } => write!(f, "room has '{object}'"),
            Clue::BoardSide(dir) => write!(f, "on {dir} side of board"),
            Clue::RoomSide { dir, room } => write!(f, "on {dir} side of room '{room}'"),
        }
    }
}