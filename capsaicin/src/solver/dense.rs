//! Dense LU with partial pivoting, the reference the sparse solvers are
//! tested against. It is `O(n³)` and meant for small matrices only.

/// Solves `A x = b` for a row-major `n × n` matrix `a`, returning `None`
/// when `a` is singular. `b` has `n` entries.
pub fn lu_solve(a: &[f64], b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    let mut lu = a.to_vec();
    let mut perm: Vec<usize> = (0..n).collect();
    for k in 0..n {
        let mut best = k;
        for i in k + 1..n {
            if lu[i * n + k].abs() > lu[best * n + k].abs() {
                best = i;
            }
        }
        if lu[best * n + k] == 0.0 {
            return None;
        }
        perm.swap(k, best);
        for j in 0..n {
            lu.swap(k * n + j, best * n + j);
        }
        let pivot = lu[k * n + k];
        for i in k + 1..n {
            let f = lu[i * n + k] / pivot;
            lu[i * n + k] = f;
            if f != 0.0 {
                for j in k + 1..n {
                    lu[i * n + j] -= f * lu[k * n + j];
                }
            }
        }
    }
    let mut y = vec![0.0; n];
    for i in 0..n {
        y[i] = b[perm[i]];
    }
    for i in 0..n {
        for j in 0..i {
            y[i] -= lu[i * n + j] * y[j];
        }
    }
    for i in (0..n).rev() {
        for j in i + 1..n {
            y[i] -= lu[i * n + j] * y[j];
        }
        y[i] /= lu[i * n + i];
    }
    Some(y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_a_pivoted_system() {
        let a = [0.0, 1.0, 1.0, 0.0];
        let x = lu_solve(&a, &[3.0, 7.0]).unwrap();
        assert_eq!(x, vec![7.0, 3.0]);
    }

    #[test]
    fn singular_matrix_gives_none() {
        assert_eq!(lu_solve(&[1.0, 2.0, 2.0, 4.0], &[1.0, 1.0]), None);
    }
}
