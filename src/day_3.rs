use std::{
    char,
    fs::File,
    io::{self, BufRead, BufReader},
    usize,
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

pub fn get_all_hash_positions(
    input_file_path: &str,
) -> io::Result<(Vec<(usize, usize)>, usize, usize)> {
    let mut hash_positons = vec![];
    let mut max_x = 0;
    let mut max_y = 0;
    let file = File::open(input_file_path)?;
    let reader = BufReader::new(file);
    for (y, line) in reader.lines().enumerate() {
        let line = line?;
        let chars = line.trim().chars();
        for (x, c) in chars.enumerate() {
            if c == '#' {
                hash_positons.push((x, y));
                if x > max_x {
                    max_x = x
                }
            }
        }
    }
    if let Some((_x, y)) = hash_positons.last() {
        max_y = *y;
    }
    Ok((hash_positons, max_x, max_y))
}

pub fn get_required_postions(
    p1: (&usize, &usize),
    p2: (&usize, &usize),
    max_x: &usize,
    max_y: &usize,
) -> Option<((usize, usize), (usize, usize))> {
    // println!("For p1={p1:?}\tp2={p2:?}");
    let (x1, y1) = p1;
    let (x2, y2) = p2;

    let x_diff = x2.abs_diff(*x1);

    let y3 = y1 + x_diff;
    let y4 = y2 + x_diff;
    if y3 > *max_y || y3 < *y1 || y4 > *max_y || y4 < *y2 {
        return None;
    }

    let y_diff = y2.abs_diff(*y1);

    if x2 > x1 {
        if *x1 < y_diff || *x2 < y_diff {
            return None;
        }
        let x3 = x1 - y_diff;
        let x4 = x2 - y_diff;
        return Some(((x3, y3), (x4, y4)));
    } else {
        let x3 = x1 + y_diff;
        let x4 = x2 + y_diff;
        if x3 > *max_x || x4 > *max_x {
            return None;
        }
        return Some(((x3, y3), (x4, y4)));
    }
}

pub fn search_point_linear(hash_positions: &Vec<(usize, usize)>, p: (usize, usize)) -> bool {
    for (x, y) in hash_positions {
        if p.0 == *x && p.1 == *y {
            return true;
        }
    }
    false
}

pub fn search_point(positions: &[(usize, usize)], p: (usize, usize)) -> bool {
    let key = (p.1, p.0);
    let (mut lo, mut hi) = (0, positions.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let (mx, my) = positions[mid];
        match (my, mx).cmp(&key) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return true,
        }
    }
    false
}

pub fn d3_part_2(input_file_path: &str) -> io::Result<usize> {
    let mut squares = 0;
    let (hash_positions, max_x, max_y) = get_all_hash_positions(input_file_path)?;
    for (idx, (x1, y1)) in hash_positions.iter().enumerate() {
        for (x2, y2) in hash_positions.iter().skip(idx + 1) {
            if let Some((p3, p4)) = get_required_postions((x1, y1), (x2, y2), &max_x, &max_y) {
                // println!("    p3={p3:?}\tp4={p4:?}\n");
                if search_point(&hash_positions, p3) && search_point(&hash_positions, p4) {
                    squares += 1;
                }
            }
        }
    }
    Ok(squares / 2)
}
