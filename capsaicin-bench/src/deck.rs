//! Deriving one deck per variant from a benchmark deck, its hooks and the
//! variant's bindings, and the two forms the reference arrangements run.
//!
//! A benchmark deck is a valid ngspice deck that runs on its own. The lines a
//! sweep rewrites are its hooks: the `.lib` line that selects a section of the
//! swept library, the `.temp` line, and a `.param` token per swept parameter.
//! Its `.meas` cards are the figures of merit every variant reports. The deck
//! carries no `.control` block: the runner supplies it.

use std::path::{Path, PathBuf};

use crate::job::{Axis, Job, Variant};

/// The lines of a deck a job rewrites, and its figures of merit.
#[derive(Debug, Clone, PartialEq)]
pub struct Hooks {
    /// The `.lib` line of the swept library: its path as written and the line.
    pub lib: Option<(String, usize)>,
    /// The `.temp` line.
    pub temp: Option<usize>,
    /// Each swept parameter and the `.param` line that defines it.
    pub params: Vec<(String, usize)>,
    /// The `.meas` cards, in deck order.
    pub measures: Vec<Measure>,
    /// The lines the `.meas` cards are on.
    measure_lines: Vec<usize>,
}

/// One figure of merit: the vector its value lands in, and the `meas` command
/// of the control language that evaluates it on the plot that `run` produced.
#[derive(Debug, Clone, PartialEq)]
pub struct Measure {
    pub name: String,
    pub command: String,
}

/// What the driver deck does to reach a variant.
#[derive(Debug, Clone, PartialEq)]
pub enum DriverEntry {
    /// Load the variant's body with `source`: the library is read again.
    Source { variant: Variant, path: PathBuf },
    /// Stay on the loaded body and `reset` into the variant. Only a seed can
    /// change this way: `reset` evaluates the deck's random draws again and
    /// reads nothing else.
    Reset { variant: Variant },
}

/// Find the hooks a job needs in a deck.
pub fn hooks(deck: &str, job: &Job) -> Result<Hooks, String> {
    let mut found = Hooks {
        lib: None,
        temp: None,
        params: Vec::new(),
        measures: Vec::new(),
        measure_lines: Vec::new(),
    };
    let param_names = job.param_names();
    let sweeps_temp = job.axes.iter().any(|axis| matches!(axis, Axis::Temp(_)));
    for (index, line) in deck.lines().enumerate() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let Some(card) = tokens.first().map(|card| card.to_ascii_lowercase()) else {
            continue;
        };
        let bad = |what: &str| format!("line {}: {what}", index + 1);
        match card.as_str() {
            ".control" => {
                return Err(bad(
                    "the deck carries a .control block; the runner supplies it",
                ));
            }
            ".lib" if tokens.len() >= 3 && job.lib_file().is_some() => {
                if file_name(tokens[1]) != file_name(job.lib_file().unwrap_or_default()) {
                    continue;
                }
                if found.lib.is_some() {
                    return Err(bad("two .lib lines name the swept library"));
                }
                found.lib = Some((tokens[1].to_owned(), index));
            }
            ".temp" if tokens.len() >= 2 && sweeps_temp => {
                if found.temp.replace(index).is_some() {
                    return Err(bad("two .temp lines"));
                }
            }
            ".param" => {
                for token in &tokens[1..] {
                    let Some((name, _)) = token.split_once('=') else {
                        continue;
                    };
                    let Some(wanted) = param_names
                        .iter()
                        .find(|wanted| wanted.eq_ignore_ascii_case(name))
                    else {
                        continue;
                    };
                    if found.params.iter().any(|(seen, _)| seen == wanted) {
                        return Err(bad(&format!("two .param lines define {wanted}")));
                    }
                    found.params.push((wanted.to_string(), index));
                }
            }
            ".meas" | ".measure" if tokens.len() >= 3 => {
                let rest = line[offset_of(line, tokens[0])..].trim_start();
                found.measures.push(Measure {
                    name: tokens[2].to_owned(),
                    command: format!("meas {rest}"),
                });
                found.measure_lines.push(index);
            }
            _ => {}
        }
    }
    if let (Some(file), None) = (job.lib_file(), &found.lib) {
        return Err(format!("no .lib line names {file}"));
    }
    if sweeps_temp && found.temp.is_none() {
        return Err("no .temp line to sweep: the deck needs one".to_owned());
    }
    for name in &param_names {
        if !found.params.iter().any(|(seen, _)| seen == name) {
            return Err(format!("no .param line defines {name}"));
        }
    }
    if found.measures.is_empty() {
        return Err("no .meas cards: the deck must say what each variant reports".to_owned());
    }
    Ok(found)
}

/// The deck of one variant: its hooks bound and the `.lib` path made
/// absolute against `deck_dir`. Its `.meas` cards are removed, since the
/// control block measures instead; `with_measures` keeps them, for a deck
/// that runs on its own.
pub fn body(deck: &str, hooks: &Hooks, variant: &Variant, deck_dir: &Path) -> String {
    body_with_measures(deck, hooks, variant, deck_dir, false)
}

