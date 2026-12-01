use std::fs;
use std::collections::HashMap;

// const FILE_PATH: &str = "data/temp.txt";
const FILE_PATH: &str = "data/org.txt";

fn main() {
    let lines = read_lines();
    solution(&lines);
}

fn read_lines() -> Vec<String> {
    match fs::read_to_string(FILE_PATH) {
        Ok(text) => {
            let mut lines = text.split('\n')
                .map(|line| line.to_string())
                .collect::<Vec<String>>();
            lines.pop();
            return lines;
        },
        Err(err) => panic!("{}", err),
    }
}

fn solution(lines: &Vec<String>) {
    let mut map: HashMap<&str, u64> = HashMap::new();
    for line in lines {
        map.entry(line.as_str())
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut counts: Vec<(u64, u64)> = Vec::new();
    for (id, count) in &map {
        counts.push((id.parse().expect("not a number"), *count));
    }

    counts.sort_by(|a, b| b.1.cmp(&a.1));

    println!("[PART 1 (3 most common items)] : {}", counts[0].0 * counts[1].0 * counts[2].0);
    println!("[PART 2 (3 least common items)]: {}", counts[counts.len()-3].0 * counts[counts.len()-2].0 * counts[counts.len()-1].0);
}
