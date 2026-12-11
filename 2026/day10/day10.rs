use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    path::Path,
    time::Instant,
};

const DIRS: [Point; 4] = [
    (1, 0),  // Right
    (0, -1), // Up
    (-1, 0), // Left
    (0, 1),  // Down
];

type Point = (isize, isize);
type Region = Vec<Grid>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Open,
    Wall,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub data: Vec<Tile>,
}

impl Grid {
    pub fn new(width: usize, height: usize, fill: Tile) -> Self {
        Self {
            width,
            height,
            data: vec![fill; width * height],
        }
    }

    pub fn get(&self, (x, y): Point) -> Option<Tile> {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            Some(self.data[y as usize * self.width + x as usize])
        } else {
            None
        }
    }

    pub fn set(&mut self, (x, y): Point, val: Tile) -> bool {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.data[y as usize * self.width + x as usize] = val;
            true
        } else {
            false
        }
    }

    pub fn goal(&self) -> Point {
        (self.width as isize - 1, self.height as isize - 1)
    }

    pub fn is_open(&self, pos: Point) -> bool {
        self.get(pos) == Some(Tile::Open)
    }

    pub fn neighbors(&self, (x, y): Point) -> impl Iterator<Item = Point> + '_ {
        DIRS.into_iter()
            .map(move |(dx, dy)| (x + dx, y + dy))
            .filter(|&next| self.is_open(next))
    }

    pub fn slice_columns(&self, col_range: std::ops::Range<usize>) -> Grid {
        let new_width = col_range.len();
        let mut sub_grid = Grid::new(new_width, self.height, Tile::Open);

        for (new_x, old_x) in col_range.enumerate() {
            for y in 0..self.height {
                let tile = self.get((old_x as isize, y as isize)).unwrap();
                sub_grid.set((new_x as isize, y as isize), tile);
            }
        }
        sub_grid
    }
}

fn parse_regions(path: &Path) -> Vec<Region> {
    std::fs::read_to_string(path)
        .expect("Failed to read input file")
        .split("\n\n")
        .map(parse_single_region)
        .collect()
}

fn parse_single_region(block: &str) -> Region {
    let lines: Vec<&str> = block.lines().collect();
    // Skip top and bottom border lines
    let inner_lines = &lines[1..lines.len() - 1];

    let height = inner_lines.len();
    let width = inner_lines.first().map_or(0, |l| l.len());
    let mut full_grid = Grid::new(width, height, Tile::Open);

    for (y, line) in inner_lines.iter().enumerate() {
        for (x, byte) in line.bytes().enumerate() {
            let tile = if byte == b'#' { Tile::Wall } else { Tile::Open };
            full_grid.set((x as isize, y as isize), tile);
        }
    }

    // Find column indices that act as solid vertical dividers
    let dividers: Vec<usize> = (0..full_grid.width)
        .filter(|&x| (0..full_grid.height).all(|y| full_grid.get((x as isize, y as isize)) == Some(Tile::Wall)))
        .collect();

    dividers
        .windows(2)
        .map(|w| full_grid.slice_columns((w[0] + 1)..w[1]))
        .collect()
}

fn solve_grid_bfs(grid: &Grid) -> u32 {
    let start = (0, 0);
    let goal = grid.goal();

    let mut queue = VecDeque::from([(start, 0)]);
    let mut visited = HashSet::from([start]);

    while let Some((pos, dist)) = queue.pop_front() {
        if pos == goal {
            return dist;
        }

        for next_pos in grid.neighbors(pos) {
            if visited.insert(next_pos) {
                if next_pos == goal {
                    return dist + 1;
                }
                queue.push_back((next_pos, dist + 1));
            }
        }
    }

    panic!("Could not find the goal");
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct State {
    f_score: u32,
    g_score: u32,
    positions: Vec<Point>,
}

fn heuristic(positions: &[Point], region: &Region) -> u32 {
    positions
        .iter()
        .zip(region)
        .map(|(&(x, y), grid)| {
            let (gx, gy) = grid.goal();
            ((gx - x) + (gy - y)) as u32
        })
        .max()
        .unwrap_or(0)
}

fn solve_region_a_star(region: &Region) -> u32 {
    let start = vec![(0, 0); region.len()];
    let mut queue = BinaryHeap::new();
    let mut best_g: HashMap<Vec<Point>, u32> = HashMap::new();

    best_g.insert(start.clone(), 0);
    queue.push(Reverse(State {
        f_score: heuristic(&start, region),
        g_score: 0,
        positions: start,
    }));

    while let Some(Reverse(State { g_score, positions, .. })) = queue.pop() {
        // Skip outdated entries in the priority queue
        if g_score > best_g[&positions] {
            continue;
        }

        if positions.iter().zip(region).all(|(&pos, grid)| pos == grid.goal()) {
            return g_score;
        }

        for (dx, dy) in DIRS {
            let next_positions: Vec<Point> = positions
                .iter()
                .zip(region)
                .map(|(&(x, y), grid)| {
                    let candidate = (x + dx, y + dy);
                    if grid.is_open(candidate) { candidate } else { (x, y) }
                })
                .collect();

            let next_g = g_score + 1;
            let is_better = best_g
                .get(&next_positions)
                .map_or(true, |&prev_g| next_g < prev_g);

            if is_better {
                best_g.insert(next_positions.clone(), next_g);
                let f_score = next_g + heuristic(&next_positions, region);
                queue.push(Reverse(State {
                    f_score,
                    g_score: next_g,
                    positions: next_positions,
                }));
            }
        }
    }

    panic!("Could not find the goal");
}

fn silver(path: &Path) {
    let product: u64 = parse_regions(path)
        .iter()
        .map(|region| region.iter().map(solve_grid_bfs).sum::<u32>() as u64)
        .product();

    println!("Silver: {product}");
}

fn gold(path: &Path) {
    let regions = parse_regions(path);
    let start = Instant::now();

    let region_scores: Vec<u64> = regions
        .iter()
        .map(|region| solve_region_a_star(region) as u64)
        .collect();

    let product: u64 = region_scores.iter().product();
    println!("A* elapsed: {:?}", start.elapsed());
    println!("Gold: {:?} -> {}", region_scores, product);
}

fn main() {
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path = Path::new(file!()).parent().unwrap().join(filename);

    println!("Running on: {:?}", path);
    silver(&path);
    gold(&path);
}