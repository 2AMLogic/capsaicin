//! Block triangular form of a square pattern: a maximum matching, then the
//! strongly connected components of the matched matrix.
//!
//! The matching is found with augmenting paths (I. S. Duff, Algorithm 575:
//! Permutations for a zero-free diagonal, ACM TOMS 1981). With the matched
//! entries on the diagonal, the strongly connected components of the column
//! graph are found in Tarjan's order (R. Tarjan, Depth-first search and
//! linear graph algorithms, SIAM J. Comput. 1972); the component order is
//! the block triangular form of Dulmage and Mendelsohn as used for sparse LU
//! (T. A. Davis, Direct Methods for Sparse Linear Systems, §7.3, 2006).

use super::{AnalyzeError, Pattern};

const NONE: u32 = u32::MAX;

/// A permutation `P A Q` that is block upper triangular, with square
/// diagonal blocks that each hold a matched diagonal entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockTriangular {
    /// `row_perm[k]` is the row of `A` at permuted position `k`.
    pub row_perm: Vec<u32>,
    /// `col_perm[k]` is the column of `A` at permuted position `k`.
    pub col_perm: Vec<u32>,
    /// The start of each diagonal block in permuted positions, and `n`.
    pub block_ptr: Vec<u32>,
}

impl BlockTriangular {
    /// Computes the block triangular form of a pattern.
    ///
    /// # Errors
    ///
    /// [`AnalyzeError`] names the first column left unmatched when the
    /// pattern has no full structural rank.
    pub fn compute(pattern: &Pattern) -> Result<Self, AnalyzeError> {
        let n = pattern.n;
        let row_match = maximum_matching(pattern);
        let mut col_match = vec![NONE; n];
        for (r, &c) in row_match.iter().enumerate() {
            if c != usize::MAX {
                col_match[c] = r as u32;
            }
        }
        if let Some(c) = col_match.iter().position(|&r| r == NONE) {
            return Err(AnalyzeError { index: c });
        }

        let order = component_order(pattern, &row_match);
        let mut row_perm = Vec::with_capacity(n);
        let mut col_perm = Vec::with_capacity(n);
        let mut block_ptr = vec![0];
        for component in &order {
            for &r in component {
                row_perm.push(r as u32);
                col_perm.push(row_match[r] as u32);
            }
            block_ptr.push(row_perm.len() as u32);
        }
        Ok(Self {
            row_perm,
            col_perm,
            block_ptr,
        })
    }

    /// The number of diagonal blocks.
    pub fn block_count(&self) -> usize {
        self.block_ptr.len() - 1
    }

    /// The size of the largest diagonal block.
    pub fn largest_block(&self) -> usize {
        self.block_ptr
            .windows(2)
            .map(|w| (w[1] - w[0]) as usize)
            .max()
            .unwrap_or(0)
    }
}

/// Returns `row_match`, the column matched to each row, `usize::MAX` when
/// none.
fn maximum_matching(pattern: &Pattern) -> Vec<usize> {
    let n = pattern.n;
    let mut row_match = vec![usize::MAX; n];
    let mut visited = vec![usize::MAX; n];
    let mut stack: Vec<Frame> = Vec::new();
    for c0 in 0..n {
        stack.clear();
        stack.push(Frame {
            col: c0,
            next: pattern.col_ptr[c0] as usize,
            via: usize::MAX,
        });
        while let Some(top) = stack.last_mut() {
            let c = top.col;
            if top.next < pattern.col_ptr[c + 1] as usize {
                let t = top.next;
                top.next += 1;
                let r = pattern.row_idx[t] as usize;
                if visited[r] == c0 {
                    continue;
                }
                visited[r] = c0;
                if row_match[r] == usize::MAX {
                    row_match[r] = c;
                    for l in (0..stack.len() - 1).rev() {
                        row_match[stack[l + 1].via] = stack[l].col;
                    }
                    break;
                }
                let matched = row_match[r];
                stack.push(Frame {
                    col: matched,
                    next: pattern.col_ptr[matched] as usize,
                    via: r,
                });
            } else {
                stack.pop();
            }
        }
    }
    row_match
}

/// One column of an augmenting path: the column, the next entry to try, and
/// the row through which the path reached it.
struct Frame {
    col: usize,
    next: usize,
    via: usize,
}

