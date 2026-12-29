//! Reads a bipolar oracle deck into the circuit and the blocks it describes,
//! so that the circuit solved here is the one the oracle ran.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use capsaicin::bjt::{BjtBlock, Environment, Instance, Model, Polarity};
use capsaicin::mna::{Ac, Assembly, Circuit};
use capsaicin::transient::{Sources, Tran, Waveform};
use capsaicin_modelcard::expr::{Expr, Scope};
use capsaicin_modelcard::{Library, LibraryBuilder};
use capsaicin_netlist::parse_number;

pub fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bjt_decks")
}

/// A deck as the oracle read it, built here.
pub struct Deck {
    pub assembly: Assembly,
    /// One block per polarity and `subs`, with the nonlinear instance of
    /// each of its lanes.
    pub blocks: Vec<(BjtBlock, Vec<usize>)>,
    /// The voltage sources' names, in deck order.
    pub sources: Vec<String>,
    /// The DC value of each.
    #[allow(dead_code)]
    pub volts: Vec<f64>,
    /// The frequencies of the `* freq:` line.
    pub frequencies: Vec<f64>,
    pub tran: Option<(Tran, Sources)>,
    /// The deck's `.options gmin`.
    pub gmin: Option<f64>,
}

/// A card's expressions read the subcircuit's parameters, then the
/// library's globals.
struct Names<'a> {
    local: &'a HashMap<String, f64>,
    library: Option<&'a Library>,
}

impl Scope for Names<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        let lower = name.to_ascii_lowercase();
        self.local
            .get(&lower)
            .copied()
            .or_else(|| self.library?.global(&lower))
    }
}

fn number(text: &str, names: &Names) -> f64 {
    let text = text.trim_matches(|c| c == '\'' || c == '{' || c == '}');
    if let Some(value) = parse_number(text) {
        return value;
    }
    let expression = Expr::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    expression
        .eval(names)
        .unwrap_or_else(|e| panic!("{text}: {e}"))
        .number
}

