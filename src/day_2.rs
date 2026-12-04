use a0code_2026::get_first_line;

pub fn position(c: &char) -> Option<usize> {
    "roygbv".find(*c).map(|i| i + 1)
}

pub fn create_inputs(input_file_path: &str) -> Vec<usize> {
    let first_line = get_first_line(input_file_path);
    first_line
        .trim()
        .chars()
        .filter_map(|c| position(&c))
        .collect()
}

pub fn step(from: usize, to: usize) -> usize {
    let diff = (to + 6 - from) % 6;
    if diff == 0 { 6 } else { diff }
}

pub fn get_total_distance(inputs: &Vec<usize>) -> usize {
    let mut curr_pos = 1;
    let mut total_distance = 0;

    for dest in inputs {
        total_distance += step(curr_pos, *dest);
        curr_pos = *dest
    }

    total_distance
}

pub fn sort_waypoints(inputs: &mut Vec<usize>) {
    inputs.sort_by(|a, b| (step(1, *b)).cmp(&step(1, *a)));
}

pub fn part_1(input_file_path: &str) -> usize {
    let inputs = create_inputs(input_file_path);
    get_total_distance(&inputs)
}

pub fn part_2(input_file_path: &str) -> usize {
    let mut inputs = create_inputs(input_file_path);
    sort_waypoints(&mut inputs);
    get_total_distance(&inputs)
}
