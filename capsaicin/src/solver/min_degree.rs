//! Minimum-degree ordering on the structure of a symmetric pattern.
//!
//! The basic algorithm of H. M. Markowitz (The elimination form of the
//! inverse and its application to linear programming, J. SIAM 3(2), 1957),
//! applied to network matrices by W. F. Tinney and J. W. Walker (Proc. IEEE
//! 55(11), 1967) and described in T. A. Davis, Direct Methods for Sparse
//! Linear Systems, 2006, chapter 7: repeatedly eliminate a node of least
//! degree in the elimination graph, connecting its neighbours into a clique.
//! The elimination graph is kept explicit; the approximate and multiple
//! variants of AMD are not implemented.
//!
//! For a square pattern the caller passes the structure of `A + Aᵀ`, and
//! applies the resulting permutation symmetrically, so a diagonal stays on
//! the diagonal.

const NONE: usize = usize::MAX;

/// Returns the elimination order of the `n` nodes whose symmetric structure
/// is given in compressed form: node `order[k]` is eliminated at step `k`
/// and takes position `k`.
pub fn minimum_degree(n: usize, ptr: &[u32], idx: &[u32]) -> Vec<u32> {
    let mut adj: Vec<Vec<u32>> = vec![Vec::new(); n];
    for v in 0..n {
        for &w in &idx[ptr[v] as usize..ptr[v + 1] as usize] {
            if w as usize != v {
                adj[v].push(w);
                adj[w as usize].push(v as u32);
            }
        }
    }
    for list in &mut adj {
        list.sort_unstable();
        list.dedup();
    }

    let mut head = vec![NONE; n + 1];
    let mut next = vec![NONE; n];
    let mut prev = vec![NONE; n];
    let mut bucket_of = vec![NONE; n];
    for (v, list) in adj.iter().enumerate() {
        insert(
            &mut head,
            &mut next,
            &mut prev,
            &mut bucket_of,
            v,
            list.len(),
        );
    }

    let mut stamp = vec![0u64; n];
    let mut tick = 0u64;
    let mut order = Vec::with_capacity(n);
    let mut mindeg = 0usize;
    for _ in 0..n {
        mindeg = mindeg.saturating_sub(1);
        while mindeg <= n && head[mindeg] == NONE {
            mindeg += 1;
        }
        let v = head[mindeg];
        remove(&mut head, &mut next, &mut prev, &mut bucket_of, v);
        order.push(v as u32);
        let neighbours = std::mem::take(&mut adj[v]);
        for &u in &neighbours {
            let u = u as usize;
            remove(&mut head, &mut next, &mut prev, &mut bucket_of, u);
            adj[u].retain(|&w| w as usize != v);
            tick += 1;
            for &w in &adj[u] {
                stamp[w as usize] = tick;
            }
            for &w in &neighbours {
                let w = w as usize;
                if w != u && stamp[w] != tick {
                    stamp[w] = tick;
                    adj[u].push(w as u32);
                }
            }
            insert(
                &mut head,
                &mut next,
                &mut prev,
                &mut bucket_of,
                u,
                adj[u].len(),
            );
        }
    }
    order
}

fn insert(
    head: &mut [usize],
    next: &mut [usize],
    prev: &mut [usize],
    bucket_of: &mut [usize],
    v: usize,
    deg: usize,
) {
    let first = head[deg];
    next[v] = first;
    prev[v] = NONE;
    if first != NONE {
        prev[first] = v;
    }
    head[deg] = v;
    bucket_of[v] = deg;
}

fn remove(
    head: &mut [usize],
    next: &mut [usize],
    prev: &mut [usize],
    bucket_of: &mut [usize],
    v: usize,
) {
    let deg = bucket_of[v];
    if deg == NONE {
        return;
    }
    if prev[v] != NONE {
        next[prev[v]] = next[v];
    } else {
        head[deg] = next[v];
    }
    if next[v] != NONE {
        prev[next[v]] = prev[v];
    }
    bucket_of[v] = NONE;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn symmetric_structure(n: usize, pairs: &[(usize, usize)]) -> (Vec<u32>, Vec<u32>) {
        let mut rows: Vec<Vec<u32>> = vec![Vec::new(); n];
        for &(a, b) in pairs {
            rows[a].push(b as u32);
            rows[b].push(a as u32);
        }
        let mut ptr = vec![0u32];
        let mut idx = Vec::new();
        for r in rows {
            idx.extend(r);
            ptr.push(idx.len() as u32);
        }
        (ptr, idx)
    }

    fn fill_of(n: usize, pairs: &[(usize, usize)], order: &[u32]) -> usize {
        let mut adj: Vec<std::collections::HashSet<usize>> = vec![Default::default(); n];
        for &(a, b) in pairs {
            adj[a].insert(b);
            adj[b].insert(a);
        }
        let mut alive = vec![true; n];
        let mut fill = 0;
        for &o in order {
            let v = o as usize;
            alive[v] = false;
            let nbrs: Vec<usize> = adj[v].iter().copied().filter(|&w| alive[w]).collect();
            for (i, &a) in nbrs.iter().enumerate() {
                for &b in &nbrs[i + 1..] {
                    if !adj[a].contains(&b) {
                        adj[a].insert(b);
                        adj[b].insert(a);
                        fill += 1;
                    }
                }
            }
        }
        fill
    }

    #[test]
    fn order_is_a_permutation() {
        let (ptr, idx) = symmetric_structure(6, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)]);
        let order = minimum_degree(6, &ptr, &idx);
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..6).collect::<Vec<u32>>());
    }

    #[test]
    fn less_fill_than_natural_order_on_a_grid() {
        let side = 9;
        let n = side * side;
        let mut pairs = Vec::new();
        for r in 0..side {
            for c in 0..side {
                let v = r * side + c;
                if c + 1 < side {
                    pairs.push((v, v + 1));
                }
                if r + 1 < side {
                    pairs.push((v, v + side));
                }
            }
        }
        let (ptr, idx) = symmetric_structure(n, &pairs);
        let natural: Vec<u32> = (0..n as u32).collect();
        let md = minimum_degree(n, &ptr, &idx);
        assert!(fill_of(n, &pairs, &md) < fill_of(n, &pairs, &natural));
    }
}
