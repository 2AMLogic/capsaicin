//! Round-off in capacitor companions that contribute to a source current.

use std::mem::swap;

use crate::mna::{Assembly, NO_SLOT};

const NONE: usize = usize::MAX;
const ROUND_OFF: f64 = 128.0 * f64::EPSILON;
/// The share of the terminal voltages themselves: the rounding of the two
/// voltage terms, which otherwise cancel.
const COMMON_MODE: f64 = f64::EPSILON;

/// A voltage-source branch current and its positive and negative nodes.
/// Ground has index `assembly.node_count()`.
pub(super) fn voltage_branches(
    assembly: &Assembly,
) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
    let ground = assembly.node_count();
    let node = move |slot| {
        if slot == NO_SLOT {
            ground
        } else {
            assembly.pattern().row_of_slot(slot) as usize
        }
    };
    assembly
        .voltage_sources
        .slots
        .iter()
        .copied()
        .chain(assembly.vcvss.slots.iter().map(|s| s.branch))
        .chain(assembly.ccvss.slots.iter().map(|s| s.branch))
        .map(move |s| (s.rhs as usize, node(s.pb), node(s.mb)))
}

#[derive(Clone, Copy)]
struct Node {
    parent: usize,
    root: usize,
    depth: usize,
    head: usize,
    index: usize,
    size: usize,
}

/// The block (biconnected component) of each edge of a graph of
/// `vertices` vertices. An edge from a vertex to itself is a block alone.
///
/// Blocks that meet in one vertex exchange no current: the net current
/// from one into the other is zero whatever their elements carry.
fn blocks(vertices: usize, edges: &[(usize, usize)]) -> Vec<usize> {
    let mut adj = vec![Vec::new(); vertices];
    for (edge, &(p, m)) in edges.iter().enumerate() {
        if p != m {
            adj[p].push((m, edge));
            adj[m].push((p, edge));
        }
    }
    let mut block = vec![NONE; edges.len()];
    let mut count = 0;
    let mut order = vec![NONE; vertices];
    let mut low = vec![0; vertices];
    let mut seen = 0;
    let mut open = Vec::new();
    // The depth-first path: a vertex, the edge it was reached by and the
    // position in its adjacency list.
    let mut walk: Vec<(usize, usize, usize)> = Vec::new();
    for start in 0..vertices {
        if order[start] != NONE {
            continue;
        }
        order[start] = seen;
        low[start] = seen;
        seen += 1;
        walk.push((start, NONE, 0));
        while let Some(&(vertex, reached_by, position)) = walk.last() {
            if let Some(&(next, edge)) = adj[vertex].get(position) {
                if let Some(top) = walk.last_mut() {
                    top.2 += 1;
                }
                if order[next] == NONE {
                    open.push(edge);
                    order[next] = seen;
                    low[next] = seen;
                    seen += 1;
                    walk.push((next, edge, 0));
                } else if edge != reached_by && order[next] < order[vertex] {
                    open.push(edge);
                    low[vertex] = low[vertex].min(order[next]);
                }
                continue;
            }
            walk.pop();
            let Some(&(parent, _, _)) = walk.last() else {
                continue;
            };
            low[parent] = low[parent].min(low[vertex]);
            if low[vertex] >= order[parent] {
                while let Some(edge) = open.pop() {
                    block[edge] = count;
                    if edge == reached_by {
                        break;
                    }
                }
                count += 1;
            }
        }
    }
    for b in &mut block {
        if *b == NONE {
            *b = count;
            count += 1;
        }
    }
    block
}

/// The two ends of every element a change of current can flow through:
/// the capacitors first, then the voltage-source branches, then the rest.
/// An independent current source holds its current, so it is none.
fn conductors(assembly: &Assembly) -> Vec<(usize, usize)> {
    let ground = assembly.node_count();
    let node = move |unknown: u32| {
        if unknown == NO_SLOT {
            ground
        } else {
            unknown as usize
        }
    };
    let row = move |slot: u32| {
        if slot == NO_SLOT {
            ground
        } else {
            assembly.pattern().row_of_slot(slot) as usize
        }
    };
    let either = move |a: u32, b: u32| row(if a == NO_SLOT { b } else { a });
    let mut edges: Vec<_> = assembly
        .capacitors
        .current
        .iter()
        .map(|c| (node(c.p), node(c.m)))
        .collect();
    edges.extend(voltage_branches(assembly).map(|(_, p, m)| (p, m)));
    edges.extend(
        assembly
            .resistors
            .slots
            .iter()
            .map(|s| (row(s.pp), row(s.mm))),
    );
    edges.extend(
        assembly
            .inductors
            .slots
            .iter()
            .map(|s| (row(s.branch.pb), row(s.branch.mb))),
    );
    edges.extend(
        assembly
            .vccss
            .slots
            .iter()
            .map(|s| (either(s.pcp, s.pcm), either(s.mcp, s.mcm))),
    );
    edges.extend(assembly.cccss.slots.iter().map(|s| (row(s.ps), row(s.ms))));
    for terminals in &assembly.nonlinear.terminals {
        if let Some((&first, rest)) = terminals.split_first() {
            edges.extend(rest.iter().map(|&other| (node(first), node(other))));
        }
    }
    edges
}

