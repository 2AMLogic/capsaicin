use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use capsaicin_corpus::{
    digest,
    fetch::{self, Fetched},
    listing,
    manifest::{self, Deck, Manifest, Source},
    run::{self, Oracle, Report, Status},
};

const USAGE: &str = "\
capsaicin-corpus <command> [options]

commands
  validate   parse the manifest and check every invariant and pin
  list       print the decks as a table
  fetch      materialize every source under --home, outside the tree
  verify     re-check the materialized sources and vendored pins, offline
  env        print shell exports for the PDK directories
  run        run decks under the oracle; exit 1 when one fails
  size       recount devices and nodes with the oracle's expanded listing
  pin        rewrite the sha256 of every vendored deck in the manifest

options
  --manifest PATH   corpus/manifest.toml by default, found upwards from here
  --home DIR        $CAPSAICIN_CORPUS_HOME, else $XDG_CACHE_HOME/capsaicin/corpus
  --ngspice PATH    the oracle; default tools/oracle/ngspice, then $CAPSAICIN_NGSPICE, then PATH
  --only ID         this deck only (repeatable)
  --pdk ID          decks of this PDK only (list, run, size)
  --source ID       this source only (fetch, verify)
  --ci              only the decks in the CI gate (run, size)
  --offline         never touch the network (fetch)
  --check           exit 1 when a recounted size differs from the manifest (size)
  --write           write recounted devices and nodes back into the manifest (size)
  --json PATH       also write the run report as JSON (run)
";

struct Options {
    manifest: PathBuf,
    home: PathBuf,
    ngspice: Option<PathBuf>,
    only: Vec<String>,
    pdk: Option<String>,
    source: Vec<String>,
    ci: bool,
    offline: bool,
    check: bool,
    write: bool,
    json: Option<PathBuf>,
}

fn usage(msg: &str) -> ExitCode {
    eprintln!("capsaicin-corpus: {msg}\n\n{USAGE}");
    ExitCode::from(2)
}

fn find_manifest() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("CAPSAICIN_CORPUS_MANIFEST") {
        return Some(PathBuf::from(p));
    }
    let mut dir = std::env::current_dir().ok()?;
    loop {
        let candidate = dir.join("corpus/manifest.toml");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn default_home() -> PathBuf {
    if let Some(p) = std::env::var_os("CAPSAICIN_CORPUS_HOME") {
        return PathBuf::from(p);
    }
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("capsaicin/corpus")
}

fn next_value(args: &mut impl Iterator<Item = OsString>, flag: &str) -> Result<String, ExitCode> {
    match args.next() {
        Some(v) => Ok(v.to_string_lossy().into_owned()),
        None => Err(usage(&format!("{flag} needs a value"))),
    }
}

fn parse_args() -> Result<(String, Options), ExitCode> {
    let mut args = std::env::args_os().skip(1);
    let command = match args.next() {
        Some(c) => c.to_string_lossy().into_owned(),
        None => return Err(usage("a command is required")),
    };
    if command == "--help" || command == "-h" {
        println!("{USAGE}");
        return Err(ExitCode::SUCCESS);
    }
    let mut opts = Options {
        manifest: find_manifest().unwrap_or_else(|| PathBuf::from("corpus/manifest.toml")),
        home: default_home(),
        ngspice: None,
        only: Vec::new(),
        pdk: None,
        source: Vec::new(),
        ci: false,
        offline: false,
        check: false,
        write: false,
        json: None,
    };
    while let Some(arg) = args.next() {
        let arg = arg.to_string_lossy().into_owned();
        match arg.as_str() {
            "--manifest" => opts.manifest = PathBuf::from(next_value(&mut args, &arg)?),
            "--home" => opts.home = PathBuf::from(next_value(&mut args, &arg)?),
            "--ngspice" => opts.ngspice = Some(PathBuf::from(next_value(&mut args, &arg)?)),
            "--only" => opts.only.push(next_value(&mut args, &arg)?),
            "--pdk" => opts.pdk = Some(next_value(&mut args, &arg)?),
            "--source" => opts.source.push(next_value(&mut args, &arg)?),
            "--json" => opts.json = Some(PathBuf::from(next_value(&mut args, &arg)?)),
            "--ci" => opts.ci = true,
            "--offline" => opts.offline = true,
            "--check" => opts.check = true,
            "--write" => opts.write = true,
            _ if arg.starts_with("--") => return Err(usage(&format!("unknown option {arg}"))),
            _ => return Err(usage(&format!("unexpected argument {arg}"))),
        }
    }
    Ok((command, opts))
}

fn load(opts: &Options) -> Result<(Manifest, PathBuf), ExitCode> {
    let m = match manifest::load(&opts.manifest) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("capsaicin-corpus: {e}");
            return Err(ExitCode::from(1));
        }
    };
    let corpus = opts
        .manifest
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    Ok((m, corpus))
}

