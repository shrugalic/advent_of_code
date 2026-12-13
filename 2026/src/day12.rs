use crate::day12::Side::*;
use crate::tile_grid::TileGrid;
use crate::vec_2d::Vec2D;
use crate::vec_tile_grid::VecTileGrid;
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fmt::{Debug, Display, Formatter};

const INPUT: &str = include_str!("../input/day12.txt");

const NUM_EXPANSIONS: usize = 8;

type RoomId = char;

pub fn part1() -> usize {
    solve_part1(INPUT)
}

fn solve_part1(input: &str) -> usize {
    let schematic = parse(input);

    // Initialize crossing costs for the mundane grid
    let mut crossing_costs_by_room_id: HashMap<RoomId, CrossingCosts> = schematic
        .room_by_name
        .values()
        .map(|room| {
            let crossing_costs = room.crossing_costs_of_mundane_grid();
            (room.name, crossing_costs)
        })
        .collect();

    // Find costs to cross an expanded grid
    for _ in 0..=NUM_EXPANSIONS {
        let mut new_crossing_costs_by_room_id: HashMap<RoomId, CrossingCosts> = HashMap::new();
        for (name, room) in &schematic.room_by_name {
            let crossing_costs =
                schematic.crossing_costs_of_recursive_grid(name, &crossing_costs_by_room_id);
            new_crossing_costs_by_room_id.insert(room.name, crossing_costs);
        }
        crossing_costs_by_room_id = new_crossing_costs_by_room_id;
    }

    crossing_costs_by_room_id[&'T']
        .get(&Crossing {
            entry: Left,
            exit: Right,
        })
        .unwrap()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Empty,
    Wall,
}
impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Empty,
            '#' => Tile::Wall,
            _ => unreachable!(),
        }
    }
}
impl Display for Tile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Tile::Empty => '.',
                Tile::Wall => '#',
            }
        )
    }
}

#[derive(Debug)]
struct Room {
    name: char,
    template: VecTileGrid<char>,
    grid: VecTileGrid<Tile>,
}

#[derive(Debug)]
struct Traveler {
    steps: usize,
    pos: Vec2D,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Ord, Eq, Hash)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    fn to_position(self, side_len: usize) -> Vec2D {
        assert_eq!(side_len % 2, 1);
        let mid = side_len / 2;
        match self {
            Top => Vec2D::new(mid, 0),
            Bottom => Vec2D::new(mid, side_len - 1),
            Left => Vec2D::new(0, mid),
            Right => Vec2D::new(side_len - 1, mid),
        }
    }
    fn opposite(&self) -> Self {
        match self {
            Top => Bottom,
            Bottom => Top,
            Left => Right,
            Right => Left,
        }
    }
    fn to_direction(self) -> Vec2D {
        match self {
            Top => Vec2D::NORTH,
            Bottom => Vec2D::SOUTH,
            Left => Vec2D::WEST,
            Right => Vec2D::EAST,
        }
    }
}

/// Represents the cost to cross a square from one [Side] to another.
/// Look up by cost_by_exit_by_entry[entry_side as usize][exit_side as usize].
#[derive(Default)]
struct CrossingCosts {
    cost_by_exit_by_entry: [[Option<usize>; 4]; 4],
}
impl CrossingCosts {
    fn get(&self, crossing: &Crossing) -> Option<usize> {
        self.cost_by_exit_by_entry[crossing.entry as usize][crossing.exit as usize]
    }
    fn set(&mut self, crossing: &Crossing, cost: usize) {
        self.cost_by_exit_by_entry[crossing.entry as usize][crossing.exit as usize] = Some(cost);
    }
    fn connects_to(&self, from_side: Side) -> bool {
        self.cost_by_exit_by_entry[from_side as usize]
            .iter()
            .any(Option::is_some)
    }
}
impl Display for CrossingCosts {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let desc = Crossing::canonical_possibilities()
            .iter()
            .filter_map(|&crossing| {
                self.get(&crossing)
                    .map(|cost| format!("{crossing}: {cost}"))
            })
            .join("\n");
        write!(
            f,
            "{}",
            if desc.is_empty() {
                "No crossings"
            } else {
                &desc
            }
        )
    }
}
impl Debug for CrossingCosts {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Hash)]
struct Crossing {
    entry: Side,
    exit: Side,
}
impl Crossing {
    fn from(entry: Side, exit: Side) -> Self {
        Crossing { entry, exit }
    }
    fn reversed(&self) -> Crossing {
        Crossing {
            entry: self.exit,
            exit: self.entry,
        }
    }
    /// All possibilities to cross a square, by entering into one side and exiting from another.
    /// Since both directions take the same number of steps, the canonical order assumes entry < exit.
    fn canonical_possibilities() -> Vec<Crossing> {
        let sides = [Top, Bottom, Left, Right];
        let crossings: Vec<_> = sides
            .into_iter()
            .cartesian_product(sides)
            .filter(|(entry, exit)| entry < exit)
            .map(|(entry, exit)| Crossing { entry, exit })
            .collect();

        assert_eq!(crossings.len(), 6);
        crossings
    }
}
impl Debug for Crossing {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}
impl Display for Crossing {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} -> {:?}", self.entry, self.exit)
    }
}