fn plain(text: &str) -> f64 {
    number(
        text,
        &Names {
            local: &HashMap::new(),
            library: None,
        },
    )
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

/// The fields of a line; a quoted or braced value may hold spaces.
fn fields(text: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut depth = 0i32;
    let mut quoted = false;
    let mut text = text.to_owned();
    while text.contains(" =") || text.contains("= ") {
        text = text.replace(" =", "=").replace("= ", "=");
    }
    for c in text.chars() {
        match c {
            '\'' => quoted = !quoted,
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        let separator = c.is_whitespace() || c == '(' || c == ')';
        if !quoted && depth == 0 && separator {
            fields.push(std::mem::take(&mut field));
        } else {
            field.push(c);
        }
    }
    fields.push(field);
    fields.retain(|f| !f.is_empty());
    fields
}

/// The `name=value` fields.
fn pairs<'a>(fields: impl IntoIterator<Item = &'a String>) -> Vec<(String, String)> {
    fields
        .into_iter()
        .filter_map(|f| f.split_once('='))
        .map(|(n, v)| (n.to_ascii_lowercase(), v.to_owned()))
        .collect()
}

/// A `.model <name> npn|pnp` line: the name, the polarity and the parameters.
fn card(line: &str) -> Option<(String, Polarity, Pairs)> {
    let words = fields(line);
    if words.len() < 3 || !words[0].eq_ignore_ascii_case(".model") {
        return None;
    }
    let polarity = match words[2].to_ascii_lowercase().as_str() {
        "npn" => Polarity::Npn,
        "pnp" => Polarity::Pnp,
        _ => return None,
    };
    Some((words[1].to_ascii_lowercase(), polarity, pairs(&words[3..])))
}

/// The parameters of a card or a line, as written.
type Pairs = Vec<(String, String)>;

/// A subcircuit that wraps one transistor.
struct Wrapper {
    ports: Vec<String>,
    params: Vec<(String, String)>,
    /// The fields of its `q` line.
    transistor: Vec<String>,
    card: (Polarity, Vec<(String, String)>),
}

fn wrapper(files: &[(PathBuf, Option<String>)], name: &str) -> Wrapper {
    let mut files: Vec<PathBuf> = files.iter().map(|(file, _)| file.clone()).collect();
    let mut next = 0;
    while next < files.len() {
        let file = files[next].clone();
        next += 1;
        let text = String::from_utf8_lossy(&std::fs::read(&file).unwrap()).into_owned();
        // The files it includes are searched too.
        for line in lines(&text) {
            let words = fields(&line);
            if words[0].eq_ignore_ascii_case(".include") {
                let included = file.parent().unwrap().join(words[1].trim_matches('"'));
                if !files.contains(&included) {
                    files.push(included);
                }
            }
        }
        let mut inside = false;
        let mut ports = Vec::new();
        let mut params = Vec::new();
        let mut transistor = Vec::new();
        let mut found = None;
        for line in lines(&text) {
            let words = fields(&line);
            let keyword = words[0].to_ascii_lowercase();
            if keyword == ".subckt" && words[1].eq_ignore_ascii_case(name) {
                inside = true;
                ports = words[2..]
                    .iter()
                    .take_while(|w| !w.contains('='))
                    .cloned()
                    .collect();
                params.extend(pairs(&words[2..]));
            } else if !inside {
            } else if keyword == ".ends" {
                return Wrapper {
                    ports,
                    params,
                    transistor,
                    card: found.expect("a bipolar card in the subcircuit"),
                };
            } else if keyword == ".param" {
                params.extend(pairs(&words[1..]));
            } else if keyword.starts_with('q') {
                transistor = words;
            } else if let Some((_, polarity, values)) = card(&line) {
                found = Some((polarity, values));
            }
        }
    }
    panic!("no subcircuit {name}")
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

fn waveform(fields: &[String], tran: &Tran) -> Waveform {
    let kind = fields[0].to_ascii_lowercase();
    let v: Vec<f64> = fields[1..].iter().map(|w| plain(w)).collect();
    let optional = |k: usize| v.get(k).copied();
    assert_eq!(kind, "pulse", "waveform {kind}");
    Waveform::pulse(
        v[0],
        v[1],
        optional(2),
        optional(3),
        optional(4),
        optional(5),
        optional(6),
        tran.tstep,
        tran.tstop,
    )
    .unwrap()
}

/// One transistor of the deck.
struct Device {
    name: String,
    /// Collector, base, emitter and substrate.
    nodes: [String; 4],
    model: Model,
    instance: Instance,
}

fn build(
    name: &str,
    polarity: Polarity,
    values: &[(String, String)],
    names: &Names,
    instance: &[(String, f64)],
) -> (Model, Instance) {
    let values: Vec<(&str, f64)> = values
        .iter()
        .map(|(n, v)| (n.as_str(), number(v, names)))
        .collect();
    let model = Model::new(polarity, values).unwrap_or_else(|e| panic!("{name}: {e}"));
    let instance = Instance::new(instance.iter().map(|(n, v)| (n.as_str(), *v)))
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    (model, instance)
}

/// Builds the deck at `path`. `Err` names the PDK variable a deck needs and
/// the environment does not set.
pub fn read(path: &Path) -> Result<Deck, String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    // The 11 V wrapper contains other devices. Probe its NPN in isolation.
    let text = if let Some(line) = text.lines().find(|line| line.starts_with("* npn-card: ")) {
        let card = pdk_path(line.trim_start_matches("* npn-card: "))?;
        let result = std::process::Command::new("bash")
            .arg(decks_dir().join("npn_card.sh"))
            .arg(card)
            .output()
            .unwrap();
        assert!(result.status.success(), "{line}: expected one NPN card");
        text.replace(line, &String::from_utf8(result.stdout).unwrap())
    } else {
        text
    };
    read_text(&path.display().to_string(), &text)
}

/// [`read`] for the text of a deck.
pub fn read_text(path: &str, text: &str) -> Result<Deck, String> {
    let frequencies = text
        .lines()
        .find_map(|l| l.strip_prefix("* freq:"))
        .map(|l| l.split_whitespace().map(plain).collect())
        .unwrap_or_default();
    let lines = lines(text);

    let mut environment = Environment::default();
    let mut tran: Option<Tran> = None;
    let mut options = [1e-3, 1e-6, 1e-12];
    let mut gmin = None;
    let mut files: Vec<(PathBuf, Option<String>)> = Vec::new();
    for line in &lines {
        let words = fields(line);
        match words[0].to_ascii_lowercase().as_str() {
            ".temp" => environment.temperature = plain(&words[1]),
            ".options" => {
                for (name, value) in pairs(&words[1..]) {
                    let value = plain(&value);
                    match name.as_str() {
                        "tnom" => environment.nominal = value,
                        "reltol" => options[0] = value,
                        "vntol" => options[1] = value,
                        "abstol" => options[2] = value,
                        "gmin" => gmin = Some(value),
                        other => panic!("option {other}"),
                    }
                }
            }
            ".include" => files.push((pdk_path(&words[1])?, None)),
            ".lib" => files.push((pdk_path(&words[1])?, Some(words[2].clone()))),
            ".tran" => {
                let mut card = Tran::new(plain(&words[1]), plain(&words[2]));
                card.tmax = words.get(4).map(|t| plain(t));
                tran = Some(card);
            }
            _ => {}
        }
    }
    // The deck's own `.param` lines join the library's.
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
            .unwrap_or_else(|e| panic!("{path}: {e}"))
    });
    let mut deck_params = HashMap::new();
    for line in &lines {
        let words = fields(line);
        if words[0].eq_ignore_ascii_case(".param") {
            for (name, value) in pairs(&words[1..]) {
                deck_params.insert(name, plain(&value));
            }
        }
    }

    let mut cards = BTreeMap::new();
    for line in &lines {
        if let Some((name, polarity, values)) = card(line) {
            cards.insert(name, (polarity, values));
        }
    }

    let mut circuit = Circuit::new();
    let mut sources = Vec::new();
    let mut volts = Vec::new();
    let mut waveforms = Vec::new();
    let mut devices: Vec<Device> = Vec::new();
    for line in &lines {
        let words = fields(line);
        let name = words[0].to_ascii_lowercase();
        let top = Names {
            local: &deck_params,
            library: library.as_ref(),
        };
        match name.chars().next().unwrap() {
            'v' => {
                let (dc, rest) = match words[3].eq_ignore_ascii_case("dc") {
                    true => (plain(&words[4]), &words[5..]),
                    false => (0.0, &words[3..]),
                };
                match rest.first() {
                    Some(word) if word.eq_ignore_ascii_case("ac") && plain(&rest[1]) == 0.0 => {
                        circuit.voltage_source(&name, &words[1], &words[2], dc);
                    }
                    Some(word) if word.eq_ignore_ascii_case("ac") => {
                        circuit.voltage_source_ac(&name, &words[1], &words[2], dc, Ac::ONE);
                    }
                    first => {
                        if first.is_some() {
                            let card = tran.as_ref().expect("a waveform needs .tran");
                            waveforms.push((name.clone(), waveform(rest, card)));
                        }
                        circuit.voltage_source(&name, &words[1], &words[2], dc);
                    }
                }
                sources.push(name);
                volts.push(dc);
            }
            'r' => {
                circuit.resistor(&name, &words[1], &words[2], plain(&words[3]));
            }
            'c' => {
                circuit.capacitor(&name, &words[1], &words[2], plain(&words[3]));
            }
            'q' => {
                // `q c b e [s] model [name=value]`.
                let positional = words[1..].iter().take_while(|w| !w.contains('=')).count();
                let model = words[positional].to_ascii_lowercase();
                let substrate = if positional == 5 { &words[4] } else { "0" };
                let instance: Vec<(String, f64)> = pairs(&words[positional + 1..])
                    .into_iter()
                    .map(|(n, v)| (n, plain(&v)))
                    .collect();
                let (polarity, values) = &cards[&model];
                let (model, instance) = build(&name, *polarity, values, &top, &instance);
                devices.push(Device {
                    nodes: [&words[1], &words[2], &words[3], substrate].map(str::to_owned),
                    name,
                    model,
                    instance,
                });
            }
            'x' => {
                // `x node... subcircuit [name=value]`, one transistor inside.
                let positional = words[1..].iter().take_while(|w| !w.contains('=')).count();
                let wrap = wrapper(&files, &words[positional]);
                let nodes = &words[1..positional];
                assert_eq!(nodes.len(), wrap.ports.len(), "{line}");
                let mut local = deck_params.clone();
                let given: HashMap<String, f64> = pairs(&words[positional + 1..])
                    .into_iter()
                    .map(|(n, v)| (n, plain(&v)))
                    .collect();
                for (param, value) in &wrap.params {
                    let value = given.get(param).copied().unwrap_or_else(|| {
                        number(
                            value,
                            &Names {
                                local: &local,
                                library: library.as_ref(),
                            },
                        )
                    });
                    local.insert(param.clone(), value);
                }
                let names = Names {
                    local: &local,
                    library: library.as_ref(),
                };
                // The `q` line inside: its nodes are the ports, its `area`
                // and `dtemp` may read the parameters.
                let inner = &wrap.transistor;
                let count = inner[1..].iter().take_while(|w| !w.contains('=')).count();
                let outer = |port: &str| {
                    let k = wrap.ports.iter().position(|p| p.eq_ignore_ascii_case(port));
                    nodes[k.expect("a port")].clone()
                };
                let substrate = if count == 5 {
                    outer(&inner[4])
                } else {
                    "0".to_owned()
                };
                let instance: Vec<(String, f64)> = pairs(&inner[count + 1..])
                    .into_iter()
                    .map(|(n, v)| (n, number(&v, &names)))
                    .collect();
                let (model, instance) = build(&name, wrap.card.0, &wrap.card.1, &names, &instance);
                devices.push(Device {
                    nodes: [
                        outer(&inner[1]),
                        outer(&inner[2]),
                        outer(&inner[3]),
                        substrate,
                    ],
                    name,
                    model,
                    instance,
                });
            }
            '.' => {}
            _ => panic!("{path}: cannot read {line}"),
        }
    }

    let mut groups: BTreeMap<(bool, Option<i8>), Vec<usize>> = BTreeMap::new();
    for (k, device) in devices.iter().enumerate() {
        let shape = (
            device.model.polarity() == Polarity::Pnp,
            device.model.get("subs").map(|s| s as i8),
        );
        groups.entry(shape).or_default().push(k);
    }
    let mut blocks = Vec::new();
    for group in groups.values() {
        let lanes: Vec<(&Model, &Instance)> = group
            .iter()
            .map(|&k| (&devices[k].model, &devices[k].instance))
            .collect();
        let block = BjtBlock::new(&lanes, environment).unwrap_or_else(|e| panic!("{path}: {e}"));
        for (lane, &k) in group.iter().enumerate() {
            let device = &devices[k];
            let internal = ["c", "b", "e"].map(|t| format!("{}#{t}", device.name));
            let [c, b, e, s] = &device.nodes;
            circuit.nonlinear(
                &device.name,
                block.connections(
                    lane,
                    [c, b, e, s],
                    [&internal[0], &internal[1], &internal[2]],
                ),
            );
        }
        blocks.push((block, group.clone()));
    }
    let assembly = circuit.assemble().unwrap();
    for (_, group) in &mut blocks {
        for k in group {
            *k = assembly.nonlinear.find(&devices[*k].name).unwrap();
        }
    }
    let tran = tran.map(|mut card| {
        [card.reltol, card.vntol, card.abstol] = options;
        (card, Sources::new(waveforms))
    });
    Ok(Deck {
        assembly,
        blocks,
        sources,
        volts,
        frequencies,
        tran,
        gmin,
    })
}