fn validate(m: &Manifest, corpus: &Path, opts: &Options) -> ExitCode {
    let problems = m.validate(corpus);
    let ci = m.deck.iter().filter(|d| d.ci).count();
    println!(
        "{} decks on {} pdks; {} in the CI gate; home {}",
        m.deck.len(),
        m.decks_per_pdk().len(),
        ci,
        opts.home.display()
    );
    if problems.is_empty() {
        println!("manifest valid");
        ExitCode::SUCCESS
    } else {
        for p in &problems {
            eprintln!("capsaicin-corpus: {p}");
        }
        eprintln!("capsaicin-corpus: {} problem(s)", problems.len());
        ExitCode::from(1)
    }
}

/// Reject a `--pdk` or `--only` that names nothing, as `chosen_sources` does
/// for `--source`: otherwise a typo selects no decks and the gate passes.
fn check_selectors(m: &Manifest, opts: &Options) -> Result<(), ExitCode> {
    let bad = m.unknown_selectors(opts.pdk.as_deref(), &opts.only);
    for b in &bad {
        eprintln!("capsaicin-corpus: {b} in the manifest");
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(ExitCode::from(2))
    }
}

fn selected<'a>(m: &'a Manifest, opts: &Options) -> Vec<&'a Deck> {
    m.deck
        .iter()
        .filter(|d| opts.pdk.as_deref().is_none_or(|p| p == d.pdk))
        .filter(|d| opts.only.is_empty() || opts.only.iter().any(|i| i == &d.id))
        .filter(|d| !opts.ci || d.ci)
        .collect()
}

fn list(m: &Manifest, opts: &Options) -> ExitCode {
    if let Err(code) = check_selectors(m, opts) {
        return code;
    }
    println!(
        "{:<34} {:<9} {:<14} {:>7} {:>6} {:<7} {:<3} class",
        "id", "pdk", "analyses", "devices", "nodes", "runtime", "ci"
    );
    for d in selected(m, opts) {
        println!(
            "{:<34} {:<9} {:<14} {:>7} {:>6} {:<7} {:<3} {}",
            d.id,
            d.pdk,
            d.analyses.join(","),
            d.devices,
            d.nodes,
            d.runtime,
            if d.ci { "yes" } else { "no" },
            d.size_class(m)
        );
    }
    ExitCode::SUCCESS
}

fn chosen_sources<'a>(m: &'a Manifest, opts: &Options) -> Result<Vec<&'a Source>, ExitCode> {
    for id in &opts.source {
        if m.source(id).is_none() {
            eprintln!("capsaicin-corpus: no source {id} in the manifest");
            return Err(ExitCode::from(2));
        }
    }
    Ok(m.source
        .iter()
        .filter(|s| opts.source.is_empty() || opts.source.iter().any(|i| i == &s.id))
        .collect())
}

fn report_fetched(f: &Fetched, m: &Manifest, id: &str) {
    let pinned = m
        .source(id)
        .and_then(|s| s.tree_sha256.as_deref())
        .is_some();
    println!(
        "source {id}: {state} {} tree_sha256 = \"{}\"",
        f.dir.display(),
        f.tree_sha256,
        state = if f.changed { "fetched" } else { "unchanged" }
    );
    if !pinned {
        println!("  unpinned: add that tree_sha256 to [[source]] {id} in the manifest");
    }
}

