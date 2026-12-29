//! Reads a diode oracle deck into the circuit and the block it describes, so
//! that the circuit solved here is the one the oracle ran.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use capsaicin::diode::{DiodeBlock, Environment, Instance, Model};
use capsaicin::mna::{Ac, Assembly, Circuit};
use capsaicin::transient::{Sources, Tran, Waveform};
use capsaicin_modelcard::expr::{Expr, Scope};
use capsaicin_modelcard::{Library, LibraryBuilder};
use capsaicin_netlist::parse_number;

pub fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/diode_decks")
}

/// A deck as the oracle read it, built here.
pub struct Deck {
    pub assembly: Assembly,
    pub block: DiodeBlock,
    /// The nonlinear instance of each lane.
    pub instances: Vec<usize>,
    /// The voltage sources' names, in deck order.
    pub sources: Vec<String>,
    /// The DC value of each.
    pub volts: Vec<f64>,
    /// The frequencies of the `* freq:` line.
    pub frequencies: Vec<f64>,
    pub tran: Option<(Tran, Sources)>,
    /// The anode side of each lane's bottom junction: the internal node of a
    /// lane with series resistance, the anode otherwise.
    pub junctions: Vec<String>,
    /// Each lane's card and instance line.
    pub lanes: Vec<(Model, Instance)>,
}

/// The globals of a PDK library, read by the names a card's expressions use.
struct Globals<'a>(Option<&'a Library>);

impl Scope for Globals<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        self.0?.global(name)
    }
}

fn number(text: &str, library: Option<&Library>) -> f64 {
    let text = text.trim_matches('\'');
    if let Some(value) = parse_number(text) {
        return value;
    }
    let expression = Expr::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    expression
        .eval(&Globals(library))
        .unwrap_or_else(|e| panic!("{text}: {e}"))
        .number
}

/// The logical lines of a card file: comments dropped, `+` lines joined.
fn lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = raw.split(" $").next().unwrap().trim();
        if line.is_empty() || line.starts_with('*') || line.starts_with('$') {
            continue;
        }
        match (line.strip_prefix('+'), lines.last_mut()) {
            (Some(rest), Some(last)) => {
                last.push(' ');
                last.push_str(rest);
            }
            _ => lines.push(line.to_owned()),
        }
    }
    lines
}

/// `name=value` pairs; a quoted value may hold spaces.
fn pairs(text: &str) -> Vec<(String, String)> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    for c in text.replace(" =", "=").replace("= ", "=").chars() {
        quoted ^= c == '\'';
        if !quoted && (c.is_whitespace() || c == '(' || c == ')') {
            fields.push(std::mem::take(&mut field));
        } else {
            field.push(c);
        }
    }
    fields.push(field);
    fields
        .iter()
        .filter(|f| !f.is_empty())
        .map(|f| {
            let (name, value) = f.split_once('=').unwrap_or_else(|| panic!("{f} in {text}"));
            (name.to_ascii_lowercase(), value.to_owned())
        })
        .collect()
}

/// The text after `.model <name> d` when `line` is that card.
fn card(line: &str) -> Option<(String, &str)> {
    let (keyword, rest) = line.split_once(char::is_whitespace)?;
    if !keyword.eq_ignore_ascii_case(".model") {
        return None;
    }
    let (name, rest) = rest.trim().split_once(char::is_whitespace)?;
    let rest = rest.trim();
    let after = rest.strip_prefix('d').or_else(|| rest.strip_prefix('D'))?;
    (after.is_empty() || after.starts_with([' ', '(', '\t']))
        .then(|| (name.to_ascii_lowercase(), after))
}

/// `$CAPSAICIN_PDK_<ID>/rest` with the variable read, or the variable's name
/// when it is unset.
fn pdk_path(text: &str) -> Result<PathBuf, String> {
    let text = text.trim_matches('"');
    let rest = text.strip_prefix('$').expect("a $CAPSAICIN_PDK_ path");
    let (variable, rest) = rest.split_once('/').expect("a path under the variable");
    match std::env::var_os(variable) {
        Some(root) => Ok(Path::new(&root).join(rest)),
        None => Err(variable.to_owned()),
    }
}

fn waveform(fields: &[&str], tran: &Tran) -> Option<Waveform> {
    let text = fields.join(" ").replace(['(', ')'], " ");
    let mut words = text.split_whitespace();
    let kind = words.next()?.to_ascii_lowercase();
    let v: Vec<f64> = words.map(|w| number(w, None)).collect();
    let optional = |k: usize| v.get(k).copied();
    let wave = match kind.as_str() {
        "sin" => Waveform::sin(v[0], v[1], optional(2), optional(3), None, None, tran.tstop),
        "pulse" => Waveform::pulse(
            v[0],
            v[1],
            optional(2),
            optional(3),
            optional(4),
            optional(5),
            optional(6),
            tran.tstep,
            tran.tstop,
        ),
        _ => return None,
    };
    Some(wave.unwrap())
}

