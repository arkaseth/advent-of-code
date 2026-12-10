use std::io::{Read};
use std::collections::{HashMap, HashSet, VecDeque};

fn bfs(start: u32, graph: &HashMap<u32, HashSet<u32>>) -> HashMap<u32, usize> {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();

    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(curr) = queue.pop_front() {
        let next_dist = dist[&curr] + 1;

        if let Some(neighbors) = graph.get(&curr) {
            for &neighbor in neighbors {
                if !dist.contains_key(&neighbor) {
                    dist.insert(neighbor, next_dist);
                    queue.push_back(neighbor);
                }
            }
        }
    }

    return dist;
}

fn main() -> Result<(), std::io::Error> {
    let mut input = String::new();

    std::io::stdin().read_to_string(&mut input)?;

    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input.lines() {
        let (main, conns) = line.split_once("-").unwrap();

        let main_u = main.parse::<u32>().unwrap();

        let conns_vec: Vec<u32> = conns
            .split(',')
            .map(|conn| conn.parse::<u32>().unwrap())
            .collect();

        for conn in conns_vec {
            graph.entry(main_u).or_default().insert(conn);

            graph.entry(conn).or_default().insert(main_u);
        }    
    }
    
    let mut edges: Vec<u32> = Vec::new();

    for (node, conns) in &graph {
        let deg = conns.len();

        if deg == 2 {
            edges.push(*node);
        }
    }

    let mut distances = Vec::new();

    for edge in edges {
        distances.push(bfs(edge, &graph));
    }

    for node in graph.keys() {
        let dist1 = distances[0].get(&node).unwrap();
        let dist2 = distances[1].get(&node).unwrap();
        let dist3 = distances[2].get(&node).unwrap();
        let dist4 = distances[3].get(&node).unwrap();

        if dist1 == dist2 && dist2 == dist3 && dist3 == dist4 {
            println!("{node}");
            break;
        }
    }

    Ok(())
}