fn fetch_cmd(m: &Manifest, corpus: &Path, opts: &Options) -> ExitCode {
    let sources = match chosen_sources(m, opts) {
        Ok(s) => s,
        Err(code) => return code,
    };
    let mut failed = false;
    for src in &sources {
        match fetch::materialize(&opts.home, src, opts.offline) {
            Ok(f) => report_fetched(&f, m, &src.id),
            Err(e) => {
                eprintln!("capsaicin-corpus: source {}: {e}", src.id);
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::from(1)
    } else {
        validate(m, corpus, opts)
    }
}

fn verify_cmd(m: &Manifest, corpus: &Path, opts: &Options) -> ExitCode {
    let sources = match chosen_sources(m, opts) {
        Ok(s) => s,
        Err(code) => return code,
    };
    let mut failed = false;
    for src in &sources {
        match fetch::verify(&opts.home, src) {
            Ok(d) => println!("source {}: verified {d}", src.id),
            Err(e) => {
                eprintln!("capsaicin-corpus: source {}: {e}", src.id);
                failed = true;
            }
        }
    }
    for p in m.validate(corpus) {
        eprintln!("capsaicin-corpus: {p}");
        failed = true;
    }
    if failed {
        ExitCode::from(1)
    } else {
        println!("{} sources verified, manifest valid", sources.len());
        ExitCode::SUCCESS
    }
}

fn env_cmd(m: &Manifest, opts: &Options) -> ExitCode {
    for (name, dir) in run::pdk_env(m, &opts.home) {
        println!("export {name}=\"{}\"", dir.display());
    }
    ExitCode::SUCCESS
}

fn resolve(opts: &Options, corpus: &Path) -> Result<Oracle, ExitCode> {
    let workspace = corpus.parent().unwrap_or(Path::new("")).to_path_buf();
    let mut oracle = match run::resolve_oracle(opts.ngspice.as_deref(), &workspace, true) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("capsaicin-corpus: {e}");
            return Err(ExitCode::from(1));
        }
    };
    oracle.version = run::oracle_version(&oracle.path);
    println!(
        "oracle: {} ({}, pinned: {}, ngspice {})",
        oracle.path.display(),
        oracle.kind,
        if oracle.pinned_at(&workspace) {
            "yes"
        } else {
            "no"
        },
        oracle.version.as_deref().unwrap_or("unknown")
    );
    Ok(oracle)
}

fn print_report(report: &Report) {
    println!(
        "{:<34} {:<8} {:>8} {:>10} exit",
        "id", "status", "wall s", "raw bytes"
    );
    for d in &report.decks {
        println!(
            "{:<34} {:<8} {:>8.3} {:>10} {}",
            d.id,
            format!("{:?}", d.status).to_lowercase(),
            d.wall_s,
            d.raw_bytes,
            d.exit_code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "-".into())
        );
        if d.status != Status::Pass {
            let tail: Vec<&str> = d.log_tail.lines().collect();
            let start = tail.len().saturating_sub(8);
            for line in &tail[start..] {
                println!("    | {}", line.trim());
            }
        }
    }
    let count = |s: Status| report.decks.iter().filter(|d| d.status == s).count();
    println!(
        "{} passed, {} failed, {} timed out",
        count(Status::Pass),
        count(Status::Fail),
        count(Status::Timeout)
    );
}

fn run_cmd(m: &Manifest, corpus: &Path, opts: &Options) -> ExitCode {
    if let Err(code) = check_selectors(m, opts) {
        return code;
    }
    let oracle = match resolve(opts, corpus) {
        Ok(o) => o,
        Err(code) => return code,
    };
    let selection = run::selection(m, opts.pdk.as_deref(), &opts.only, opts.ci);
    let report = match run::run_all(&oracle, m, corpus, &opts.home, &selection) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("capsaicin-corpus: {e}");
            return ExitCode::from(1);
        }
    };
    print_report(&report);
    if let Some(path) = &opts.json {
        let write = fs::File::create(path)
            .and_then(|f| serde_json::to_writer_pretty(f, &report).map_err(std::io::Error::other));
        if let Err(e) = write {
            eprintln!("capsaicin-corpus: {}: {e}", path.display());
            return ExitCode::from(1);
        }
    }
    if report.ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn deck_file(m: &Manifest, d: &Deck, corpus: &Path, home: &Path) -> PathBuf {
    if d.is_vendored() {
        return corpus.join(&d.path);
    }
    let root = m.pdk(&d.pdk).map(|k| k.root.as_str()).unwrap_or("");
    match d.source.as_ref().and_then(|s| m.source(s)) {
        Some(s) => fetch::source_dir(home, s).join(root).join(&d.path),
        None => corpus.join(&d.path),
    }
}

