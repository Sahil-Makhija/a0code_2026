use std::{
    char,
    io::{self},
};

use a0code_2026::read_file_limit;

pub fn get_hash_positions(line: &str) -> Vec<usize> {
    let chars = line.trim().chars();
    let mut hash_positions = vec![];
    for (idx, c) in chars.enumerate() {
        if c == '#' {
            hash_positions.push(idx);
        }
    }
    hash_positions
}

pub fn check_hash_positions(line: &str, x1: usize, x2: usize) -> bool {
    let chars: Vec<char> = line.chars().collect();
    if let (Some(c1), Some(c2)) = (chars.get(x1), chars.get(x2)) {
        if *c1 == '#' && *c2 == '#' {
            return true;
        }
    };
    false
}

pub fn d3_part_1(input_file_path: &str) -> io::Result<usize> {
    let file_content = read_file_limit(input_file_path, 20480)?;
    let lines: Vec<&str> = file_content.split("\n").collect();
    let mut squares = 0;
    for (y, line) in lines.iter().enumerate() {
        let hash_positions = get_hash_positions(line);
        for x1 in &hash_positions {
            for x2 in &hash_positions {
                if x1 != x2 && x2 > x1 {
                    if let Some(target_line) = lines.get(y + x2 - x1) {
                        if check_hash_positions(target_line, *x1, *x2) {
                            squares += 1
                        }
                    };
                }
            }
        }
    }

    Ok(squares)
}
