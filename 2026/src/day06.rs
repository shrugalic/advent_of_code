use crate::vec_2d::Vec2D;
use itertools::Itertools;
use std::collections::{HashMap, HashSet};

const INPUT: &str = include_str!("../input/day06.txt");

pub fn part1() -> usize {
    solve_part1(INPUT)
}

type NodeId = usize;

const ANCHORS: [Vec2D; 3] = [
    Vec2D { x: 47, y: 30 },
    Vec2D { x: 29, y: 59 },
    Vec2D { x: 56, y: 35 },
];

const WANTED: NodeId = 2026;

pub fn part2() -> Vec2D {
    solve_part2(INPUT, ANCHORS, WANTED)
}

fn solve_part1(input: &str) -> NodeId {
    let neighbors_by_node = parse(input);
    let nodes: HashSet<_> = neighbors_by_node.keys().collect();
    let corners: Vec<_> = nodes
        .iter()
        .filter(|&&node| neighbors_by_node[node].len() == 2)
        .cloned()
        .collect();
    let mut visited = HashSet::new();
    let mut frontier: HashSet<_> = HashSet::from_iter(corners);

    while nodes.difference(&visited).count() > 1 {
        frontier.iter().for_each(|node| {
            visited.insert(*node);
        });
        frontier = frontier
            .iter()
            .flat_map(|&current| {
                neighbors_by_node[current]
                    .iter()
                    .filter(|&node| !visited.contains(node))
            })
            .collect();
    }

    **frontier.iter().next().unwrap()
}

#[derive(Debug, Clone, PartialEq)]
struct Node {
    id: NodeId,
    pos: Vec2D,
}

impl Node {
    fn new(id: NodeId, pos: Vec2D) -> Node {
        Node { id: id, pos }
    }
}

fn solve_part2(input: &str, target_anchors: [Vec2D; 3], wanted: NodeId) -> Vec2D {
    let neighbors_by_node = parse(input);
    let corners: Vec<_> = neighbors_by_node
        .iter()
        .filter_map(|(id, neighbors)| (neighbors.len() == 2).then_some(id))
        .collect();

    let mut source_coords_by_id: HashMap<NodeId, Vec2D> = HashMap::new();

    // Let the first corner be the top left at the origin (arbitrary choice)
    let top_left = Node::new(*corners[0], Vec2D::new(0, 0));
    source_coords_by_id.insert(top_left.id, top_left.pos);

    // Let the first neighbor be in x-direction, the second one in y-direction (arbitrary choice)
    let neighbors = neighbors_of(&top_left, &neighbors_by_node, &source_coords_by_id);
    let mut iter = neighbors.into_iter();
    let bottom_left = Node::new(iter.next().unwrap(), top_left.pos.below_neighbor());
    let top_right = Node::new(iter.next().unwrap(), top_left.pos.right_neighbor());

    // Visit the rest of the square in a frontier that moves from the top left to the bottom right,
    // setting each node's position along the way
    let mut frontier: Vec<Node> = vec![bottom_left, top_right];
    frontier.iter().for_each(|node| {
        source_coords_by_id.insert(node.id, node.pos);
    });

    while !frontier.is_empty() {
        frontier = next_frontier(frontier, &neighbors_by_node, &source_coords_by_id);
        frontier.iter().for_each(|node| {
            source_coords_by_id.insert(node.id, node.pos);
        });
    }

    wanted_target_coordinates(source_coords_by_id, target_anchors, wanted)
}

fn neighbors_of(
    node: &Node,
    neighbors_by_node: &HashMap<NodeId, Vec<NodeId>>,
    visited: &HashMap<NodeId, Vec2D>,
) -> HashSet<NodeId> {
    neighbors_by_node[&node.id]
        .iter()
        .filter(|&id| !visited.contains_key(id))
        .cloned()
        .collect()
}

fn next_frontier(
    frontier: Vec<Node>,
    neighbors_by_node: &HashMap<NodeId, Vec<NodeId>>,
    visited: &HashMap<NodeId, Vec2D>,
) -> Vec<Node> {
    let mut next_frontier = Vec::new();

    for (bottom_left, top_right) in frontier.iter().tuple_windows() {
        // Their common neighbor must be the bottom right
        let bottom_left_neighbors = neighbors_of(bottom_left, neighbors_by_node, visited);
        let top_right_neighbors = neighbors_of(top_right, neighbors_by_node, visited);
        assert!(top_right_neighbors.len() <= 2 && bottom_left_neighbors.len() <= 2);

        let bottom_right_id = common_neighbor_of(&top_right_neighbors, &bottom_left_neighbors);

        let bottom_right = Node::new(bottom_right_id, bottom_left.pos.right_neighbor());
        assert_eq!(bottom_right.pos, top_right.pos.below_neighbor());

        if let Some(next_bottom_left_id) = other_of(&bottom_left_neighbors, &bottom_right) {
            let next_bottom_left = Node::new(next_bottom_left_id, bottom_left.pos.below_neighbor());
            if !next_frontier.contains(&next_bottom_left) {
                next_frontier.push(next_bottom_left);
            }
        }

        if !next_frontier.contains(&bottom_right) {
            next_frontier.push(bottom_right.clone());
        }

        if let Some(next_top_right_id) = other_of(&top_right_neighbors, &bottom_right) {
            let next_top_right = Node::new(next_top_right_id, top_right.pos.right_neighbor());
            next_frontier.push(next_top_right);
        }
    }

    next_frontier
}

