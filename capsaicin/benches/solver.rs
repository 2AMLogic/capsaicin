//! The comparison in `docs/solver.md`: the in-house left-looking LU and
//! `faer`'s sparse LU behind [`SparseLu`], on matrices in Matrix Market
//! coordinate format and on matrices assembled from the decks of the corpus.
//!
//! It needs the `faer` feature (`required-features` in `capsaicin/Cargo.toml`),
//! so `cargo bench` skips it in a default build.
//!
//! ```sh
//! cargo bench --features faer --bench solver -- --dir <matrices> [--decks <dir>] [--repeats 9] [--batch <dir>]
//! ```
//!
//! Each `.mtx` directly under `--dir` is one row of the table. The `.mtx`
//! files under `--batch` must share one pattern: they are factored and solved
//! as a batch as well. The matrices are not in the tree; `docs/solver.md`
//! lists where each one comes from. The reader accepts real coordinate
//! matrices with general or symmetric storage.
//!
//! Each `.spice` directly under `--decks` is one row of the deck table: the
//! DC operating-point matrix the deck assembles to, in microseconds. A deck
//! that the parser, the expander, the assembly or the solver refuses is
//! reported with the message of that refusal. [`deck`] reads them; the
//! benchmark's root is `solver.rs`, so the module is included by path.

#[path = "solver/deck.rs"]
mod deck;

use capsaicin::solver::faer_lu::FaerLu;
use capsaicin::solver::left_looking::LeftLooking;
use capsaicin::solver::{Pattern, Residual, SparseLu};
use deck::{load_decks, Matrix};
use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};

struct Timing {
    median: Duration,
    min: Duration,
}

fn median_of(mut samples: Vec<Duration>) -> Timing {
    samples.sort();
    Timing {
        median: samples[samples.len() / 2],
        min: samples[0],
    }
}

fn ms(timing: Timing) -> String {
    format!(
        "{:.3} ({:.3})",
        timing.median.as_secs_f64() * 1e3,
        timing.min.as_secs_f64() * 1e3
    )
}

fn us(timing: Timing) -> String {
    format!(
        "{:.2} ({:.2})",
        timing.median.as_secs_f64() * 1e6,
        timing.min.as_secs_f64() * 1e6
    )
}

fn read_mtx(path: &Path) -> Matrix {
    let text = std::fs::read_to_string(path).expect("read matrix");
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("").to_ascii_lowercase();
    let fields: Vec<_> = header.split_ascii_whitespace().collect();
    let symmetric = match fields.as_slice() {
        ["%%matrixmarket", "matrix", "coordinate", "real", "general"] => false,
        ["%%matrixmarket", "matrix", "coordinate", "real", "symmetric"] => true,
        _ => panic!(
            "{}: unsupported Matrix Market header: {header}",
            path.display()
        ),
    };
    let mut entries = Vec::new();
    let mut n = 0;
    let mut in_body = false;
    for line in lines {
        if line.starts_with('%') || line.trim().is_empty() {
            continue;
        }
        let mut fields = line.split_ascii_whitespace();
        if !in_body {
            let rows: usize = fields.next().unwrap().parse().expect("rows");
            let cols: usize = fields.next().unwrap().parse().expect("cols");
            let count: usize = fields.next().unwrap().parse().expect("nnz");
            assert_eq!(rows, cols, "{} is not square", path.display());
            n = rows;
            entries.reserve(count);
            in_body = true;
            continue;
        }
        let r: u32 = fields.next().unwrap().parse().expect("row");
        let c: u32 = fields.next().unwrap().parse().expect("col");
        let v: f64 = fields.next().unwrap().parse().expect("value");
        entries.push((r - 1, c - 1, v));
        if symmetric && r != c {
            entries.push((c - 1, r - 1, v));
        }
    }
    let (pattern, values) = Pattern::from_triplets(n, &entries);
    Matrix {
        name: path.file_stem().unwrap().to_string_lossy().into_owned(),
        pattern,
        values,
    }
}