/// Splitting a voltage-source tree at a branch gives a cut whose node
/// equations determine the branch current. Capacitors with both ends on
/// the same side cancel before magnitudes are taken.
///
/// The graph is first split into its blocks ([`blocks`]), with a copy of a
/// node in each block it belongs to, so that a capacitor in a branch that
/// hangs from one node does not count for a source outside that branch.
///
/// The forest and the two segment trees use linear storage. A heavy-light
/// ordering makes each subtree contiguous and each path a sequence of at
/// most logarithmically many contiguous chain sections. All sums contain
/// positive terms, so a large cancelled term cannot erase a small one.
pub(super) struct CurrentRoundoff {
    /// The number of node unknowns, which the branch unknowns follow.
    ground: usize,
    /// The number of copies of ground, the first of `nodes`.
    grounded: usize,
    nodes: Vec<Node>,
    /// The two copies each capacitor joins.
    capacitors: Vec<(usize, usize)>,
    /// The child of each source edge whose removal splits a component.
    cuts: Vec<usize>,
    /// Range additions for capacitors with both ends in one component.
    internal: Vec<f64>,
    /// Range sums for capacitors terminating outside the component.
    external: Vec<f64>,
    base: usize,
}

impl CurrentRoundoff {
    pub(super) fn new(assembly: &Assembly) -> Option<Self> {
        if assembly.capacitors.is_empty() || voltage_branches(assembly).next().is_none() {
            return None;
        }
        let ground = assembly.node_count();
        let edges = conductors(assembly);
        let block = blocks(ground + 1, &edges);
        // Ground sorts first.
        let key = |node: usize, block: usize| (node != ground, node, block);
        let count = assembly.capacitors.len() + voltage_branches(assembly).count();
        let mut copies: Vec<_> = edges[..count]
            .iter()
            .zip(&block)
            .flat_map(|(&(p, m), &b)| [key(p, b), key(m, b)])
            .collect();
        copies.sort_unstable();
        copies.dedup();
        let grounded = copies.partition_point(|copy| !copy.0);
        // Each end of an edge is in the list it was made from.
        let copy = |node, b| copies.partition_point(|&c| c < key(node, b));
        let ends: Vec<_> = edges[..count]
            .iter()
            .zip(&block)
            .map(|(&(p, m), &b)| (copy(p, b), copy(m, b)))
            .collect();
        let (capacitors, sources) = ends.split_at(assembly.capacitors.len());
        let branches: Vec<_> = voltage_branches(assembly)
            .zip(sources)
            .map(|((branch, _, _), &(p, m))| (branch, p, m))
            .collect();

        let mut adj = vec![Vec::new(); copies.len()];
        for &(branch, p, m) in &branches {
            adj[p].push((m, branch - ground));
            adj[m].push((p, branch - ground));
        }
        let mut nodes = vec![
            Node {
                parent: NONE,
                root: NONE,
                depth: 0,
                head: NONE,
                index: NONE,
                size: 1,
            };
            copies.len()
        ];
        let mut cuts = vec![NONE; assembly.branch_count()];
        let mut walk = Vec::with_capacity(nodes.len());
        let mut chains = Vec::new();
        // Root the grounded components at ground, which comes first, then
        // span any floating ones. Use explicit worklists even for long
        // series chains.
        for root in 0..copies.len() {
            if nodes[root].root != NONE {
                continue;
            }
            nodes[root].root = root;
            chains.push(root);
            let mut next = walk.len();
            walk.push(root);
            while next < walk.len() {
                let parent = walk[next];
                next += 1;
                for &(child, branch) in &adj[parent] {
                    if nodes[child].root == NONE {
                        nodes[child].root = root;
                        nodes[child].parent = parent;
                        nodes[child].depth = nodes[parent].depth + 1;
                        cuts[branch] = child;
                        walk.push(child);
                    }
                }
            }
        }
        let mut heavy = vec![NONE; nodes.len()];
        for &child in walk.iter().rev() {
            let parent = nodes[child].parent;
            if parent != NONE {
                nodes[parent].size += nodes[child].size;
                if heavy[parent] == NONE || nodes[heavy[parent]].size < nodes[child].size {
                    heavy[parent] = child;
                }
            }
        }
        let mut index = 0;
        while let Some(head) = chains.pop() {
            let mut node = head;
            while node != NONE {
                nodes[node].head = head;
                nodes[node].index = index;
                index += 1;
                for &(child, branch) in &adj[node] {
                    if cuts[branch] == child && nodes[child].parent == node && child != heavy[node]
                    {
                        chains.push(child);
                    }
                }
                node = heavy[node];
            }
        }

        let base = nodes.len().next_power_of_two();
        let mut bound = Self {
            ground,
            grounded,
            nodes,
            capacitors: capacitors.to_vec(),
            cuts,
            internal: vec![0.0; 2 * base],
            external: vec![0.0; 2 * base],
            base,
        };
        // A non-tree voltage source reconnects every cut on the tree path
        // between its ends. None of those cuts determines one current.
        for &(branch, p, m) in &branches {
            if bound.cuts[branch - ground] == NONE {
                bound.add_path(p, m, 1.0);
            }
        }
        bound.finish_paths();
        for child in &mut bound.cuts {
            if *child != NONE && bound.internal[base + bound.nodes[*child].index] != 0.0 {
                *child = NONE;
            }
        }
        Some(bound)
    }

