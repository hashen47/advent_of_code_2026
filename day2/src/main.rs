use std::fs;
use std::collections::HashMap;

const FILE_PATH: &str = "data/org.txt";
const WAYPOINT: [u8; 6] = [b'r', b'o', b'y', b'g', b'b', b'v'];

fn main() {
    let instruction = read_line();
    println!("[PART 1]: {}", cal_robot_travel_distance(&instruction));
    println!("[PART 2]: {}", cal_max_robot_travel_distance(&instruction));
}

fn read_line() -> String {
    match fs::read_to_string(FILE_PATH) {
        Ok(text) => {
            let lines = text.split('\n').collect::<Vec<&str>>();
            return lines[0].to_string();
        },
        Err(err) => panic!("{}", err),
    }
}

fn cal_robot_travel_distance(instruction: &str) -> usize {
    let chars = instruction.bytes().collect::<Vec<u8>>();

    let mut distance: usize = 1;
    let mut i: usize = 0;

    while i < chars.len() {
        if WAYPOINT[distance % WAYPOINT.len()] == chars[i] {
            i += 1;
        }
        distance += 1;
    }

    distance-1
}

fn cal_max_robot_travel_distance(instruction: &str) -> usize {
    let mut m: HashMap<u8, usize> = HashMap::new();
    for ch in instruction.bytes() {
        m.entry(ch)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut distance_maximize_instruction = String::new();
    
    for ch in &WAYPOINT {
        match m.get_mut(ch) {
            Some(count) => {
                for _ in 0..*count {
                    distance_maximize_instruction.push(char::from(*ch));
                }
                *count = 0;
                break;
            },
            None => {},
        }
    }

    for ch in WAYPOINT.iter().rev() {
        match m.get(ch) {
            Some(count) => {
                for _ in 0..*count {
                    distance_maximize_instruction.push(char::from(*ch));
                }
            },
            None => {},
        }
    }

    cal_robot_travel_distance(distance_maximize_instruction.as_str())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_cal_robot_travel_distance() {
        use crate::cal_robot_travel_distance;

        assert_eq!(cal_robot_travel_distance(&"obbvb"), 16);
        assert_eq!(cal_robot_travel_distance(&"roygbv"), 11);
        assert_eq!(cal_robot_travel_distance(&"vbgyor"), 30);
        assert_eq!(cal_robot_travel_distance(&"vvvvvv"), 35);
    }

    #[test]
    fn test_cal_max_robot_travel_distance() {
        use crate::cal_max_robot_travel_distance;

        assert_eq!(cal_max_robot_travel_distance(&"rybryb"), 32);
        assert_eq!(cal_max_robot_travel_distance(&"vrvbvg"), 33);
        assert_eq!(cal_max_robot_travel_distance(&"groovyyoyo"), 55);
        assert_eq!(cal_max_robot_travel_distance(&"roygbvroygbvroygbv"), 103);
    }
}
