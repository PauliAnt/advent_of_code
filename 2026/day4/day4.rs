use aoc::read_lines;
use std::path::{Path, PathBuf};

fn check_valid(instructions: &mut Vec<u8>, barcode: &Vec<u8>) -> bool {
    
    
    for ii in 0..barcode.len() {
        // Rolling index on the instructions that loops around
        let jj = ii.rem_euclid(instructions.len());

        // If we encounter a "?" in barcode we just move to next
        if barcode[ii] == b"?"[0] {
            continue;
        }
        
        // If the instruction is wildcard and the barcode is not we replace the wildcard with the barcode value
        if instructions[jj] == b"?"[0] {
            instructions[jj] = barcode[ii]
        } else if !(barcode[ii] == instructions[jj]) { // Then if neither of those check out we compare
            return false;
        }

    }

    return true;
}

fn silver(path: &PathBuf) {
    let lines = read_lines(path);

    let mut output = 0;
    for line in lines {
        let barcode = line.as_bytes().to_vec();
        for n_ins in 1..=barcode.iter().len() {
            let mut instructions = barcode[..n_ins].to_vec();

            if check_valid(&mut instructions, &barcode) {
                output += n_ins;
                break;
            }
        }
    }
    println!("{:?}", output);
}

fn gold(path: &PathBuf) {
    let lines = read_lines(path);
    let combined = lines.join("");

    let barcode = combined.as_bytes().to_vec();
    let mut output = 0;
    for n_ins in 1..=barcode.iter().len() {
        // Instructions contain the wildcards from the input
        let mut instructions = barcode[..n_ins].to_vec();

        if check_valid(&mut instructions, &barcode) {
            output += n_ins;
            break;
        }
    }
    println!("{:?}", output);
}

fn main() {
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path = Path::new(file!()).parent().unwrap().join(filename);
    println!("{:?}", path);
    silver(&path);
    gold(&path);
}
