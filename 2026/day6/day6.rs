use aoc::read_lines;
use std::collections::{HashMap, VecDeque};
use std::path::Path;

const MAX_ITER: usize = 10_000;

type Point = [i32; 2];

// The main idea with whole day is to map every point based on two corner points
// In silver we find a point that is equally close to both corners
// In gold the logic is that we map the coordinates for each point by analytically solving the coordinates based on the two corner points
// transformer then finds the correct transformation for the grid

#[derive(Debug)]
struct Graph {
    adj: HashMap<usize, Vec<usize>>,
    corner_dists: [HashMap<usize, i32>; 2],
    side_len: i32,
}

impl Graph {
    fn from_file(path: &Path) -> Self {
        let mut graph = Self {
            adj: HashMap::new(),
            corner_dists: [HashMap::new(), HashMap::new()],
            side_len: 0,
        };

        for line in read_lines(&path.to_path_buf()) {
            if let Some((from, tos)) = line.split_once('-') {
                let from: usize = from.parse().unwrap();
                for to in tos.split(',') {
                    graph.add_edge(from, to.parse().unwrap());
                }
            }
        }

        graph
    }

    fn add_edge(&mut self, from: usize, to: usize) {
        self.adj.entry(from).or_default().push(to);
        self.adj.entry(to).or_default().push(from);
    }

    fn map_two_corners(&mut self) {
        // Here we find one corner by finding nodes with only two links
        // Then continue the border (3 links per node) until we hit second corner
        let first_corner = self
            .adj
            .iter()
            .find(|(_, neighbors)| neighbors.len() == 2)
            .map(|(&node, _)| node)
            .expect("graph must have at least one corner node");

        let mut prev = first_corner;
        let mut node = first_corner;

        for step in 0..MAX_ITER {
            let (next_node, next_degree) = self.adj[&node]
                .iter()
                .filter(|&&v| v != prev)
                .map(|&v| (v, self.adj[&v].len()))
                .filter(|&(_, degree)| degree <= 3)
                .min_by_key(|&(_, degree)| degree)
                .expect("boundary walk should reach a second corner");

            if next_degree == 2 {
                self.side_len = step as i32 + 1;
                self.corner_dists = [
                    self.bfs_distances(first_corner),
                    self.bfs_distances(next_node),
                ];
                break;
            }

            prev = node;
            node = next_node;
        }
    }

    fn bfs_distances(&self, start: usize) -> HashMap<usize, i32> {
        let mut dists = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);

        while let Some(node) = queue.pop_front() {
            let dist = dists[&node];
            if let Some(neighbors) = self.adj.get(&node) {
                for &next in neighbors {
                    if let std::collections::hash_map::Entry::Vacant(e) = dists.entry(next) {
                        e.insert(dist + 1);
                        queue.push_back(next);
                    }
                }
            }
        }

        dists
    }

    fn find_center(&self) -> Option<usize> {
        self.adj.keys().copied().find(|&node| {
            self.corner_dists[0].get(&node) == Some(&self.side_len)
                && self.corner_dists[1].get(&node) == Some(&self.side_len)
        })
    }

    fn find_position(&self, node: usize) -> Option<Point> {
        // AI could never produce math slop like this.
        // System of equations. Assume the corners are in points (-N, N) (top left) and (N, N) (top right)
        // |x + N| + |N - y| = d1 (top left)
        // |N - x| + |N - y| = d2 (top right)
        // solving by x and y gives as the following (we know that x/y <= N so we can get rid of the abs)

        let d1 = *self.corner_dists[0].get(&node)?;
        let d2 = *self.corner_dists[1].get(&node)?;
        let x = (d1 - d2) / 2;
        let y = (2 * self.side_len - d1 - d2) / 2;
        Some([x, y])
    }
}

#[derive(Debug, Default)]
struct Transformer {
    flip_horizontal: bool,
    flip_vertical: bool,
    rotation: u8, // rotation * 90 deg clockwise
    offset: Point,
}

impl Transformer {
    fn fit(&mut self, coords: &[Point], reference: &[Point]) {
        // Brute force slop over linear algebra anyday, Just test every transformation until one lands
        for flip_horizontal in [false, true] {
            self.flip_horizontal = flip_horizontal;
            for flip_vertical in [false, true] {
                self.flip_vertical = flip_vertical;
                for rotation in 0..4 {
                    self.rotation = rotation;
                    if self.fit_offset(coords, reference) {
                        return;
                    }
                }
            }
        }
    }

    fn apply_point(&self, mut point: Point, with_offset: bool) -> Point {
        if self.flip_horizontal {
            point[0] = -point[0];
        }
        if self.flip_vertical {
            point[1] = -point[1];
        }
        point = match self.rotation {
            1 => [-point[1], point[0]],
            2 => [-point[0], -point[1]],
            3 => [point[1], -point[0]],
            _ => point,
        };
        if with_offset {
            [point[0] + self.offset[0], point[1] + self.offset[1]]
        } else {
            point
        }
    }

    fn transform(&self, coords: &[Point], with_offset: bool) -> Vec<Point> {
        coords
            .iter()
            .map(|&p| self.apply_point(p, with_offset))
            .collect()
    }

    fn fit_offset(&mut self, coords: &[Point], reference: &[Point]) -> bool {
        let first = self.apply_point(coords[0], false);
        self.offset = [reference[0][0] - first[0], reference[0][1] - first[1]];
        self.transform(coords, true) == reference
    }
}

fn silver(path: &Path) {
    let mut graph = Graph::from_file(path);
    graph.map_two_corners();
    let output = graph.find_center().expect("grid must have a center node");
    println!("{output}");
}

fn gold(path: &Path) {
    let mut graph = Graph::from_file(path);
    graph.map_two_corners();

    let coords: Vec<Point> = [1, 2, 3]
        .iter()
        .map(|&node| graph.find_position(node).unwrap())
        .collect();

    let mut trans = Transformer::default();
    let reference = [[47, 30], [29, 59], [56, 35]];
    trans.fit(&coords, &reference);

    if let Some(pos) = graph.find_position(2026) {
        let result = trans.transform(&[pos], true);
        println!("{:?}", result[0]);
    }
}

fn main() {
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path = Path::new(file!()).parent().unwrap().join(filename);
    silver(&path);
    gold(&path);
}
