use std::path::PathBuf;

use capsaicin_corpus::manifest;

fn real() -> (manifest::Manifest, PathBuf) {
    let corpus = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../corpus");
    let m = manifest::load(&corpus.join("manifest.toml")).expect("manifest parses");
    (m, corpus)
}

#[test]
fn corpus_meets_its_own_policy() {
    let (m, corpus) = real();
    manifest::validate(&m, &corpus).expect("the shipped manifest validates");
    let pdks_with_decks = m.decks_per_pdk().keys().count();
    assert!(m.deck.len() >= m.policy.min_decks);
    assert!(pdks_with_decks >= m.policy.min_pdks);
    assert!(m.deck.iter().filter(|d| d.ci).count() >= m.policy.min_ci_decks);
}

#[test]
fn policy_matches_the_issue_acceptance_criteria() {
    let (m, _) = real();
    assert!(m.policy.min_decks >= 30);
    assert!(m.policy.min_pdks >= 3);
    assert!(m.policy.min_ci_decks >= 10);
}

#[test]
fn every_deck_records_its_licence_and_pin() {
    let (m, _) = real();
    for d in &m.deck {
        assert!(!d.licence.is_empty(), "{}: no licence", d.id);
        assert!(
            manifest::is_sha256(&d.sha256),
            "{}: sha256 pin is not 64 hex digits",
            d.id
        );
        if let Some(src) = &d.source {
            let s = m
                .source(src)
                .unwrap_or_else(|| panic!("{}: unknown source", d.id));
            assert!(
                manifest::is_commit(&s.revision),
                "{}: upstream deck needs a pinned source revision",
                d.id
            );
        }
    }
}

#[test]
fn vendored_decks_match_their_content_pin() {
    let (m, corpus) = real();
    let mut vendored = 0;
    for d in &m.deck {
        if let Some(path) = m.vendored_path(d, &corpus) {
            vendored += 1;
            let actual = capsaicin_corpus::digest::sha256_file(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", d.id));
            assert_eq!(actual, d.sha256, "{}: deck edited without re-pinning", d.id);
        }
    }
    assert!(vendored > 0);
}

#[test]
fn decks_span_analyses_and_runtimes() {
    let (m, _) = real();
    for a in ["op", "dc", "ac", "tran"] {
        assert!(
            m.deck.iter().any(|d| d.analyses.iter().any(|x| x == a)),
            "no deck runs a {a} analysis"
        );
    }
    for r in manifest::RUNTIMES {
        assert!(m.deck.iter().any(|d| d.runtime == *r), "no {r} deck");
    }
}

#[test]
fn every_pdk_that_decks_use_is_recorded() {
    let (m, _) = real();
    for d in &m.deck {
        let pdk = m
            .pdk(&d.pdk)
            .unwrap_or_else(|| panic!("{}: unknown pdk {}", d.id, d.pdk));
        assert!(!pdk.licence.is_empty(), "{}: pdk has no licence", d.id);
        if let Some(src) = &pdk.source {
            let s = m
                .source(src)
                .unwrap_or_else(|| panic!("{}: unknown source", src));
            assert!(
                manifest::is_commit(&s.revision),
                "{src}: revision not pinned"
            );
            assert!(s.tree_sha256.is_some(), "{src}: no tree digest");
        }
        if let Some(env) = &pdk.env {
            assert!(
                pdk.source.is_some(),
                "{}: an env var without a materialized source",
                pdk.id
            );
            assert!(
                env.starts_with("CAPSAICIN_PDK_"),
                "{}: env var {env} is outside the CAPSAICIN_PDK_ namespace",
                pdk.id
            );
        }
    }
}

#[test]
fn ci_decks_are_verified_and_time_bounded() {
    let (m, _) = real();
    for d in m.deck.iter().filter(|d| d.ci) {
        assert!(d.verified, "{}: in CI but unverified", d.id);
        assert!(
            d.runtime != "long",
            "{}: a long deck does not belong in CI",
            d.id
        );
    }
}

#[test]
fn size_class_comes_from_the_counts() {
    let (m, _) = real();
    let mut names: Vec<&str> = m.size_class.iter().map(|c| c.name.as_str()).collect();
    names.dedup();
    assert_eq!(
        names.len(),
        m.size_class.len(),
        "duplicate size class names"
    );
    assert!(m
        .size_class
        .iter()
        .all(|c| c.max_devices.is_some() == c.max_nodes.is_some()));
    assert!(
        m.size_class.last().is_some_and(|c| c.max_devices.is_none()),
        "the last size class must be unbounded"
    );
    let zero = manifest::Deck {
        devices: 0,
        nodes: 0,
        ..m.deck[0].clone()
    };
    assert_eq!(zero.size_class(&m), m.size_class[0].name);
    for d in &m.deck {
        let class = d.size_class(&m);
        assert!(m.size_class.iter().any(|c| c.name == class));
    }
}

#[test]
fn validation_collects_every_problem() {
    let (mut m, corpus) = real();
    m.deck.push(manifest::Deck {
        id: m.deck[0].id.clone(),
        licence: String::new(),
        sha256: "nope".into(),
        pdk: "does-not-exist".into(),
        analyses: vec!["xyz".into()],
        ci: true,
        verified: false,
        runtime: "forever".into(),
        devices: 0,
        nodes: 0,
        ..m.deck[0].clone()
    });
    let problems = manifest::validate(&m, &corpus).unwrap_err();
    let joined = problems.join("\n");
    for needle in [
        "duplicate deck id",
        "licence",
        "sha256",
        "unknown pdk",
        "analysis",
        "runtime",
        "devices",
        "nodes",
        "not verified",
    ] {
        assert!(joined.contains(needle), "missing {needle:?} in:\n{joined}");
    }
}

#[test]
fn unknown_keys_are_rejected() {
    let err = manifest::parse("[schema]\nversion = 1\nlicenSe = \"x\"\n").unwrap_err();
    assert!(err.to_string().contains("licenSe"), "{err}");
}

#[test]
fn unknown_selectors_are_named_not_dropped() {
    let (m, _) = real();
    let known_deck = m.deck[0].id.clone();
    let known_pdk = m.deck[0].pdk.clone();
    assert!(m
        .unknown_selectors(Some(&known_pdk), &[known_deck])
        .is_empty());
    assert!(m.unknown_selectors(None, &[]).is_empty());
    let bad = m.unknown_selectors(Some("no-such-pdk"), &["no-such-deck".into()]);
    assert_eq!(bad, ["no pdk no-such-pdk", "no deck no-such-deck"]);
}

/// A gate command given an id that names nothing must fail, not pass on an
/// empty selection.
#[test]
fn the_cli_rejects_an_unknown_only_or_pdk_before_any_oracle_runs() {
    let bin = env!("CARGO_BIN_EXE_capsaicin-corpus");
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../corpus/manifest.toml");
    for args in [
        ["run", "--only", "no-such-deck"],
        ["run", "--pdk", "no-such-pdk"],
        ["size", "--only", "no-such-deck"],
        ["size", "--pdk", "no-such-pdk"],
        ["list", "--pdk", "no-such-pdk"],
    ] {
        let out = std::process::Command::new(bin)
            .args(args)
            .arg("--manifest")
            .arg(&manifest)
            // An oracle that does not exist: the check must come first.
            .args(["--ngspice", "/nonexistent/ngspice"])
            .output()
            .expect("the binary runs");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {err}");
        assert!(err.contains("no-such-"), "{args:?} names the id: {err}");
    }
}