    pub(super) fn update(
        &mut self,
        assembly: &Assembly,
        voltages: &[f64],
        admittance: &[f64],
        history: &[f64],
        quiet: impl Fn(usize, f64) -> bool,
    ) {
        self.internal.fill(0.0);
        self.external.fill(0.0);
        let ground = self.ground;
        let voltages = &voltages[..ground];
        let voltage = |node| voltages.get(node).copied().unwrap_or(0.0);
        let node = |k| if k == NO_SLOT { ground } else { k as usize };
        for (k, terminals) in assembly.capacitors.current.iter().enumerate() {
            let (p, m) = (node(terminals.p), node(terminals.m));
            // A voltage common to both terminals cancels in the current,
            // so it counts for its rounding only.
            let (v_p, v_m) = (voltage(p), voltage(m));
            let (p, m) = self.capacitors[k];
            let magnitude = admittance[k].abs()
                * (ROUND_OFF * (v_p - v_m).abs() + COMMON_MODE * (v_p.abs() + v_m.abs()))
                + ROUND_OFF * history[k].abs();
            // A capacitor that a source holds still carries nothing for
            // its terms to hide.
            if quiet(k, v_p - v_m) {
                continue;
            }
            if self.nodes[p].root == self.nodes[m].root {
                self.add_path(p, m, magnitude);
            } else {
                self.external[self.base + self.nodes[p].index] += magnitude;
                self.external[self.base + self.nodes[m].index] += magnitude;
            }
        }
        self.finish_paths();
        for i in (1..self.base).rev() {
            self.external[i] = self.external[2 * i] + self.external[2 * i + 1];
        }
    }

    pub(super) fn get(&self, branch: usize) -> f64 {
        let child = self.cuts[branch - self.ground];
        if child == NONE {
            return 0.0;
        }
        let node = self.nodes[child];
        let end = node.index + node.size;
        let inside = self.external_sum(node.index, end);
        let external = if node.root < self.grounded {
            inside
        } else {
            let root = self.nodes[node.root];
            let outside = self.external_sum(root.index, node.index)
                + self.external_sum(end, root.index + root.size);
            inside.min(outside)
        };
        self.internal[self.base + node.index] + external
    }

    fn add_path(&mut self, mut p: usize, mut m: usize, magnitude: f64) {
        while self.nodes[p].head != self.nodes[m].head {
            if self.nodes[self.nodes[p].head].depth < self.nodes[self.nodes[m].head].depth {
                swap(&mut p, &mut m);
            }
            let head = self.nodes[self.nodes[p].head];
            self.add_range(head.index, self.nodes[p].index + 1, magnitude);
            p = head.parent;
        }
        let (p, m) = (self.nodes[p].index, self.nodes[m].index);
        // A node's index represents its parent edge. Leave out the common
        // ancestor's parent edge because the path ends at that ancestor.
        self.add_range(p.min(m) + 1, p.max(m) + 1, magnitude);
    }