fn load_dir(dir: &Path) -> Vec<Matrix> {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .expect("matrix directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "mtx"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no .mtx files under {}", dir.display());
    paths.iter().map(|p| read_mtx(p)).collect()
}

fn rhs_of(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| ((i * 7919 + 13) % 101) as f64 / 50.0 - 1.0)
        .collect()
}

fn run<S: SparseLu<Value = f64>>(
    matrix: &Matrix,
    repeats: usize,
    label: &str,
    time: fn(Timing) -> String,
    growth: impl Fn(&S::Numeric) -> String,
) {
    let n = matrix.pattern.n;
    let rhs = rhs_of(n);
    let mut out = vec![0.0; n];

    let mut analyze = Vec::new();
    let mut last = None;
    for _ in 0..repeats {
        let t = Instant::now();
        last = Some(S::analyze(&matrix.pattern).unwrap());
        analyze.push(t.elapsed());
    }
    let symbolic = last.unwrap();

    let mut factor = Vec::new();
    let mut numeric = None;
    for _ in 0..repeats {
        let t = Instant::now();
        numeric = Some(S::factor(&symbolic, &matrix.values).unwrap());
        factor.push(t.elapsed());
    }
    let mut numeric = numeric.unwrap();

    let mut refactor = Vec::new();
    for _ in 0..repeats {
        let t = Instant::now();
        S::refactor(&symbolic, &mut numeric, &matrix.values).unwrap();
        refactor.push(black_box(t.elapsed()));
    }

    let mut solve = Vec::new();
    for _ in 0..repeats {
        let t = Instant::now();
        S::solve(&mut numeric, &rhs, &mut out);
        solve.push(t.elapsed());
    }
    black_box(&out);

    let residual = Residual::new(&matrix.pattern, &matrix.values, &out, &rhs);
    println!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {:.1e} | {} |",
        matrix.name,
        n,
        matrix.pattern.nnz(),
        label,
        time(median_of(analyze)),
        time(median_of(factor)),
        time(median_of(refactor)),
        time(median_of(solve)),
        residual.relative,
        growth(&numeric),
    );
}

fn run_batch<S: SparseLu<Value = f64>>(batch: &[Matrix], repeats: usize, label: &str) {
    let n = batch[0].pattern.n;
    let symbolic = S::analyze(&batch[0].pattern).unwrap();
    let rejected: Vec<&str> = batch
        .iter()
        .filter(|m| S::factor(&symbolic, &m.values).is_err())
        .map(|m| m.name.as_str())
        .collect();
    let batch: Vec<&Matrix> = batch
        .iter()
        .filter(|m| !rejected.contains(&m.name.as_str()))
        .collect();
    if !rejected.is_empty() {
        println!(
            "{}: {} of the sets rejected as singular",
            label,
            rejected.len()
        );
    }
    let sets: Vec<&[f64]> = batch.iter().map(|m| m.values.as_slice()).collect();
    let rhss: Vec<Vec<f64>> = batch.iter().map(|_| rhs_of(n)).collect();

    let mut fresh = Vec::new();
    for _ in 0..repeats {
        let t = Instant::now();
        let numerics = S::factor_batch(&symbolic, sets.iter().copied()).unwrap();
        fresh.push(t.elapsed());
        drop(black_box(numerics));
    }

    let mut numerics = S::factor_batch(&symbolic, sets.iter().copied()).unwrap();
    let mut refactor = Vec::new();
    for _ in 0..repeats {
        let t = Instant::now();
        S::refactor_batch(&symbolic, &mut numerics, sets.iter().copied()).unwrap();
        refactor.push(t.elapsed());
    }

    let mut outs = vec![Vec::new(); batch.len()];
    let mut solve = Vec::new();
    for _ in 0..repeats {
        let t = Instant::now();
        S::solve_batch(&mut numerics, rhss.iter().map(|r| r.as_slice()), &mut outs);
        solve.push(t.elapsed());
    }
    black_box(&outs);

    let worst = Residual::worst_relative(
        outs.iter()
            .zip(batch.iter().zip(rhss.iter()))
            .map(|(out, (matrix, rhs))| Residual::new(&matrix.pattern, &matrix.values, out, rhs)),
    );
    println!(
        "| {} x{} | {} | {} | {} | {} | {:.1e} |",
        batch[0]
            .name
            .trim_end_matches(|c: char| c.is_ascii_digit() || c == '_'),
        batch.len(),
        label,
        ms(median_of(fresh)),
        ms(median_of(refactor)),
        ms(median_of(solve)),
        worst,
    );
}