impl Room {
    fn crossing_costs_of_mundane_grid(&self) -> CrossingCosts {
        let mut costs = CrossingCosts::default();
        let side_len = self.grid.width();
        let is_viable = |tile: &Tile| *tile == Tile::Empty;
        for crossing in Crossing::canonical_possibilities() {
            let start = crossing.entry.to_position(side_len);
            let end = crossing.exit.to_position(side_len);
            if let Some(step_count) = count_steps_bfs(&self.grid, start, end, is_viable) {
                costs.set(&crossing, step_count);
                costs.set(&crossing.reversed(), step_count); // both ways cost the same
            }
        }
        costs
    }
}

fn count_steps_bfs<T>(
    grid: &VecTileGrid<T>,
    start: Vec2D,
    end: Vec2D,
    is_viable: fn(&T) -> bool,
) -> Option<usize> {
    let mut visited = vec![vec![false; grid.width()]; grid.height()];
    visited[start.y as usize][start.x as usize] = true;
    let mut queue = VecDeque::from([Traveler {
        steps: 0,
        pos: start,
    }]);

    while let Some(Traveler { steps, pos }) = queue.pop_front() {
        if pos == end {
            return Some(steps);
        }
        for next_pos in pos
            .crosswise_neighbors()
            .filter(|next_pos| grid.tile_at(next_pos).is_some_and(is_viable))
        {
            if !visited[next_pos.y as usize][next_pos.x as usize] {
                visited[next_pos.y as usize][next_pos.x as usize] = true;
                queue.push_back(Traveler {
                    steps: steps + 1,
                    pos: next_pos,
                })
            }
        }
    }
    None // There is no path from start to end
}

impl From<&str> for Room {
    fn from(lines: &str) -> Self {
        let parts: Vec<_> = lines.trim().split("\n\n").collect();
        let name = parts[0].trim().chars().nth(6).unwrap();
        let template = VecTileGrid::from(parts[1]);
        let grid = VecTileGrid::from(parts[2]);

        Self {
            name,
            template,
            grid,
        }
    }
}
impl Display for Room {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Room \"{}\":\n\n{}\n\n{}",
            self.name, self.template, self.grid
        )
    }
}

#[derive(Eq, Hash, PartialEq, Copy, Clone, Ord, PartialOrd)]
struct Node {
    pos: Vec2D,
    side: Side,
}
impl Node {
    fn new(pos: Vec2D, side: Side) -> Self {
        Self { pos, side }
    }
}
impl Display for Node {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{:?}", self.pos, self.side)
    }
}
impl Debug for Node {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

type Edge = (Node, Node);

#[derive(Debug)]
struct Schematic {
    room_by_name: HashMap<char, Room>,
}
impl Schematic {
    fn crossing_costs_of_recursive_grid(
        &self,
        room_name: &char,
        crossing_costs_by_room_id: &HashMap<RoomId, CrossingCosts>,
    ) -> CrossingCosts {
        let (edges, border) = self.build_edges_and_border(room_name, crossing_costs_by_room_id);
        let mut crossing_costs = CrossingCosts::default();
        for start in &border {
            find_shortest_paths_from_start_to_border(&edges, start, &border, &mut crossing_costs);
        }
        crossing_costs
    }

