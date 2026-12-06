use crate::vec_2d::Vec2D;
use itertools::{Itertools, iproduct};
use std::collections::{HashMap, HashSet};
use std::mem;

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
    // Walking inwards from all corners at once, the center is the last node reached
    let mut layers = layers_from(corners(&neighbors_by_node), &neighbors_by_node);
    layers.pop().unwrap().into_iter().exactly_one().unwrap()
}

fn solve_part2(input: &str, target_anchors: [Vec2D; 3], wanted: NodeId) -> Vec2D {
    let neighbors_by_node = parse(input);
    let source_coords_by_id = grid_coordinates(&neighbors_by_node);
    // Nodes 1, 2 and 3 sit at the anchors. Try all 4 rotations, mirrored or not,
    // and take the one that maps every anchor node onto its target
    iproduct!([false, true], 0..4)
        .find_map(|(mirrored, turns)| {
            let oriented = |id: NodeId| orient(source_coords_by_id[&id], mirrored, turns);
            let offset = target_anchors[0] - oriented(1);
            (1..=3)
                .zip(target_anchors)
                .all(|(id, target)| oriented(id) + offset == target)
                .then(|| oriented(wanted) + offset)
        })
        .unwrap()
}

/// Positions in an arbitrarily oriented grid, with one corner at the origin
fn grid_coordinates(neighbors_by_node: &HashMap<NodeId, Vec<NodeId>>) -> HashMap<NodeId, Vec2D> {
    let corners: Vec<_> = corners(neighbors_by_node).collect();
    let distance_from_origin = distances_from(corners[0], neighbors_by_node);
    // The closest other corner lies on the same side of the square, its distance is the side length
    let side_len = corners[1..]
        .iter()
        .map(|corner| distance_from_origin[corner])
        .min()
        .unwrap();
    // This returns one of the two closest corners arbitrarily. We declare it to be the x-axis
    let end_of_x_axis = *corners
        .iter()
        .find(|&corner| distance_from_origin[corner] == side_len)
        .unwrap();
    let distance_from_end_of_x_axis = distances_from(end_of_x_axis, neighbors_by_node);
    neighbors_by_node
        .keys()
        .map(|id| {
            // A node at (x, y) is a = x + y steps from the origin (0, 0) and b = x + y - side_len steps from (side_len, 0).
            let (a, b, side) = (
                distance_from_origin[id] as isize,
                distance_from_end_of_x_axis[id] as isize,
                side_len as isize,
            );
            let pos = Vec2D {
                x: (a - b + side) / 2,
                y: (a + b - side) / 2,
            };
            (*id, pos)
        })
        .collect()
}

fn corners(neighbors_by_node: &HashMap<NodeId, Vec<NodeId>>) -> impl Iterator<Item = NodeId> {
    neighbors_by_node
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
}

fn distances_from(
    start: NodeId,
    neighbors_by_node: &HashMap<NodeId, Vec<NodeId>>,
) -> HashMap<NodeId, usize> {
    layers_from([start], neighbors_by_node)
        .into_iter()
        .enumerate()
        .flat_map(|(distance, nodes_in_layer)| {
            nodes_in_layer.into_iter().map(move |id| (id, distance))
        })
        .collect()
}

/// Breadth-first search: layer n holds the nodes n steps away from the nearest start
fn layers_from(
    starts: impl IntoIterator<Item = NodeId>,
    neighbors_by_node: &HashMap<NodeId, Vec<NodeId>>,
) -> Vec<Vec<NodeId>> {
    let mut frontier: Vec<_> = starts.into_iter().collect();
    let mut visited: HashSet<_> = frontier.iter().copied().collect();
    let mut layers = Vec::new();
    while !frontier.is_empty() {
        let next_frontier = frontier
            .iter()
            .flat_map(|id| &neighbors_by_node[id])
            .copied()
            .filter(|&node| visited.insert(node))
            .collect();
        layers.push(mem::replace(&mut frontier, next_frontier));
    }
    layers
}

fn orient(pos: Vec2D, mirrored: bool, turns: usize) -> Vec2D {
    let pos = if mirrored { pos.switched() } else { pos };
    (0..turns).fold(pos, |pos, _| pos.turned_left())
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
    fn test_part2() {
        assert_eq!(Vec2D::new(42, 40), solve_part2(INPUT, ANCHORS, WANTED));
    }
}
