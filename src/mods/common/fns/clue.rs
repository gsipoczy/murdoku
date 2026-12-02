use crate::mods::common::fns::general::*;
use crate::mods::common::enums::*;

/// Parses one human-readable clue line like `"north cecil 3"` or `"alone"`.
pub fn parse_single_clue(line: &str) -> Result<Clue, String> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.is_empty() {
        return Err("empty clue line".into());
    }

    let keyword = tokens[0].to_ascii_lowercase();

    // Helper closure to extract the first letter of the 2nd token
    let get_arg1_char = || -> Result<char, String> {
        let arg = tokens.get(1).ok_or("missing argument")?;
        extract_initial(arg).ok_or_else(|| format!("invalid name '{arg}'"))
    };
    let get_arg1_char_object = || -> Result<char, String> {
        let arg = tokens.get(1).ok_or("missing argument")?;
        extract_object_initial(arg).ok_or_else(|| format!("invalid name '{arg}'"))
    };

    // Helper closure to ensure no unexpected extra arguments were passed
    let expect_len = |expected: usize| -> Result<(), String> {
        if tokens.len() != expected {
            Err(format!("expected {expected} tokens, got {}", tokens.len()))
        } else {
            Ok(())
        }
    };

    match keyword.as_str() {
        "victim" => {
            expect_len(1)?;
            Ok(Clue::Victim)
        }
        "on" => {
            expect_len(2)?;
            let obj = get_arg1_char_object()?;
            if obj.is_ascii_uppercase() {
                return Err(format!(
                    "cannot stand 'on' blocking object '{obj}' (must be lowercase)"
                ));
            }
            Ok(Clue::On(obj))
        }
        "beside" => {
            expect_len(2)?;
            Ok(Clue::Beside(get_arg1_char_object()?))
        }
        "in_room" => {
            expect_len(2)?;
            Ok(Clue::InRoom(get_arg1_char()?))
        }
        "not_in_room" => {
            expect_len(2)?;
            Ok(Clue::NotInRoom(get_arg1_char()?))
        }
        "same_room" => {
            expect_len(2)?;
            Ok(Clue::SameRoom(get_arg1_char()?))
        }
        "alone" => {
            expect_len(1)?;
            Ok(Clue::Alone)
        }
        "touching_wall" => {
            expect_len(1)?;
            Ok(Clue::TouchingWall)
        }
        "not_touching_wall" => {
            expect_len(1)?;
            Ok(Clue::NotTouchingWall)
        }
        "in_corner" => {
            expect_len(1)?;
            Ok(Clue::InCorner)
        }
        "not_in_corner" => {
            expect_len(1)?;
            Ok(Clue::NotInCorner)
        }
        "north" | "east" | "south" | "west" => {
            if !(2..=3).contains(&tokens.len()) {
                return Err("expected '<dir> <person> [distance]'".into());
            }
            let dir = match keyword.as_str() {
                "north" => Direction::North,
                "east" => Direction::East,
                "south" => Direction::South,
                "west" => Direction::West,
                _ => unreachable!(),
            };
            let target = get_arg1_char()?;
            let distance = match tokens.get(2) {
                Some(dist_str) => {
                    let d = dist_str
                        .parse::<usize>()
                        .map_err(|_| format!("invalid distance '{dist_str}'"))?;
                    if d == 0 {
                        return Err("distance must be >= 1".into());
                    }
                    Some(d)
                }
                None => None,
            };
            Ok(Clue::Direction {
                dir,
                target,
                distance,
            })
        }
        "room_has" => {
            if !(2..=3).contains(&tokens.len()) {
                return Err("expected 'room_has <object> [count]'".into());
            }
            let object = get_arg1_char_object()?; // Preserves case ('a' vs 'O')!
            let count = match tokens.get(2) {
                Some(cnt_str) => {
                    let c = cnt_str
                        .parse::<usize>()
                        .map_err(|_| format!("invalid object count '{cnt_str}'"))?;
                    Some(c)
                }
                None => None,
            };
            Ok(Clue::RoomHas { object, count })
        }
        "top" | "bottom" | "left" | "right" => {
            if !(1..=2).contains(&tokens.len()) {
                return Err("expected '<top|bottom|left|right> [room]'".into());
            }
            let dir = match keyword.as_str() {
                "top" => Direction::North,
                "bottom" => Direction::South,
                "left" => Direction::West,
                "right" => Direction::East,
                _ => unreachable!(),
            };
            match tokens.get(1) {
                None => Ok(Clue::BoardSide(dir)),
                Some(room_arg) => {
                    let room = extract_initial(room_arg)
                        .ok_or_else(|| format!("invalid room name '{room_arg}'"))?;
                    Ok(Clue::RoomSide { dir, room })
                }
            }
        }

        other => Err(format!("unknown clue keyword '{other}'")),
    }
}