    fn build_edges_and_border(
        &self,
        room_name: &char,
        crossing_costs_by_room_id: &HashMap<RoomId, CrossingCosts>,
    ) -> (HashMap<Edge, usize>, HashSet<Node>) {
        let own_room = &self.room_by_name[room_name];
        let crossing_costs_of = |name: &char| &crossing_costs_by_room_id[name];

        let neighbor_connects_to = |side: Side, neighbor_pos: &Vec2D| -> bool {
            let neighbor_name = own_room.template.tile_at(neighbor_pos).unwrap();
            let neighbor_crossing_costs = crossing_costs_of(neighbor_name);
            neighbor_crossing_costs.connects_to(side)
        };

        let mut edges: HashMap<Edge, usize> = HashMap::new();
        let mut border: HashSet<Node> = HashSet::new();
        let max = own_room.template.width() as isize - 1;

        // Create the graph for the rooms defined by this room's template

        for room_pos in own_room.template.positions(|_| true) {
            let sub_room_name = own_room.template.tile_at(&room_pos).unwrap();
            let crossing_costs = crossing_costs_of(sub_room_name);
            for crossing @ Crossing { entry, exit } in Crossing::canonical_possibilities() {
                if let Some(cost) = crossing_costs.get(&crossing) {
                    // Intra-room edges are defined by the crossing costs
                    edges.insert(
                        (Node::new(room_pos, entry), Node::new(room_pos, exit)),
                        cost,
                    );

                    // Nodes open at the outside border are starts/exits for pathfinding
                    if room_pos.x == 0 && (entry == Left || exit == Left) {
                        border.insert(Node::new(room_pos, Left));
                    }
                    if room_pos.x == max && (entry == Right || exit == Right) {
                        border.insert(Node::new(room_pos, Right));
                    }
                    if room_pos.y == 0 && (entry == Top || exit == Top) {
                        border.insert(Node::new(room_pos, Top));
                    }
                    if room_pos.y == max && (entry == Bottom || exit == Bottom) {
                        border.insert(Node::new(room_pos, Bottom));
                    }

                    // Connect to right/bottom neighbors
                    let mut connect_neighbor = |out: Side| {
                        let dir = out.to_direction();
                        let in_side = out.opposite();
                        if ((out == Right && room_pos.x < max)
                                || (out == Bottom && room_pos.y < max))
                                // checking entry and exit because canonical crossings only cover one direction
                                && (entry == out || exit == out)
                        {
                            let neighbor_pos = room_pos + dir;
                            if neighbor_connects_to(in_side, &neighbor_pos) {
                                let node = Node::new(room_pos, out);
                                let neighbor = Node::new(neighbor_pos, in_side);
                                edges.insert((node, neighbor), 1);
                            }
                        }
                    };
                    connect_neighbor(Right);
                    connect_neighbor(Bottom);
                }
            }
        }
        (edges, border)
    }
}

impl Display for Schematic {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.room_by_name
                .values()
                .map(Room::to_string)
                .join("\n\n\n")
        )
    }
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct State<'a> {
    cost: usize,
    node: &'a Node,
}
impl<'a> State<'a> {
    fn new(cost: usize, node: &'a Node) -> Self {
        Self { cost, node }
    }
}

fn find_shortest_paths_from_start_to_border(
    edges: &HashMap<Edge, usize>,
    start: &Node,
    border: &HashSet<Node>,
    crossing_costs: &mut CrossingCosts,
) {
    let mut visited: HashMap<&Node, usize> = HashMap::from([(start, 0)]);
    let mut queue: BinaryHeap<Reverse<State>> = BinaryHeap::new();
    queue.push(Reverse(State::new(0_usize, start)));

    while let Some(Reverse(curr)) = queue.pop() {
        if curr.cost > visited[&curr.node] {
            continue; // stale entry, a cheaper path to this node was already found
        }
        if border.contains(curr.node) && curr.node != start {
            // Found an exit → save Crossing + cost
            crossing_costs.set(&Crossing::from(start.side, curr.node.side), curr.cost);

            // Just making sure the exit point is also in the middle of the side of the square
            assert_eq!(corner_offset(start), corner_offset(curr.node));

            // Not stopping here, because this path could continue to another border node
        }

        for next in edges.iter().filter_map(|((a, b), cost)| {
            if a == curr.node {
                Some(State::new(curr.cost + cost, b))
            } else if b == curr.node {
                Some(State::new(curr.cost + cost, a))
            } else {
                None
            }
        }) {
            let cost = visited.entry(next.node).or_insert(usize::MAX);
            if next.cost < *cost {
                *cost = next.cost;
                queue.push(Reverse(next));
            }
        }
    }
}