fn size_cmd(m: &Manifest, corpus: &Path, opts: &Options) -> ExitCode {
    if let Err(code) = check_selectors(m, opts) {
        return code;
    }
    let oracle = match resolve(opts, corpus) {
        Ok(o) => o,
        Err(code) => return code,
    };
    let env = run::pdk_env(m, &opts.home);
    let mut stale = false;
    let mut failed = false;
    let mut updates: BTreeMap<String, Vec<(&'static str, String)>> = BTreeMap::new();
    for d in selected(m, opts) {
        let text = match run::prepare_run_dir(&opts.home, &d.id)
            .map_err(|e| e.to_string())
            .and_then(|dir| {
                run::expanded_listing(&oracle, &deck_file(m, d, corpus, &opts.home), &dir, &env)
                    .map_err(|e| e.to_string())
            }) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("capsaicin-corpus: {}: {e}", d.id);
                failed = true;
                continue;
            }
        };
        let counts = listing::parse_expanded_listing(&text);
        let note = if counts.devices == 0 {
            failed = true;
            " (no devices counted; inspect the listing)"
        } else if counts.devices as u32 != d.devices || counts.nodes as u32 != d.nodes {
            stale = true;
            " (the manifest says otherwise)"
        } else {
            ""
        };
        println!(
            "{:<34} devices = {:<5} nodes = {:<5}{note}",
            d.id, counts.devices, counts.nodes
        );
        if counts.devices > 0 && opts.write && d.is_vendored() {
            updates.insert(
                d.path.clone(),
                vec![
                    ("devices", counts.devices.to_string()),
                    ("nodes", counts.nodes.to_string()),
                ],
            );
        }
    }
    if opts.write {
        match rewrite_deck_fields(&opts.manifest, &updates) {
            Ok(n) => println!(
                "wrote devices and nodes for {} deck(s); {n} line(s) changed",
                updates.len()
            ),
            Err(e) => {
                eprintln!("capsaicin-corpus: {e}");
                return ExitCode::from(1);
            }
        }
    }
    if failed || (opts.check && stale) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// Rewrite `key = value` lines inside `[[deck]]` blocks, keyed by the block's
/// `path = "..."`, leaving every other line of the manifest byte for byte.
/// Returns how many lines changed.
fn rewrite_deck_fields(
    manifest_path: &Path,
    updates: &BTreeMap<String, Vec<(&'static str, String)>>,
) -> std::io::Result<usize> {
    let text = fs::read_to_string(manifest_path)?;
    let mut out: Vec<String> = Vec::with_capacity(text.lines().count() + 1);
    let mut changed = 0;
    let mut pending: Option<&Vec<(&'static str, String)>> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("[[") {
            pending = None;
        }
        if let Some(fields) = pending {
            if let Some((key, value)) = fields
                .iter()
                .find(|(k, _)| trimmed.starts_with(&format!("{k} = ")))
            {
                let fresh = format!("{}{key} = {value}", line.trim_end_matches(trimmed));
                changed += usize::from(fresh != line);
                out.push(fresh);
                continue;
            }
        }
        if let Some(fields) = trimmed
            .strip_prefix("path = ")
            .map(|p| p.trim_matches('"'))
            .and_then(|p| updates.get(p))
        {
            pending = Some(fields);
        }
        out.push(line.to_string());
    }
    let mut text = out.join("\n");
    text.push('\n');
    fs::write(manifest_path, text)?;
    Ok(changed)
}

fn pin_cmd(m: &Manifest, corpus: &Path, opts: &Options) -> ExitCode {
    let updates: BTreeMap<String, Vec<(&'static str, String)>> = m
        .deck
        .iter()
        .filter(|d| d.is_vendored())
        .filter_map(|d| {
            digest::sha256_file(&corpus.join(&d.path))
                .ok()
                .map(|h| (d.path.clone(), vec![("sha256", format!("\"{h}\""))]))
        })
        .collect();
    match rewrite_deck_fields(&opts.manifest, &updates) {
        Ok(updated) => println!(
            "pinned {} deck(s); {updated} digest(s) changed",
            updates.len()
        ),
        Err(e) => {
            eprintln!("capsaicin-corpus: {e}");
            return ExitCode::from(1);
        }
    }
    match load(opts) {
        Ok((fresh, corpus)) => validate(&fresh, &corpus, opts),
        Err(code) => code,
    }
}

fn main() -> ExitCode {
    let (command, opts) = match parse_args() {
        Ok(x) => x,
        Err(code) => return code,
    };
    let (m, corpus) = match load(&opts) {
        Ok(x) => x,
        Err(code) => return code,
    };
    match command.as_str() {
        "validate" => validate(&m, &corpus, &opts),
        "list" => list(&m, &opts),
        "fetch" => fetch_cmd(&m, &corpus, &opts),
        "verify" => verify_cmd(&m, &corpus, &opts),
        "env" => env_cmd(&m, &opts),
        "run" => run_cmd(&m, &corpus, &opts),
        "size" => size_cmd(&m, &corpus, &opts),
        "pin" => pin_cmd(&m, &corpus, &opts),
        other => usage(&format!("unknown command {other}")),
    }
}
