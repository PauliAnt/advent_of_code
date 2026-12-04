use aoc::{Grid, parse_grid, parse_nums, read_lines};
use std::path::{Path, PathBuf};




fn silver(path:&PathBuf){
    let lines = read_lines(path);
}

fn gold(path:&PathBuf){
    let lines = read_lines(path);
}

fn main() {

    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path  = Path::new(file!()).parent().unwrap().join(filename);
    println!("{:?}", path);
    silver(&path);
    gold(&path);
}
