use std::path::Path;

use aoc::read_lines;

const MAP: &[u8] = "roygbv".as_bytes();

fn node_distance(a: usize, b: usize) -> usize{
    if a == b {
        return 6
    } else {
        return if b >= a { b - a } else { MAP.len() + b - a }
    }
}

fn silver(){
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path  = Path::new(file!()).parent().unwrap().join(filename);
    let lines = read_lines(&path);
    for line in lines {
        let mut prev_node: usize = 0;
        let mut d: usize = 0;
        for char in line.as_bytes() {
            if let Some(node) = MAP.iter().position(|v| v == char) {
                d += node_distance(prev_node, node);
                prev_node = node;
                
            }
        }
        println!("{d}")

    }
}

fn gold(){
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path  = Path::new(file!()).parent().unwrap().join(filename);
    let lines = read_lines(&path);
    for line in lines {
        let mut program: Vec<usize> = Vec::new();
        for char in line.as_bytes() {
            if let Some(node) = MAP.iter().position(|v| v == char) {
                program.push(node);
            }
        }
        // Rearrengement
        program.sort_by_key(|&v| (6 - v) % 6);

        let mut prev_node: usize = 0;
        let mut d: usize = 0;
        for node in program {
            d += node_distance(prev_node, node);
            prev_node = node;
        }
        println!("{d}")

    }
    
    


}

fn main() {
    silver();
    gold();
}