/// [`body`] with the `.meas` cards kept.
pub fn body_with_measures(
    deck: &str,
    hooks: &Hooks,
    variant: &Variant,
    deck_dir: &Path,
    with_measures: bool,
) -> String {
    let mut out = String::with_capacity(deck.len());
    for (index, line) in deck.lines().enumerate() {
        if !with_measures && hooks.measure_lines.contains(&index) {
            continue;
        }
        let mut line = line.to_owned();
        if hooks.temp == Some(index) {
            if let Some(temp) = &variant.temp {
                line = rewrite_token(&line, 1, temp);
            }
        }
        if let Some((path, at)) = &hooks.lib {
            if *at == index {
                let path = absolute(path, deck_dir);
                line = rewrite_token(&line, 1, &path.to_string_lossy());
                if let Some(corner) = &variant.corner {
                    line = rewrite_token(&line, 2, corner);
                }
            }
        }
        for (name, at) in &hooks.params {
            if *at != index {
                continue;
            }
            if let Some((_, value)) = variant.params.iter().find(|(swept, _)| swept == name) {
                line = replace_param(&line, name, &format!("{name}={value}"));
            }
        }
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// The deck of one variant run by its own process: the body, then a control
/// block that seeds the run, runs it and prints one `VARIANT` line.
pub fn process_deck(body: &str, hooks: &Hooks, variant: &Variant) -> String {
    let mut commands = Vec::new();
    commands.extend(reach(variant));
    commands.push("run".to_owned());
    commands.extend(measure_commands(hooks));
    commands.push(echo_command(variant, hooks));
    commands.push("quit".to_owned());
    with_control(body, &commands)
}

/// The deck of one process that runs every variant in its control language.
pub fn driver(entries: &[DriverEntry], hooks: &Hooks) -> String {
    let mut commands = Vec::new();
    for entry in entries {
        match entry {
            DriverEntry::Source { path, .. } => {
                commands.push(format!("source {}", path.display()));
            }
            DriverEntry::Reset { .. } => {}
        }
        commands.extend(reach(entry.variant()));
        commands.push("run".to_owned());
        commands.extend(measure_commands(hooks));
        commands.push(echo_command(entry.variant(), hooks));
    }
    commands.push("quit".to_owned());
    with_control(
        "* capsaicin-bench: every variant of the job in one ngspice process\n.end\n",
        &commands,
    )
}

impl DriverEntry {
    /// The variant the entry reaches.
    pub fn variant(&self) -> &Variant {
        match self {
            DriverEntry::Source { variant, .. } | DriverEntry::Reset { variant } => variant,
        }
    }
}

/// Where the second token of a line starts: past the card and the space
/// after it.
fn offset_of(line: &str, card: &str) -> usize {
    line.find(card).unwrap_or(0) + card.len()
}

/// The line with the token at `position` replaced; tokens are joined by one
/// space.
fn rewrite_token(line: &str, position: usize, replacement: &str) -> String {
    line.split_whitespace()
        .enumerate()
        .map(|(index, token)| {
            if index == position {
                replacement
            } else {
                token
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The line with the `name=<value>` token replaced by `token`.
fn replace_param(line: &str, name: &str, token: &str) -> String {
    line.split_whitespace()
        .map(|token_| {
            if token_
                .split_once('=')
                .is_some_and(|(key, _)| key.eq_ignore_ascii_case(name))
            {
                token
            } else {
                token_
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn absolute(path: &str, dir: &Path) -> PathBuf {
    let path = Path::new(path);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        dir.join(path)
    }
}

fn file_name(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
}

/// Seed the sample and `reset`, so that a sample is a function of its seed
/// alone: `setseed` takes effect at the `reset` that follows it, and a fresh
/// process and a loop then draw the same sample.
fn reach(variant: &Variant) -> Vec<String> {
    let mut commands = Vec::new();
    if let Some(seed) = variant.seed {
        commands.push(format!("setseed {seed}"));
    }
    commands.push("reset".to_owned());
    commands
}

fn measure_commands(hooks: &Hooks) -> Vec<String> {
    hooks
        .measures
        .iter()
        .map(|measure| measure.command.clone())
        .collect()
}

fn echo_command(variant: &Variant, hooks: &Hooks) -> String {
    let values: Vec<String> = hooks
        .measures
        .iter()
        .map(|measure| format!("$&{}", measure.name))
        .collect();
    format!("echo VARIANT {} {}", variant.id, values.join(" "))
}

/// The text with a `.control` block holding `commands`, before the final
/// `.end`, or appended when the deck has none.
fn with_control(text: &str, commands: &[String]) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let end = lines
        .iter()
        .rposition(|line| line.trim().eq_ignore_ascii_case(".end"))
        .unwrap_or(lines.len());
    let mut block = vec![".control".to_owned()];
    block.extend(commands.iter().cloned());
    block.push(".endc".to_owned());
    for (offset, line) in block.into_iter().enumerate() {
        lines.insert(end + offset, line);
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}