fn corner_offset(node: &Node) -> usize {
    (match node.side {
        Top | Bottom => node.pos.x,
        Left | Right => node.pos.y,
    }) as usize
}

fn parse(input: &str) -> Schematic {
    Schematic {
        room_by_name: input
            .trim()
            .split("\n\n\n")
            .map(Room::from)
            .map(|room| (room.name, room))
            .collect(),
    }
}

/* TODO
1. Dijkstra scans every edge for each popped node (src/day12.rs:449). Each pop goes through the whole
   edge map, so the search is O(V·E). Build an adjacency map once in build_edges_and_border (line 330), e.g.
   HashMap<Node, Vec<(Node, usize)>> with both directions inserted. The loop then becomes for &(next, cost)
   in &adjacency[curr.node].
2. connect_neighbor runs inside the crossing loop (src/day12.rs:376, called at 392–393). It sits inside
   the for crossing @ … loop at line 353, so it inserts the same between-rooms edge once for every
   crossing that touches out. Moving it out of that loop and asking crossing_costs.connects_to(out)
   would mirror the neighbour check at line 341 and drop the comment at line 381. The border block
   at line 361 could move out of the crossing loop the same way.
 */

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    const EXPANDED_EXAMPLE: &str = "\
##.####.####.####.####.##
###.##..####..###..####.#
..#....#....#....#....#..
#.#####..##..###..###.###
##.####.####.####.####.##
##.####.####.####.####.##
#..#####.##..#####.###..#
..#....#....#....#....#..
##..##.#####..##.####..##
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..####..#
..#....#....#....#....#..
#...##...##..####..##...#
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..#####.#
..#....#....#....#....#..
#..###..###..####..##.###
##.####.####.####.####.##
##.####.####.####.####.##
###.####.###..####.###..#
..#....#....#....#....#..
#.####.####..###.####..##
##.####.####.####.####.##
";

    #[test]
    fn test_part1_example() {
        assert_eq!(40 * 53 * 55 * 167, solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(960252079582618, solve_part1(INPUT));
    }

    #[test]
    fn pre_expanded_example_solves() {
        let grid: VecTileGrid<Tile> = VecTileGrid::from(EXPANDED_EXAMPLE);
        let steps = count_steps_bfs(
            &grid,
            Vec2D::new(0, 12),
            Vec2D::new(24, 12),
            |tile: &Tile| *tile == Tile::Empty,
        );
        assert_eq!(Some(40), steps);
    }

    #[test]
    fn example_grids_have_middle_of_sides_open() {
        all_square_grids_only_have_middle_of_sides_open(EXAMPLE);
    }

    #[test]
    fn input_grids_have_middle_of_sides_open() {
        all_square_grids_only_have_middle_of_sides_open(INPUT);
    }

    fn all_square_grids_only_have_middle_of_sides_open(input: &str) {
        let schematic = parse(input);
        for room in schematic.room_by_name.values() {
            let size = room.grid.width();
            assert_eq!(size, room.grid.height());
            assert_eq!(size, room.template.width());
            assert_eq!(size, room.template.height());
            let mid = size / 2;

            for y in 0..size {
                for x in 0..size {
                    let on_border = x == 0 || y == 0 || x == size - 1 || y == size - 1;
                    if on_border {
                        let expected = if x == mid || y == mid {
                            Tile::Empty
                        } else {
                            Tile::Wall
                        };
                        assert_eq!(
                            Some(&expected),
                            room.grid.tile_at(&Vec2D::new(x, y)),
                            "at ({x}, {y})"
                        );
                    }
                }
            }
        }
    }
}