fn other_of(set: &HashSet<NodeId>, excluded: &Node) -> Option<NodeId> {
    set.iter().find(|&&id| id != excluded.id).cloned()
}

fn common_neighbor_of(top_rights: &HashSet<NodeId>, bottom_lefts: &HashSet<NodeId>) -> NodeId {
    top_rights
        .intersection(bottom_lefts)
        .next()
        .cloned()
        .unwrap()
}

fn wanted_target_coordinates(
    mut source_coords_by_id: HashMap<NodeId, Vec2D>,
    target_anchors: [Vec2D; 3],
    wanted: NodeId,
) -> Vec2D {
    let target_1 = target_anchors[0];
    let target_2 = target_anchors[1];
    let target_1_to_2 = target_2 - target_1;

    let mut source_1 = source_coords_by_id[&1];
    let mut source_2 = source_coords_by_id[&2];
    let mut source_1_to_2 = source_2 - source_1;

    let mut turn_count = count_turns(source_1_to_2, target_1_to_2);

    // Flip
    if turn_count.is_none() {
        // It went full circle without a match, so it needs to be flipped
        source_coords_by_id.iter_mut().for_each(|(_, coord)| {
            coord.switch();
        });
        source_1 = source_coords_by_id[&1];
        source_2 = source_coords_by_id[&2];
        source_1_to_2 = source_2 - source_1;
        turn_count = count_turns(source_1_to_2, target_1_to_2);
    }

    // Rotate
    let turn_count = turn_count.unwrap();
    source_coords_by_id.iter_mut().for_each(|(_, coord)| {
        (0..turn_count).for_each(|_| {
            coord.turn_left();
        });
    });

    source_1 = source_coords_by_id[&1];
    let translate_by = target_1 - source_1;

    let wanted_source_coord = source_coords_by_id[&wanted];

    wanted_source_coord + translate_by
}

/// Returns the number of 90 degree turns needed to turn `source` into `target`, or `None` if it's not possible.
fn count_turns(source: Vec2D, target: Vec2D) -> Option<usize> {
    let mut turned = source;
    let mut turns = 0;
    while turned != target && turns < 4 {
        turned = turned.turned_left();
        turns += 1;
    }
    if turns == 4 { None } else { Some(turns) }
}

fn parse(input: &str) -> HashMap<NodeId, Vec<NodeId>> {
    let mut neighbors_by_node: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
    for line in input.trim().lines() {
        let (l, r) = line.split_once('-').unwrap();
        let l: usize = l.parse().unwrap();
        for r in r.split(',') {
            let r: usize = r.parse().unwrap();
            neighbors_by_node.entry(l).or_default().push(r);
            // Add the other direction also, to complete each list of neighbors
            neighbors_by_node.entry(r).or_default().push(l);
        }
    }
    neighbors_by_node
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    const EXAMPLE_ANCHORS: [Vec2D; 3] = [
        Vec2D { x: 11, y: 20 },
        Vec2D { x: 10, y: 22 },
        Vec2D { x: 12, y: 20 },
    ];

    const EXAMPLE_WANTED: usize = 7;

    #[test]
    fn test_part1_example() {
        assert_eq!(6, solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(1252, solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(
            Vec2D::new(12, 22),
            solve_part2(EXAMPLE, EXAMPLE_ANCHORS, EXAMPLE_WANTED)
        );
    }

    #[test]
    fn test_wanted_coordinates_in_translated_coordinate_system() {
        let virtual_coordinates_by_node: HashMap<usize, Vec2D> = [
            (4, Vec2D::new(0, 0)),
            (9, Vec2D::new(1, 0)),
            (2, Vec2D::new(2, 0)),
            (1, Vec2D::new(0, 1)),
            (6, Vec2D::new(1, 1)),
            (5, Vec2D::new(2, 1)),
            (3, Vec2D::new(0, 2)),
            (8, Vec2D::new(1, 2)),
            (7, Vec2D::new(2, 2)),
        ]
        .into_iter()
        .collect();

        assert_eq!(
            Vec2D::new(12, 22),
            wanted_target_coordinates(virtual_coordinates_by_node, EXAMPLE_ANCHORS, EXAMPLE_WANTED)
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(Vec2D::new(42, 40), solve_part2(INPUT, ANCHORS, WANTED));
    }
}
