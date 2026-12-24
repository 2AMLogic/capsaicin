//! Every `run_deck` call writes its deck in a directory of its own: two
//! tests that run one deck at once, the `listing expand` and the width
//! probe of a shape, cannot delete each other's files.

mod common;

use std::collections::HashSet;

#[test]
fn two_calls_on_one_deck_name_own_different_directories() {
    let probes: Vec<_> = (0..2)
        .map(|_| std::thread::spawn(|| common::scratch_dir("wrapped-two-levels-out")))
        .collect();
    let dirs: HashSet<_> = probes
        .into_iter()
        .map(|probe| probe.join().unwrap())
        .collect();
    assert_eq!(dirs.len(), 2, "the probes share a directory: {dirs:?}");
    let root =
        std::env::temp_dir().join(format!("capsaicin-modelcard-oracle-{}", std::process::id()));
    for dir in &dirs {
        assert!(
            dir.starts_with(&root),
            "{} is outside this process's directory {}",
            dir.display(),
            root.display()
        );
        let name = dir.file_name().unwrap().to_str().unwrap();
        assert!(
            name.contains("wrapped-two-levels-out"),
            "{name} does not name the deck"
        );
    }
}