/// Builds the deck at `path`. `Err` names the PDK variable a deck needs and
/// the environment does not set.
pub fn read(path: &Path) -> Result<Deck, String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let frequencies = text
        .lines()
        .find_map(|l| l.strip_prefix("* freq:"))
        .map(|l| l.split_whitespace().map(|f| number(f, None)).collect())
        .unwrap_or_default();
    let lines = lines(&text);

    let mut environment = Environment::default();
    let mut tran = None;
    let mut options = [1e-3, 1e-6, 1e-12];
    let mut files: Vec<(PathBuf, Option<String>)> = Vec::new();
    for line in &lines {
        let fields: Vec<&str> = line.split_whitespace().collect();
        match fields[0].to_ascii_lowercase().as_str() {
            ".temp" => environment.temperature = number(fields[1], None),
            ".options" => {
                for (name, value) in pairs(&line[fields[0].len()..]) {
                    let value = number(&value, None);
                    match name.as_str() {
                        "tnom" => environment.nominal = value,
                        "reltol" => options[0] = value,
                        "vntol" => options[1] = value,
                        "abstol" => options[2] = value,
                        other => panic!("option {other}"),
                    }
                }
            }
            ".include" => files.push((pdk_path(fields[1])?, None)),
            ".lib" => files.push((pdk_path(fields[1])?, Some(fields[2].to_owned()))),
            ".tran" => {
                let mut card = Tran::new(number(fields[1], None), number(fields[2], None));
                card.tmax = fields.get(4).map(|t| number(t, None));
                tran = Some(card);
            }
            _ => {}
        }
    }
    let library = (!files.is_empty()).then(|| {
        files
            .iter()
            .fold(
                LibraryBuilder::new(),
                |builder, (file, section)| match section {
                    Some(section) => builder.lib_section(file, section.clone()),
                    None => builder.include(file),
                },
            )
            .load()
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    });

    let mut models = BTreeMap::new();
    let mut read_card = |name: String, rest: &str| {
        let values: Vec<(String, f64)> = pairs(rest)
            .into_iter()
            .map(|(n, v)| (n, number(&v, library.as_ref())))
            .collect();
        let model = Model::new(values.iter().map(|(n, v)| (n.as_str(), *v)))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        models.insert(name, model);
    };
    // Cards of the PDK files, only those a diode of the deck names.
    let wanted: Vec<String> = lines
        .iter()
        .filter(|l| l.starts_with(['d', 'D']))
        .map(|l| l.split_whitespace().nth(3).unwrap().to_ascii_lowercase())
        .collect();
    for (file, _) in &files {
        let text = std::fs::read_to_string(file).unwrap();
        for line in self::lines(&text) {
            if let Some((name, rest)) = card(&line) {
                if wanted.contains(&name) {
                    read_card(name, rest);
                }
            }
        }
    }
    for line in &lines {
        if let Some((name, rest)) = card(line) {
            read_card(name, rest);
        }
    }

    let mut circuit = Circuit::new();
    let mut sources = Vec::new();
    let mut volts = Vec::new();
    let mut waveforms = Vec::new();
    let mut diodes = Vec::new();
    for line in &lines {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let name = fields[0].to_ascii_lowercase();
        match name.chars().next().unwrap() {
            'v' => {
                let (dc, rest) = match fields[3].eq_ignore_ascii_case("dc") {
                    true => (number(fields[4], None), &fields[5..]),
                    false => (0.0, &fields[3..]),
                };
                match rest.first() {
                    Some(word) if word.eq_ignore_ascii_case("ac") => {
                        circuit.voltage_source_ac(&name, fields[1], fields[2], dc, Ac::ONE);
                    }
                    first => {
                        if first.is_some() {
                            let card = tran.as_ref().expect("a waveform needs .tran");
                            let wave = waveform(rest, card).expect("a waveform");
                            waveforms.push((name.clone(), wave));
                        }
                        circuit.voltage_source(&name, fields[1], fields[2], dc);
                    }
                }
                sources.push(name);
                volts.push(dc);
            }
            'r' => {
                circuit.resistor(&name, fields[1], fields[2], number(fields[3], None));
            }
            'c' => {
                circuit.capacitor(&name, fields[1], fields[2], number(fields[3], None));
            }
            'd' => {
                let values: Vec<(String, f64)> = pairs(&fields[4..].join(" "))
                    .into_iter()
                    .map(|(n, v)| (n, number(&v, None)))
                    .collect();
                let instance = Instance::new(values.iter().map(|(n, v)| (n.as_str(), *v)))
                    .unwrap_or_else(|e| panic!("{name}: {e}"));
                let model = models[&fields[3].to_ascii_lowercase()].clone();
                diodes.push((name, fields[1], fields[2], model, instance));
            }
            '.' => {}
            _ => panic!("{}: cannot read {line}", path.display()),
        }
    }
    let lanes: Vec<(Model, Instance)> = diodes
        .iter()
        .map(|(_, _, _, model, instance)| (model.clone(), instance.clone()))
        .collect();
    let block = block(&lanes, environment);
    let internal: Vec<String> = diodes.iter().map(|d| format!("{}#internal", d.0)).collect();
    let mut junctions = Vec::new();
    for (lane, (name, anode, cathode, _, _)) in diodes.iter().enumerate() {
        let nodes = block.connections(lane, anode, cathode, &internal[lane]);
        junctions.push(nodes[2].clone());
        circuit.nonlinear(name, nodes);
    }
    let assembly = circuit.assemble().unwrap();
    let instances = diodes
        .iter()
        .map(|d| assembly.nonlinear.find(&d.0).unwrap())
        .collect();
    let tran = tran.map(|mut card| {
        [card.reltol, card.vntol, card.abstol] = options;
        (card, Sources::new(waveforms))
    });
    Ok(Deck {
        assembly,
        block,
        instances,
        sources,
        volts,
        frequencies,
        tran,
        junctions,
        lanes,
    })
}

pub fn block(lanes: &[(Model, Instance)], environment: Environment) -> DiodeBlock {
    let lanes: Vec<(&Model, &Instance)> = lanes.iter().map(|(m, i)| (m, i)).collect();
    DiodeBlock::new(&lanes, environment).unwrap()
}
