use std::fs;

// const FILE_PATH: &str = "data/temp.txt";
const FILE_PATH: &str = "data/org.txt";

fn main() {
    let lines = read_lines();
    println!("[PART 1]: {}", get_total_instruction_count(&lines));

    let long_text = lines.join("");
    println!("[PART 2]: {}", get_minimum_instruction_length(&long_text));
}

fn read_lines() -> Vec<String> {
    match fs::read_to_string(FILE_PATH) {
        Ok(text) => {
            let mut lines = text
                .split('\n')
                .map(|line| line.to_string())
                .collect::<Vec<String>>();
            lines.pop();
            return lines;
        },
        Err(err) => panic!("{}", err),
    }
}

fn get_total_instruction_count(lines: &Vec<String>) -> usize {
    lines.iter().map(|line| get_minimum_instruction_length(line)).sum()
}

fn get_minimum_instruction_length(line: &str) -> usize {
    let chars: Vec<char> = line.chars().collect();

    'outer: for chunk_len in 1..line.len() {
        let mut chunk: Vec<char> = chars[0..chunk_len].to_vec();

        'inner: for start_i in (0..line.len()).step_by(chunk_len) {
            for i in 0..chunk_len {
                let ch_i = i + start_i;
                if ch_i >= line.len() {
                    break 'inner;
                }

                match chunk[i] {
                    '?' => {
                        if chars[ch_i] != '?' {
                            chunk[i] = chars[ch_i];
                        }
                    },
                    other => {
                        if chars[ch_i] == '?' {
                            continue;
                        }

                        if other != chars[ch_i] {
                            continue 'outer;
                        }
                    },
                }
            }
        }

        return chunk_len;
    }

    line.len() 
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_minimum_instruction_length() {
        assert_eq!(get_minimum_instruction_length("rgbrgbrgbr"), 3);
        assert_eq!(get_minimum_instruction_length("?rv"), 2);
        assert_eq!(get_minimum_instruction_length("o??v???y"), 5);
        assert_eq!(get_minimum_instruction_length("??bg?v??"), 4);
        assert_eq!(get_minimum_instruction_length("??b?????"), 1);
        assert_eq!(get_minimum_instruction_length("???"), 1);
        assert_eq!(get_minimum_instruction_length("g??oyy"), 6);
        assert_eq!(get_minimum_instruction_length("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"), 16);
    }
}

