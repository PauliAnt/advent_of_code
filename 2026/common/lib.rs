use std::{collections::VecDeque, path::PathBuf};

pub fn read_lines(path: &PathBuf) -> Vec<String> {
    std::fs::read_to_string(path).unwrap().lines().map(String::from).collect()
}

pub fn parse_nums(line: &str) -> Vec<usize> {
    let nums: Vec<usize> = line.split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    nums
}

pub fn parse_grid(line: &String, mapping: &[u8]) -> Vec<usize>{
    
    let chars: Vec<usize> = line
    .as_bytes()
    .iter()
    .map(|v| mapping.iter().position(|k| k == v))
    .collect::<Option<Vec<usize>>>()
    .unwrap();
    
    chars
}


#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl Grid {
    pub fn new(width: usize, height: usize, fill: u8) -> Self {
        Self {
            width,
            height,
            data: vec![fill; width * height],
        }
    }

    pub fn from_input(path: &PathBuf, mapping: &[u8]) -> Self {
        let lines = read_lines(path);
        let height = lines.len();
        let width = lines.first().map_or(0, String::len);
        let data = lines
            .iter()
            .flat_map(|line| parse_grid(line, mapping))
            .map(|idx| idx as u8)
            .collect();

        Self { width, height, data }
    }

    pub fn get(&self, x: isize, y: isize) -> Option<u8> {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            Some(self.data[y as usize * self.width + x as usize])
        } else {
            None
        }
    }
    
    pub fn set(&mut self, x: isize, y: isize, val: u8) -> bool {
        if let Some(cell) = self.get_mut(x, y) {
            *cell = val;
            true
        } else {
            false
        }
    }

    pub fn plot(&self, mapping: &[u8]) {
        for y in 0..self.height {
            let row: String = (0..self.width)
                .map(|x| {
                    let idx = self.data[y * self.width + x] as usize;
                    mapping.get(idx).copied().unwrap_or(b'?') as char
                })
                .collect();
            println!("{row}");
        }
        println!();
    }
    pub fn get_mut(&mut self, x: isize, y: isize) -> Option<&mut u8> {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            Some(&mut self.data[y as usize * self.width + x as usize])
        } else {
            None
        }
    }

    pub fn iter_coords(&self) -> impl Iterator<Item = ((usize, usize), u8)> + '_ {
        self.data.iter().enumerate().map(|(i, &val)| {
            let x = i % self.width;
            let y = i / self.width;
            ((x, y), val)
        })
    }

    pub fn find(&self, target: u8) -> Option<(usize, usize)> {
        self.data
            .iter()
            .position(|&b| b == target)
            .map(|i| (i % self.width, i / self.width))
    }
}