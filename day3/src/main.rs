use std::fs;

const FILE_PATH: &str = "data/org.txt";
const TREE: u8 = b'#';

fn main() {
    let lines = read_lines();
    let map = generate_map(&lines);
    println!("[PART 1]: {}", cal_tree_square_count(&map));
    println!("[PART 2]: {}", cal_tree_square_count_with_rotations(&map));
}

fn read_lines() -> Vec<String> {
    match fs::read_to_string(FILE_PATH) {
        Ok(text) => {
            let lines = text.split('\n')
                .map(|line| line.to_string())
                .collect::<Vec<String>>();
            return lines;
        },
        Err(err) => panic!("{}", err),
    }
}

fn generate_map(lines: &Vec<String>) -> Vec<Vec<u8>> {
    let mut map: Vec<Vec<u8>> = Vec::new();

    for line in lines {
        if *line == "" {
            break;
        }

        let mut row = Vec::new();
        for ch in line.bytes() {
            row.push(ch);
        }
        map.push(row);
    }

    map
}

fn cal_tree_square_count(map: &Vec<Vec<u8>>) -> u64 {
    let mut square_count: u64 = 0;

    for row_i in 0..map.len() {
        for col_i in 0..map[0].len() {
            let ch = map[row_i][col_i];
            if ch != TREE {
                continue;
            }

            let mut offset: usize = 1;
            while row_i + offset < map.len() && col_i + offset < map[0].len() {
                if map[row_i][col_i + offset] == TREE
                    && map[row_i + offset][col_i] == TREE
                    && map[row_i + offset][col_i + offset] == TREE
                {
                    square_count += 1;
                }
                offset += 1;
            }
        }
    }

    square_count
}

fn cal_tree_square_count_with_rotations(map: &Vec<Vec<u8>>) -> u64 {
    let mut square_count: u64 = 0;

    for row_i in 0..map.len() {
        for col_i in 0..map[0].len() {
            let mut offset1: usize = 1;
            while row_i + offset1 < map.len() && col_i + offset1 < map[0].len() {
                // rotate
                for offset2 in 0..offset1 {
                    if map[row_i][col_i + offset2] == TREE                          // top left
                        && map[row_i + offset2][col_i + offset1] == TREE            // top right
                        && map[row_i + offset1][col_i + offset1 - offset2] == TREE  // bot right
                        && map[row_i + offset1 - offset2][col_i] == TREE            // bot left
                    {
                        square_count += 1;
                    }
                }

                offset1 += 1;
            }
        }
    }

    square_count
}

#[cfg(test)]
mod tests {
    use crate::generate_map;
    use crate::cal_tree_square_count;
    use crate::cal_tree_square_count_with_rotations;

    #[test]
    fn test_cal_tree_square_count_equal_to_one() {
        let map = generate_map(&vec![
            "#...#".to_string(),
            ".....".to_string(),
            ".....".to_string(),
            ".....".to_string(),
            "#...#".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 1);

        let map = generate_map(&vec![
            ".#..#".to_string(),
            ".....".to_string(),
            ".....".to_string(),
            ".#..#".to_string(),
            ".....".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 1);

        let map = generate_map(&vec![
            ".....".to_string(),
            ".....".to_string(),
            ".##..".to_string(),
            ".##..".to_string(),
            ".....".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 1);

        let map = generate_map(&vec![
            "#.###".to_string(),
            ".##.#".to_string(),
            "##.##".to_string(),
            ".#.#.".to_string(),
            ".##.#".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 1);
    }

    #[test]
    fn test_cal_tree_square_count_equal_to_two() {
        let map = generate_map(&vec![
            "#..#".to_string(),
            ".##.".to_string(),
            ".##.".to_string(),
            "#..#".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 2);

        let map = generate_map(&vec![
            "#...#".to_string(),
            ".....".to_string(),
            "..#.#".to_string(),
            ".....".to_string(),
            "#.#.#".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 2);

        let map = generate_map(&vec![
            "#...#..".to_string(),
            ".......".to_string(),
            "..#...#".to_string(),
            ".......".to_string(),
            "#...#..".to_string(),
            ".......".to_string(),
            "..#...#".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 2);

        let map = generate_map(&vec![
            ".##..".to_string(),
            ".##.#".to_string(),
            ".....".to_string(),
            "#.##.".to_string(),
            "..##.".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 2);
    }

    #[test]
    fn test_cal_tree_square_count_equal_to_custom_value() {
        let map = generate_map(&vec![
            "#.#.#".to_string(),
            ".....".to_string(),
            "#.#.#".to_string(),
            ".....".to_string(),
            "#.#.#".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 5);

        let map = generate_map(&vec![
            "#####".to_string(),
            "#####".to_string(),
            "#####".to_string(),
            "#####".to_string(),
            "#####".to_string(),
        ]);
        assert_eq!(cal_tree_square_count(&map), 30);
    }

    #[test]
    fn test_cal_tree_square_count_with_rotations_equal_to_one() {
        let map = generate_map(&vec![
            "#...#".to_string(),
            ".....".to_string(),
            ".....".to_string(),
            ".....".to_string(),
            "#...#".to_string(),
        ]);
        assert_eq!(cal_tree_square_count_with_rotations(&map), 1);

        let map = generate_map(&vec![
            ".#...".to_string(),
            "....#".to_string(),
            ".....".to_string(),
            "#....".to_string(),
            "...#.".to_string(),
        ]);
        assert_eq!(cal_tree_square_count_with_rotations(&map), 1);

        let map = generate_map(&vec![
            "..#..".to_string(),
            ".....".to_string(),
            "#...#".to_string(),
            ".....".to_string(),
            "..#..".to_string(),
        ]);
        assert_eq!(cal_tree_square_count_with_rotations(&map), 1);

        let map = generate_map(&vec![
            "....#..".to_string(),
            ".......".to_string(),
            "#......".to_string(),
            ".......".to_string(),
            "......#".to_string(),
            ".......".to_string(),
            "..#....".to_string(),
        ]);
        assert_eq!(cal_tree_square_count_with_rotations(&map), 1);
    }

    #[test]
    fn test_cal_tree_square_count_with_rotations_equal_to_six() {
        let map = generate_map(&vec![
            "#..#..#".to_string(),
            ".......".to_string(),
            ".......".to_string(),
            "#..#..#".to_string(),
            ".......".to_string(),
            ".......".to_string(),
            "#..#..#".to_string(),
        ]);
        assert_eq!(cal_tree_square_count_with_rotations(&map), 6);

        let map = generate_map(&vec![
            "..#....".to_string(),
            "....#..".to_string(),
            ".#....#".to_string(),
            "...#...".to_string(),
            "#....#.".to_string(),
            "..#....".to_string(),
            "....#..".to_string(),
        ]);
        assert_eq!(cal_tree_square_count_with_rotations(&map), 6);
    }

    #[test]
    fn test_cal_tree_square_count_with_rotations_equal_to_custom_value() {
        let map = generate_map(&vec![
            "#.###".to_string(),
            ".##.#".to_string(),
            "##.##".to_string(),
            ".#.#.".to_string(),
            ".##.#".to_string(),
        ]);
        assert_eq!(cal_tree_square_count_with_rotations(&map), 5);

        let map = generate_map(&vec![
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
        ]);
        assert_eq!(cal_tree_square_count_with_rotations(&map), 196);
    }
}
