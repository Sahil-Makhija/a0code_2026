use std::println;

use a0code_2026::get_first_line;

pub fn get_color_position(c: &char) -> Option<isize> {
    match c {
        'r' => Some(1),
        'o' => Some(2),
        'y' => Some(3),
        'g' => Some(4),
        'b' => Some(5),
        'v' => Some(6),
        _ => None,
    }
}

pub fn create_inputs(input_file_path: &str) -> Vec<char> {
    let first_line = get_first_line(input_file_path);
    first_line.trim().chars().collect()
}

pub fn get_total_distance(inputs: &Vec<char>) -> isize {
    let mut curr_pos = 1;
    let mut total_distance = 0;

    for c in inputs {
        match get_color_position(&c) {
            Some(des_pos) => {
                let diff = (des_pos - curr_pos + 6) % 6;
                total_distance += if diff == 0 { 6 } else { diff };
                curr_pos = des_pos;
            }
            None => {
                println!("Unknown color found!")
            }
        }
    }

    total_distance
}

pub fn get_max_dist(c: &char) -> isize {
    let curr_pos = 1;
    match get_color_position(c) {
        Some(dest) => {
            let diff = (dest - curr_pos + 6) % 6;
            return if diff == 0 { 6 } else { diff };
        }
        None => return 0,
    }
}

pub fn sort_waypoints(inputs: &mut Vec<char>) {
    inputs.sort_by(|a, b| get_max_dist(b).cmp(&get_max_dist(a)));
}

pub fn part_1(input_file_path: &str) -> isize {
    let inputs = create_inputs(input_file_path);
    get_total_distance(&inputs)
}

pub fn part_2(input_file_path: &str) -> isize {
    let mut inputs = create_inputs(input_file_path);
    sort_waypoints(&mut inputs);
    get_total_distance(&inputs)
}
