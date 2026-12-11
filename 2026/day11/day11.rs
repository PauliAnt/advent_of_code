use aoc::{Grid, parse_grid, parse_nums, read_lines};
use std::path::{Path, PathBuf};

use crate::Operation::Addition;


struct Accumulator {
    val: i64
}
impl Accumulator  {
    fn process_instruction(&mut self, instruction: Instruction) -> bool{
        // Check the condition
        if let Some(cond) = instruction.condition {
            match cond {
                Condition::Greater(other) => {
                    if self.val <= other {
                        return false;
                    }
                },
                Condition::Smaller(other) => {
                    if self.val >= other {
                        return false;
                    }
                }
            }
        }

        // operations
        match instruction.operation {
            Operation::Addition(other) => {
                self.val += other
            },
            Operation::Substraction(other) => {
                self.val = other - self.val
            }
            
        }
        true
    }
}
# [derive(Debug)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}
impl Instruction {
    fn new() -> Self{
        return Instruction { operation: Addition(0), condition: None };
    }
}
# [derive(Debug)]
enum Operation {
    Substraction(i64),
    Addition(i64),
}
# [derive(Debug)]
enum Condition {
    Greater(i64),
    Smaller(i64),
}

fn parse_instructions(path: &PathBuf) -> Vec<Instruction>{
    let lines = read_lines(path);
    let mut instructions = Vec::new();
    for line in lines {
        let instruction_raw = line.strip_prefix("acc = ").unwrap();
        let mut instruction = Instruction::new();
        // Operation + condition
        if let Some((operation_raw, condition_raw)) = instruction_raw.split_once(" if ") {
            // Parse condition
            if let Some(other) = condition_raw.strip_prefix("acc > ") {
                instruction.condition = Some(Condition::Greater(other.parse().unwrap()));
            } else if let Some(other) = condition_raw.strip_prefix("acc < ") {
                instruction.condition = Some(Condition::Smaller(other.parse().unwrap()));
                
            }
            // Parse operation
            if let Some(other) = operation_raw.strip_prefix("acc + ") {
                instruction.operation = Operation::Addition(other.parse().unwrap());
            } else if let Some(other) = operation_raw.strip_suffix(" - acc") {
                instruction.operation = Operation::Substraction(other.parse().unwrap());
            }
        } else {
            if let Some(other) = instruction_raw.strip_prefix("acc + ") {
                instruction.operation = Operation::Addition(other.parse().unwrap());
            } else if let Some(other) = instruction_raw.strip_suffix(" - acc") {
                instruction.operation = Operation::Substraction(other.parse().unwrap());
            }
        }
        instructions.push(instruction);


    }
    instructions
    
}

fn reverse_engineer(instructions: &mut Vec<Instruction>, val: i64) {
    let mut candidates = Vec::new();
    candidates.push(val);
    let mut ii = 0;
    while let Some(instruction) = instructions.pop() {

        let mut to_add = Vec::new();
        // Check whether initial candidates pass the check as is
        match instruction.condition {
            Some(Condition::Greater(other)) => {
                for cand in &candidates {
                    if *cand <= other {
                        // Candidate passes as failing the check
                        to_add.push(*cand);
                    }
                }
            },
            Some(Condition::Smaller(other)) => {
                for cand in &candidates {
                    if *cand >= other {
                        // Candidate passes as failing the check
                        to_add.push(*cand);
                    }
                }
            }
            _ => {}
        }
        
        match instruction.operation {
            Operation::Addition(other) => {
                for cand in &mut candidates {
                    *cand -= other
                }
            },
            Operation::Substraction(other) => {
                for cand in &mut candidates {
                    *cand = other - *cand
                }
            }
        }

        // check whether new candidates would have passed the check
        match instruction.condition {
            Some(Condition::Greater(other)) => {
                candidates.retain(|cand| *cand > other);
            },
            Some(Condition::Smaller(other)) => {
                candidates.retain(|cand| *cand < other);
            }
            _ => {}
        }

        candidates.extend(to_add);
        candidates.sort();
        candidates.dedup();
        ii += 1;
        println!( "{ii}: [{}]",candidates.len());
        
        
    }
}

fn silver(path:&PathBuf){
    let instructions = parse_instructions(path);


    let mut acc = Accumulator {val: 464};
    for instruction in instructions {
        print!("{:?} {}", instruction, acc.val);
        acc.process_instruction(instruction);
        print!(" => {} \n", acc.val)
    }
    println!("{}",acc.val)
}   

fn gold(path:&PathBuf){
    let mut instructions = parse_instructions(path);
    reverse_engineer(&mut instructions, 2026);
}

fn main() {

    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path  = Path::new(file!()).parent().unwrap().join(filename);
    println!("{:?}", path);
    silver(&path);
    gold(&path);
}
