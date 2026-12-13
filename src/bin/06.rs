advent_of_code::solution!(6);
use std::collections::{HashMap, HashSet};

/*
Idea:
- build the graph
- assuming full grid, corners are connected by only 2 and edge nodes by only 3
- build all edges, then can fill out the rest of the grid row-by-row
*/

fn parse_input(input: &str) -> Vec<(u64, Vec<u64>)> {
    let mut out = Vec::new();
    for line in input.lines() {
        let (node, connections) = line.split_once("-").unwrap();
        let conn_vec = connections.split(",").map(|s| s.parse::<u64>().unwrap()).collect::<Vec<u64>>();
        out.push((node.parse::<u64>().unwrap(), conn_vec));
    }
    out
}

fn enrich_connections(connections: Vec<(u64, Vec<u64>)>) -> HashMap<u64, HashSet<u64>> {
    let mut graph: HashMap<u64, HashSet<u64>> = HashMap::new();
    for (node, conns) in connections {
        graph.entry(node).or_default();
        for conn in conns {
            graph.entry(node).or_default().insert(conn);
            graph.entry(conn).or_default().insert(node);
        }
    }
    graph
}

fn build_graph() {
    /*
        1. place first corner
        2. start top edge by picking the first connection of the placed corner
            2a. place the top edge node
            2b. remove the top edge node from corner conns
            2c. remove the corner from edge conns
        3. place next edge (the only remaining non-internal node), repeat a-c from above
        4. after first row is done (i.e, the second corner is placed), start from the corner again.
           the corner only has one connection remaining, so it must go below. remove again connections.
        5. continuing on, each edge only has one connection remaining, so placing is easy.
        6. update the connections of each node on the row just built; after update,
           each should only have one remaining connection.
        7. if, after the update, all connections are empty, we've reached bottom row, so can quit.
    */
    todo!()
}

pub fn part_one(input: &str) -> Option<u64> {
    let connections = parse_input(input);
    println!("{:?}", connections);
    let graph = enrich_connections(connections);
    println!("{:?}", graph);
    let connection_count: HashMap<u64, usize> = graph
        .iter()
        .map(|(&k, v)| (k, v.len()))
        .collect();
    println!("{:?}", connection_count);
    let corners: Vec<u64> = connection_count.iter().filter_map(|(&node, connections)| (*connections == 2).then_some(node)).collect();
    let edges: Vec<u64> = connection_count.iter().filter_map(|(&node, connections)| (*connections == 3).then_some(node)).collect();
    println!("Corners: {:?}", corners);
    println!("Edges: {:?}", edges);
    Some(0)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