/// Returns the strongly connected components of the matched matrix in
/// Tarjan's reverse topological order, so that an entry of the permuted
/// matrix has its row in an earlier block than, or the same block as, its
/// column.
fn component_order(pattern: &Pattern, row_match: &[usize]) -> Vec<Vec<usize>> {
    let n = pattern.n;
    let mut index = vec![i64::MIN; n];
    let mut low = vec![i64::MIN; n];
    let mut on_stack = vec![false; n];
    let mut node_stack: Vec<usize> = Vec::with_capacity(n);
    let mut call: Vec<(usize, u32)> = Vec::with_capacity(n);
    let mut components: Vec<Vec<usize>> = Vec::new();
    let mut next = 0i64;
    for s in 0..n {
        if index[s] != i64::MIN {
            continue;
        }
        index[s] = next;
        low[s] = next;
        next += 1;
        node_stack.push(s);
        on_stack[s] = true;
        call.push((s, pattern.col_ptr[row_match[s]]));
        while let Some(&mut (v, ref mut i)) = call.last_mut() {
            let col = row_match[v];
            if (*i as usize) < pattern.col_ptr[col + 1] as usize {
                let w = pattern.row_idx[*i as usize] as usize;
                *i += 1;
                if w == v {
                    continue;
                }
                if index[w] == i64::MIN {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    node_stack.push(w);
                    on_stack[w] = true;
                    call.push((w, pattern.col_ptr[row_match[w]]));
                } else if on_stack[w] && index[w] < low[v] {
                    low[v] = index[w];
                }
            } else {
                call.pop();
                if let Some(&(p, _)) = call.last() {
                    if low[v] < low[p] {
                        low[p] = low[v];
                    }
                }
                if low[v] == index[v] {
                    let mut component = Vec::new();
                    loop {
                        let w = node_stack.pop().expect("node stack underflow");
                        on_stack[w] = false;
                        component.push(w);
                        if w == v {
                            break;
                        }
                    }
                    component.reverse();
                    components.push(component);
                }
            }
        }
    }
    components
}

#[cfg(test)]
mod tests {
    use super::super::Pattern;
    use super::*;

    fn pattern_of(entries: &[(u32, u32)]) -> Pattern {
        let n = entries.iter().map(|&(r, c)| r.max(c)).max().unwrap_or(0) as usize + 1;
        Pattern::from_triplets(
            n,
            &entries
                .iter()
                .map(|&(r, c)| (r, c, 1.0))
                .collect::<Vec<_>>(),
        )
        .0
    }

    #[test]
    fn full_rank_pattern_gives_one_block_when_strongly_connected() {
        let p = pattern_of(&[(0, 0), (1, 1), (0, 1), (1, 0)]);
        let btf = BlockTriangular::compute(&p).unwrap();
        assert_eq!(btf.block_count(), 1);
        assert_eq!(btf.block_ptr, vec![0, 2]);
    }

    #[test]
    fn triangular_pattern_splits_into_blocks() {
        let p = pattern_of(&[(0, 0), (1, 1), (0, 1), (2, 2), (1, 2)]);
        let btf = BlockTriangular::compute(&p).unwrap();
        assert!(btf.block_count() >= 2);
        for t in 0..p.nnz() {
            let (r, c) = entries_rc(&p, t);
            let pr = btf.row_perm.iter().position(|&x| x as usize == r).unwrap();
            let pc = btf.col_perm.iter().position(|&x| x as usize == c).unwrap();
            let br = block_of(&btf, pr);
            let bc = block_of(&btf, pc);
            assert!(
                br <= bc,
                "entry ({r}, {c}) has row block {br} > col block {bc}"
            );
        }
    }

    #[test]
    fn singular_pattern_is_rejected() {
        let triplets = [(0, 0, 1.0), (1, 0, 1.0), (0, 1, 1.0)];
        let (p, _) = Pattern::from_triplets(3, &triplets);
        let err = BlockTriangular::compute(&p).unwrap_err();
        assert_eq!(err, AnalyzeError { index: 2 });
    }

    #[test]
    fn permuted_entries_stay_upper() {
        let triplets = [(0, 0), (1, 1), (0, 1), (2, 2), (1, 2), (2, 0)];
        for perm in [[0, 1, 2], [2, 1, 0], [1, 2, 0]] {
            let permuted: Vec<(u32, u32)> = triplets
                .iter()
                .map(|&(r, c)| (perm[r as usize], perm[c as usize]))
                .collect();
            let p2 = pattern_of(&permuted);
            let btf = BlockTriangular::compute(&p2).unwrap();
            for &(r, c) in &permuted {
                let pr = btf.row_perm.iter().position(|&x| x == r).unwrap();
                let pc = btf.col_perm.iter().position(|&x| x == c).unwrap();
                assert!(block_of(&btf, pr) <= block_of(&btf, pc));
            }
        }
    }

    fn entries_rc(p: &Pattern, t: usize) -> (usize, usize) {
        let c = p
            .col_ptr
            .windows(2)
            .position(|w| (t as u32) >= w[0] && (t as u32) < w[1])
            .unwrap();
        (p.row_idx[t] as usize, c)
    }

    fn block_of(btf: &BlockTriangular, pos: usize) -> usize {
        btf.block_ptr
            .windows(2)
            .position(|w| pos >= w[0] as usize && pos < w[1] as usize)
            .unwrap()
    }
}