/// Times every matrix with the solvers that `only` selects, one row each,
/// with `time` printing a timing in the unit of its table.
fn run_all(matrices: &[Matrix], repeats: usize, only: &str, time: fn(Timing) -> String) {
    if only != "faer" {
        for matrix in matrices {
            run::<LeftLooking>(
                matrix,
                repeats,
                "left-looking",
                time,
                |numeric: &capsaicin::solver::left_looking::Numeric| {
                    format!("{:.2}", numeric.quality().pivot_growth())
                },
            );
        }
    }
    if only != "left-looking" {
        for matrix in matrices {
            run::<FaerLu>(matrix, repeats, "faer", time, |_| "n/a".to_string());
        }
    }
}

fn main() {
    let mut dir = None;
    let mut decks = None;
    let mut batch = None;
    let mut repeats = 9usize;
    let mut only = String::from("all");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dir" => dir = Some(std::path::PathBuf::from(args.next().expect("--dir path"))),
            "--decks" => decks = Some(std::path::PathBuf::from(args.next().expect("--decks path"))),
            "--batch" => batch = Some(std::path::PathBuf::from(args.next().expect("--batch path"))),
            "--repeats" => repeats = args.next().expect("--repeats n").parse().expect("repeats"),
            "--only" => {
                only = args.next().expect("--only left-looking|faer|all");
                assert!(
                    matches!(only.as_str(), "left-looking" | "faer" | "all"),
                    "--only left-looking|faer|all"
                );
            }
            "--bench" => {}
            other => panic!("unknown argument {other}"),
        }
    }
    assert!(
        dir.is_some() || decks.is_some() || batch.is_some(),
        "--dir <matrices>, --decks <dir> or --batch <dir>"
    );
    let mut first = true;

    if let Some(dir) = dir {
        let matrices = load_dir(&dir);
        println!(
            "solver comparison: {} matrices, single thread, median (minimum) of {repeats} runs, in ms",
            matrices.len()
        );
        println!(
            "| matrix | n | nnz | solver | analyze | factor | refactor | solve | relative residual | pivot growth |"
        );
        println!("|---|---:|---:|---|---:|---:|---:|---:|---:|---:|");
        run_all(&matrices, repeats, &only, ms);
        first = false;
    }

    if let Some(dir) = decks {
        let (matrices, excluded) = load_decks(&dir);
        if !first {
            println!();
        }
        println!(
            "corpus decks from {}: {} assembled, {} excluded, single thread, median (minimum) of {repeats} runs, in µs",
            dir.display(),
            matrices.len(),
            excluded.len()
        );
        for e in &excluded {
            println!("excluded: {}: {}", e.name, e.reason);
        }
        println!(
            "| deck | n | nnz | solver | analyze | factor | refactor | solve | relative residual | pivot growth |"
        );
        println!("|---|---:|---:|---|---:|---:|---:|---:|---:|---:|");
        run_all(&matrices, repeats, &only, us);
        first = false;
    }

    if let Some(batch_dir) = batch {
        let group = load_dir(&batch_dir);
        if !first {
            println!();
        }
        println!(
            "batch: {} value sets sharing one pattern, median (minimum) of {repeats} runs, in ms",
            group.len()
        );
        println!(
            "| batch | solver | factor_batch | refactor_batch | solve_batch | worst relative residual |"
        );
        println!("|---|---|---:|---:|---:|---:|");
        run_batch::<LeftLooking>(&group, repeats, "left-looking");
        run_batch::<FaerLu>(&group, repeats, "faer");
    }
}