    fn add_range(&mut self, start: usize, end: usize, magnitude: f64) {
        for i in segment_cover(self.base + start, self.base + end) {
            self.internal[i] += magnitude;
        }
    }

    fn finish_paths(&mut self) {
        for i in 1..self.base {
            self.internal[2 * i] += self.internal[i];
            self.internal[2 * i + 1] += self.internal[i];
        }
    }

    fn external_sum(&self, start: usize, end: usize) -> f64 {
        segment_cover(self.base + start, self.base + end)
            .map(|i| self.external[i])
            .sum()
    }
}

/// Disjoint segment tree nodes covering the half-open range of leaves.
fn segment_cover(mut start: usize, mut end: usize) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        while start < end {
            if start % 2 == 1 {
                let i = start;
                start += 1;
                return Some(i);
            }
            if end % 2 == 1 {
                end -= 1;
                return Some(end);
            }
            start /= 2;
            end /= 2;
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mna::Circuit;

    #[test]
    fn a_long_chain_shares_cut_storage() {
        let count = 4096;
        let mut circuit = Circuit::new();
        let mut tap = "0".to_owned();
        for i in 1..=count {
            let next = format!("n{i}");
            circuit
                .voltage_source(format!("v{i}"), &next, &tap, 1.0)
                .resistor(format!("r{i}"), &next, "0", 1e3);
            tap = next;
        }
        assert!(CurrentRoundoff::new(&circuit.assemble().unwrap()).is_none());

        circuit.capacitor("c1", &tap, format!("n{}", count / 2), 1e-9);
        let assembly = circuit.assemble().unwrap();
        let mut bound = CurrentRoundoff::new(&assembly).unwrap();
        assert_eq!(bound.nodes.len(), count + 1);
        assert_eq!(bound.cuts.len(), count);
        assert!(bound.internal.len() + bound.external.len() < 8 * (count + 1));
        bound.update(&assembly, &vec![0.0; count], &[0.0], &[1.0], |_, _| false);
        for i in 1..=count {
            let branch = assembly.branch_unknown(&format!("v{i}")).unwrap() as usize;
            let expected = if i <= count / 2 { 0.0 } else { ROUND_OFF };
            assert_eq!(bound.get(branch), expected, "v{i}");
        }
    }

    #[test]
    fn a_branch_hanging_from_one_node_does_not_count() {
        let mut circuit = Circuit::new();
        circuit
            .voltage_source("vsense", "sense", "0", 0.0)
            .resistor("r1", "out", "sense", 1.0)
            .capacitor("c1", "sense", "0", 1.0)
            .resistor("raux", "aux", "sense", 1e3)
            .capacitor("caux", "aux", "sense", 1.0)
            .voltage_source("vaux", "far", "sense", 0.0)
            .capacitor("cfar", "far", "sense", 1.0);
        let assembly = circuit.assemble().unwrap();
        let mut bound = CurrentRoundoff::new(&assembly).unwrap();
        bound.update(&assembly, &[0.0; 4], &[0.0; 3], &[1.0, 2.0, 8.0], |_, _| {
            false
        });
        for (name, expected) in [("vsense", 1.0), ("vaux", 8.0)] {
            let branch = assembly.branch_unknown(name).unwrap() as usize;
            assert_eq!(bound.get(branch), expected * ROUND_OFF, "{name}");
        }
    }

    #[test]
    fn a_floating_cut_uses_the_smaller_sum_from_its_two_sides() {
        let mut circuit = Circuit::new();
        circuit
            .voltage_source("v1", "a", "b", 0.0)
            .voltage_source("v2", "b", "c", 0.0)
            .resistor("r1", "a", "0", 1.0)
            .capacitor("crosses_both", "a", "c", 1.0)
            .capacitor("left", "a", "0", 1.0)
            .capacitor("right", "c", "0", 1.0);
        let assembly = circuit.assemble().unwrap();
        let mut bound = CurrentRoundoff::new(&assembly).unwrap();
        bound.update(&assembly, &[0.0; 3], &[0.0; 3], &[1.0, 2.0, 8.0], |_, _| {
            false
        });
        for name in ["v1", "v2"] {
            let branch = assembly.branch_unknown(name).unwrap() as usize;
            assert_eq!(bound.get(branch), 3.0 * ROUND_OFF, "{name}");
        }
    }
}
