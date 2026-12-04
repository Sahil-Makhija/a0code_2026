use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read},
    vec,
};

pub fn read_file_limit(path: &str, max_bytes: u64) -> io::Result<String> {
    let file = File::open(path)?;
    let mut buffer = String::new();

    // Limit the reader to `max_bytes`
    file.take(max_bytes).read_to_string(&mut buffer)?;

    Ok(buffer)
}

pub fn read_file(input_file_path: &str) -> io::Result<Vec<String>> {
    let file = File::open(input_file_path)?;
    let reader = BufReader::new(file);
    let mut file_lines: Vec<String> = vec![];
    for line in reader.lines() {
        let line = line?;
        file_lines.push(line);
    }
    Ok(file_lines)
}

pub fn extract_nums(input_file_path: &str) -> Vec<isize> {
    let mut nums = vec![];
    if let Ok(lines) = read_file(input_file_path) {
        for line in lines {
            if let Ok(num) = line.trim().parse() {
                nums.push(num);
            }
        }
    }
    nums
}

pub fn get_first_line(input_file_path: &str) -> String {
    let mut first_line = String::from("");
    if let Ok(lines) = read_file(input_file_path) {
        match lines.get(0) {
            Some(line) => {
                first_line.push_str(&line.trim());
            }
            None => {}
        }
    }
    first_line
}
