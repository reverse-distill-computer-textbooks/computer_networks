// Distance calculation on small synthetic directed graphs.
use std::{cmp::Reverse, collections::BinaryHeap};

type Graph = Vec<Vec<(usize, u32)>>;

fn distances(g: &Graph, src: usize) -> Vec<Option<u32>> {
    let mut best = vec![None; g.len()];
    best[src] = Some(0);
    let mut queue = BinaryHeap::from([Reverse((0, src))]);
    while let Some(Reverse((d, u))) = queue.pop() {
        if best[u] != Some(d) {
            continue;
        }
        for &(v, w) in &g[u] {
            let alt = d + w;
            if best[v].map_or(true, |old| alt < old) {
                best[v] = Some(alt);
                queue.push(Reverse((alt, v)));
            }
        }
    }
    best
}

fn oracle(g: &Graph, src: usize) -> Vec<Option<u32>> {
    fn visit(g: &Graph, u: usize, seen: u32, d: u32, best: &mut [Option<u32>]) {
        if best[u].map_or(true, |old| d < old) {
            best[u] = Some(d);
        }
        for &(v, w) in &g[u] {
            if seen & (1 << v) == 0 {
                visit(g, v, seen | (1 << v), d + w, best);
            }
        }
    }
    let mut best = vec![None; g.len()];
    visit(g, src, 1 << src, 0, &mut best);
    best
}

fn main() {
    let mut cases = 0;
    for bits in 0..4_u32.pow(6) {
        let mut g = vec![vec![]; 3];
        let mut code = bits;
        for (u, edges) in g.iter_mut().enumerate() {
            for v in 0..3 {
                if u != v {
                    let w = code % 4;
                    code /= 4;
                    if w > 0 {
                        edges.push((v, w - 1));
                    }
                }
            }
        }
        for src in 0..3 {
            assert_eq!(distances(&g, src), oracle(&g, src));
            cases += 1;
        }
    }
    let example = distances(&vec![vec![(1, 5), (2, 1)], vec![], vec![(1, 2)], vec![]], 0);
    assert_eq!(example, vec![Some(0), Some(3), Some(1), None]);
    println!("graph_source_cases={cases} example=0,3,1,unreachable");
}
