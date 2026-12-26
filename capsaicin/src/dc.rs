//! Operating points and source sweeps of linear SPICE decks.
//!
//! ```
//! let deck = capsaicin_netlist::parse_str(
//!     "Divider\nV1 in 0 5\nR1 in out 1k\nR2 out 0 1k\n.dc V1 0 2 1\n.save v(out)\n",
//! )?;
//! let plots = capsaicin::dc::run(&deck)?;
//! assert_eq!(plots[0].signal("v(out)").unwrap(), [0., 0.5, 1.]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use crate::mna::{Assembly, BuildError, Circuit, Element};
use crate::newton::{OperatingPoint, Options, Reason, SparseSolver};
use capsaicin_netlist::{Analysis, DcSweep, Deck, Expr, SaveVector, Statement};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::fmt;

/// The maximum number of points per analysis, including both dimensions.
pub const MAX_POINTS: usize = 10_000_000;

/// A named column of real values in deck order.
#[derive(Clone, Debug, PartialEq)]
pub struct Vector {
    pub name: String,
    pub values: Vec<f64>,
}

/// One plot. An operating point has one row and no sweeps.
#[derive(Clone, Debug, PartialEq)]
pub struct DcResult {
    /// Source names and their individual grids, innermost first.
    pub sweeps: Vec<Vector>,
    /// Saved unknowns in assembly order. For a sweep the first vector
    /// is always the inner scale, repeated at every outer point.
    pub vectors: Vec<Vector>,
}

impl DcResult {
    /// The column named `v(node)`, `i(element)`, `v(v-sweep)` or `i(i-sweep)`.
    pub fn signal(&self, name: &str) -> Option<&[f64]> {
        self.vectors
            .iter()
            .find(|v| v.name == name)
            .map(|v| v.values.as_slice())
    }
}

/// Why a linear DC deck could not run.
#[derive(Clone, Debug, PartialEq)]
pub enum DcError {
    Netlist(capsaicin_netlist::Error),
    Build(BuildError),
    Unsupported(String),
    InvalidOption(String),
    InvalidSweep {
        source: String,
        reason: &'static str,
    },
    NoAnalysis,
    NoData,
    /// A floating node or a failed pivot, in the original circuit order.
    Singular {
        unknown: String,
    },
    Iteration(Reason),
}

impl fmt::Display for DcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Netlist(e) => e.fmt(f),
            Self::Build(e) => e.fmt(f),
            Self::Unsupported(card) => write!(f, "unsupported in a linear DC deck: {card}"),
            Self::InvalidOption(name) => write!(f, "invalid value for option '{name}'"),
            Self::InvalidSweep { source, reason } => write!(f, "cannot sweep '{source}': {reason}"),
            Self::NoAnalysis => write!(f, "the deck has no .op or .dc card"),
            Self::NoData => write!(f, "no data saved for DC analysis"),
            Self::Singular { unknown } => write!(f, "singular DC system at {unknown}"),
            Self::Iteration(reason) => reason.fmt(f),
        }
    }
}

impl std::error::Error for DcError {}

/// Expands and assembles once, then runs every `.op` and `.dc` in statement
/// order. Each analysis starts with the original biases. Each point within
/// a sweep starts from the previous solution, even across an inner restart.
///
/// # Errors
///
/// Refuses unsupported cards and options, an empty selection of unknowns,
/// and invalid sweeps (including wrong-sign steps). A singular circuit names
/// the failed unknown. No partial results are returned.
pub fn run(deck: &Deck) -> Result<Vec<DcResult>, DcError> {
    let flat = capsaicin_netlist::expand(deck).map_err(DcError::Netlist)?;
    let eval = |e: &Expr| {
        e.eval(&flat.global_params, deck.sources.file(e.span.file))
            .map_err(DcError::Netlist)
    };
    let Cards {
        analyses,
        options,
        save,
    } = read_cards(deck, &eval)?;
    let circuit = Circuit::from_flat(&flat, 1.0).map_err(DcError::Build)?;
    let assembly = circuit.assemble().map_err(DcError::Build)?;
    check_dc_reference(&circuit, &assembly)?;
    let saved: Vec<_> = (0..assembly.dimension())
        .map(|k| (k, vector_name(&assembly, &circuit, k)))
        .filter(|(_, name)| save.is_empty() || save.contains(name))
        .collect();
    let mut solver = SparseSolver::new(assembly.pattern()).map_err(|e| DcError::Singular {
        unknown: assembly.unknown_name(e.index),
    })?;

    analyses
        .into_iter()
        .map(|cards| {
            let sweep = Sweep::new(cards, &circuit, &eval)?;
            // The scale's name is reserved within its sweep: a saved node
            // of that name is not a second column.
            let scale = sweep.scale();
            let saved: Vec<_> = saved
                .iter()
                .filter(|(_, name)| Some(name.as_str()) != scale)
                .cloned()
                .collect();
            if saved.is_empty() && (scale.is_none() || !save.is_empty()) {
                return Err(DcError::NoData);
            }
            sweep.solve(&assembly, &options, &mut solver, &saved)
        })
        .collect()
}

// Rounding can leave a nonzero final pivot on a floating part of a
// circuit, so look for two structural defects before elimination:
// KCL rows that sum to zero (no element carries current out of a group of
// nodes), and voltages that can shift without changing any equation.
// Other rank defects are the solver's job.
fn check_dc_reference(circuit: &Circuit, assembly: &Assembly) -> Result<(), DcError> {
    let ground = assembly.node_count();
    let index = |name: &str| assembly.node_unknown(name).map_or(ground, |k| k as usize);
    let mut current = Groups::new(ground + 1);
    // Nodes whose voltages can only shift together.
    let mut voltage = Groups::new(ground + 1);
    // Each VCVS ties the shifts of two pairs: a - b = gain (c - d).
    let mut ties = Vec::new();
    for element in circuit.elements() {
        match element {
            Element::Resistor { a, b, .. }
            | Element::Inductor { a, b, .. }
            | Element::VoltageSource { a, b, .. }
            | Element::Ccvs { a, b, .. } => {
                current.join(index(a), index(b));
                voltage.join(index(a), index(b));
            }
            Element::Vcvs {
                a,
                b,
                control_a,
                control_b,
                gain,
                ..
            } => {
                current.join(index(a), index(b));
                ties.push((
                    index(a),
                    index(b),
                    index(control_a),
                    index(control_b),
                    *gain,
                ));
            }
            Element::Vccs {
                a,
                b,
                control_a,
                control_b,
                gain,
                ..
            } if *gain != 0.0 && a != b => {
                current.join(index(a), index(b));
                voltage.join(index(control_a), index(control_b));
            }
            Element::Cccs { a, b, gain, .. } if *gain != 0.0 => current.join(index(a), index(b)),
            // Independent currents and open capacitors are not in the matrix.
            _ => {}
        }
    }
    let singular = |node| {
        Err(DcError::Singular {
            unknown: assembly.unknown_name(node),
        })
    };
    let reference = current.root(ground);
    if let Some(node) = (0..ground).find(|&k| current.root(k) != reference) {
        return singular(node);
    }

    // A VCVS ties voltages only in combination with the other constraints,
    // so eliminate its equations over the groups of nodes that move
    // together. The ground group cannot move.
    let reference = voltage.root(ground);
    let mut shifts = Shifts::default();
    for (a, b, c, d, gain) in ties {
        let mut row = BTreeMap::new();
        for (node, factor) in [(a, 1.0), (b, -1.0), (c, -gain), (d, gain)] {
            let group = voltage.root(node);
            if group != reference {
                *row.entry(group).or_insert(0.0) += factor;
            }
        }
        shifts.add(row);
    }
    let mut checked = HashSet::new();
    for node in 0..ground {
        let group = voltage.root(node);
        if group != reference && checked.insert(group) && !shifts.fixes(group) {
            return singular(node);
        }
    }
    Ok(())
}

/// Disjoint sets of nodes.
struct Groups(Vec<usize>);

impl Groups {
    fn new(len: usize) -> Self {
        Self((0..len).collect())
    }

    fn root(&mut self, mut node: usize) -> usize {
        while self.0[node] != node {
            self.0[node] = self.0[self.0[node]];
            node = self.0[node];
        }
        node
    }

    fn join(&mut self, a: usize, b: usize) {
        let a = self.root(a);
        let b = self.root(b);
        self.0[a] = b;
    }
}

/// Homogeneous equations in the voltage shifts of the groups, kept in
/// echelon form and keyed by the highest group in each row.
#[derive(Default)]
struct Shifts(BTreeMap<usize, BTreeMap<usize, f64>>);

impl Shifts {
    // What is left of `row` after eliminating every known pivot.
    fn reduce(&self, mut row: BTreeMap<usize, f64>) -> BTreeMap<usize, f64> {
        // Cancellation of gains such as 3 * (1/3) is exact only to round-off.
        const ZERO: f64 = 64.0 * f64::EPSILON;
        let scale = row.values().fold(1.0, |m: f64, v| m.max(v.abs()));
        let mut rest = BTreeMap::new();
        while let Some((group, value)) = row.pop_last() {
            if value.abs() <= ZERO * scale {
                continue;
            }
            match self.0.get(&group) {
                // Pivot rows are scaled to one at their highest group.
                Some(pivot) => {
                    for (&other, &factor) in pivot.range(..group) {
                        *row.entry(other).or_insert(0.0) -= value * factor;
                    }
                }
                None => {
                    rest.insert(group, value);
                }
            }
        }
        rest
    }

    fn add(&mut self, row: BTreeMap<usize, f64>) {
        let mut row = self.reduce(row);
        if let Some((&group, &lead)) = row.last_key_value() {
            row.values_mut().for_each(|v| *v /= lead);
            self.0.insert(group, row);
        }
    }

    // Whether the equations force the shift of `group` to zero.
    fn fixes(&self, group: usize) -> bool {
        self.reduce(BTreeMap::from([(group, 1.0)])).is_empty()
    }
}

/// The cards that apply to the whole deck, regardless of their position.
/// An empty sweep list denotes an operating point. An empty save set
/// selects every unknown.
struct Cards<'a> {
    analyses: Vec<&'a [DcSweep]>,
    options: Options,
    save: HashSet<String>,
}

fn read_cards<'a>(
    deck: &'a Deck,
    eval: &impl Fn(&Expr) -> Result<f64, DcError>,
) -> Result<Cards<'a>, DcError> {
    let mut options = Options::default();
    let mut analyses: Vec<&[DcSweep]> = Vec::new();
    let mut save = HashSet::new();
    let mut all = false;
    for statement in &deck.statements {
        match statement {
            Statement::Analysis(card) => match &card.analysis {
                Analysis::Op => analyses.push(&[]),
                Analysis::Dc(sweeps) if (1..=2).contains(&sweeps.len()) => analyses.push(sweeps),
                Analysis::Dc(_) => {
                    return Err(DcError::InvalidSweep {
                        source: ".dc".into(),
                        reason: "expected one or two sources",
                    })
                }
                Analysis::Ac(_) => return Err(DcError::Unsupported(".ac".into())),
                Analysis::Tran(_) => return Err(DcError::Unsupported(".tran".into())),
            },
            Statement::Save(card) => {
                for vector in &card.vectors {
                    match vector {
                        SaveVector::All => all = true,
                        SaveVector::Voltage(node) => {
                            save.insert(match node.strip_suffix("#branch") {
                                Some(name) => format!("i({name})"),
                                None => format!("v({node})"),
                            });
                        }
                        SaveVector::Current(name) => {
                            save.insert(format!("i({name})"));
                        }
                    }
                }
            }
            Statement::Option(card) => {
                for (key, expr) in &card.options {
                    let invalid = || DcError::InvalidOption(key.clone());
                    if !matches!(key.as_str(), "reltol" | "abstol" | "vntol" | "itl1") {
                        return Err(DcError::Unsupported(format!(".option {key}")));
                    }
                    let value = eval(expr.as_ref().ok_or_else(invalid)?)?;
                    if !value.is_finite() || value <= 0.0 {
                        return Err(invalid());
                    }
                    match key.as_str() {
                        "reltol" => options.reltol = value,
                        "abstol" => options.abstol = value,
                        "vntol" => options.vntol = value,
                        "itl1" if value.fract() == 0.0 && value < usize::MAX as f64 => {
                            options.max_iterations = value as usize
                        }
                        _ => return Err(invalid()),
                    }
                }
            }
            Statement::Ic(_) => return Err(DcError::Unsupported(".ic".into())),
            Statement::Nodeset(_) => return Err(DcError::Unsupported(".nodeset".into())),
            Statement::Temp(_) => return Err(DcError::Unsupported(".temp".into())),
            Statement::Param(_)
            | Statement::Element(_)
            | Statement::SubcktDef(_)
            | Statement::Global(_)
            | Statement::End(_) => {}
        }
    }
    if analyses.is_empty() {
        return Err(DcError::NoAnalysis);
    }

    if all {
        save.clear();
    }
    Ok(Cards {
        analyses,
        options,
        save,
    })
}

struct Sweep {
    sources: Vec<Source>,
    sweeps: Vec<Vector>,
    count: usize,
}

impl Sweep {
    fn new(
        cards: &[DcSweep],
        circuit: &Circuit,
        eval: &impl Fn(&Expr) -> Result<f64, DcError>,
    ) -> Result<Self, DcError> {
        let mut sweeps = Vec::new();
        let mut sources = Vec::new();
        let mut count = 1;
        for card in cards {
            let source = Source::find(circuit, &card.source).ok_or_else(|| {
                invalid_sweep(card, "expected an independent voltage or current source")
            })?;
            if sources.contains(&source) {
                return Err(invalid_sweep(card, "source specified twice"));
            }
            let values = grid(
                card,
                eval(&card.start)?,
                eval(&card.stop)?,
                eval(&card.step)?,
                MAX_POINTS / count,
            )?;
            count *= values.len();
            sources.push(source);
            sweeps.push(Vector {
                name: card.source.clone(),
                values,
            });
        }

        Ok(Self {
            sources,
            sweeps,
            count,
        })
    }

    /// The name of the first column of a sweep.
    fn scale(&self) -> Option<&'static str> {
        self.sources.first().map(|inner| match inner {
            Source::Voltage(_) => "v(v-sweep)",
            Source::Current(_) => "i(i-sweep)",
        })
    }

    fn solve(
        self,
        assembly: &Assembly,
        options: &Options,
        solver: &mut SparseSolver,
        saved: &[(usize, String)],
    ) -> Result<DcResult, DcError> {
        let scale = self.scale();
        let Self {
            sources,
            sweeps,
            count,
        } = self;
        let mut op = OperatingPoint::with_solver(assembly, options, solver);
        let mut vectors = Vec::new();
        if let Some(scale) = scale {
            vectors.push(Vector {
                name: scale.into(),
                values: sweeps[0]
                    .values
                    .iter()
                    .copied()
                    .cycle()
                    .take(count)
                    .collect(),
            });
        }
        let first_saved = vectors.len();
        vectors.extend(saved.iter().map(|(_, name)| Vector {
            name: name.clone(),
            values: Vec::with_capacity(count),
        }));
        for point in 0..count {
            let mut index = point;
            for (source, sweep) in sources.iter().zip(&sweeps) {
                let value = sweep.values[index % sweep.values.len()];
                index /= sweep.values.len();
                match *source {
                    Source::Voltage(i) => op.voltage_dc[i] = value,
                    Source::Current(i) => op.current_dc[i] = value,
                }
            }
            op.iterate(options.gmin, 1.0)
                .map_err(|reason| match reason {
                    Reason::Singular { unknown } => DcError::Singular {
                        unknown: assembly.unknown_name(unknown),
                    },
                    _ => DcError::Iteration(reason),
                })?;
            for ((k, _), column) in saved.iter().zip(&mut vectors[first_saved..]) {
                column.values.push(op.solution()[*k]);
            }
        }
        Ok(DcResult { sweeps, vectors })
    }
}

// ngspice prefixes a subcircuit branch with its device type, e.g.
// x1.vbias in the flattened deck is i(v.x1.vbias) in the raw file.
// Take the type from the element because a local name may contain dots.
fn element_name(element: &Element) -> Cow<'_, str> {
    let name = element.name();
    if !name.starts_with('x') {
        return Cow::Borrowed(name);
    }
    let kind = match element {
        Element::VoltageSource { .. } => 'v',
        Element::CurrentSource { .. } => 'i',
        Element::Inductor { .. } => 'l',
        Element::Vcvs { .. } => 'e',
        Element::Ccvs { .. } => 'h',
        _ => return Cow::Borrowed(name),
    };
    Cow::Owned(format!("{kind}.{name}"))
}

fn vector_name(assembly: &Assembly, circuit: &Circuit, k: usize) -> String {
    if k < assembly.node_count() {
        assembly.unknown_name(k)
    } else {
        let branch = &assembly.branches()[k - assembly.node_count()];
        format!("i({})", element_name(&circuit.elements()[branch.element]))
    }
}

/// Index in the corresponding source array of the assembly.
#[derive(Clone, Copy, PartialEq)]
enum Source {
    Voltage(usize),
    Current(usize),
}

impl Source {
    fn find(circuit: &Circuit, name: &str) -> Option<Self> {
        let mut voltage = 0;
        let mut current = 0;
        for element in circuit.elements() {
            let source = match element {
                Element::VoltageSource { .. } => {
                    voltage += 1;
                    Self::Voltage(voltage - 1)
                }
                Element::CurrentSource { .. } => {
                    current += 1;
                    Self::Current(current - 1)
                }
                _ => continue,
            };
            if element.name() == name || element_name(element) == name {
                return Some(source);
            }
        }
        None
    }
}

fn invalid_sweep(card: &DcSweep, reason: &'static str) -> DcError {
    DcError::InvalidSweep {
        source: card.source.clone(),
        reason,
    }
}

fn grid(
    card: &DcSweep,
    start: f64,
    stop: f64,
    step: f64,
    limit: usize,
) -> Result<Vec<f64>, DcError> {
    let invalid = |reason| invalid_sweep(card, reason);
    if !start.is_finite() || !stop.is_finite() || !step.is_finite() || step == 0.0 {
        return Err(invalid("expected finite bounds and a finite nonzero step"));
    }
    if (step > 0.0 && start > stop) || (step < 0.0 && start < stop) {
        return Err(invalid("the step points away from the stop"));
    }
    // Repeated addition and the absolute slack at the endpoint are
    // observable in ngspice-47 (see docs/newton.md).
    const SLACK: f64 = 1000.0 * f64::EPSILON;
    let mut values = Vec::new();
    let mut value = start;
    let direction = step.signum();
    while direction * value <= direction * stop + SLACK {
        if values.len() == limit {
            return Err(invalid("too many sweep points"));
        }
        values.push(value);
        let next = value + step;
        if next == value {
            return Err(invalid("step is too small to advance"));
        }
        value = next;
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nested_sweep_analyses_once() {
        use crate::solver::left_looking::ANALYSES;
        let deck = capsaicin_netlist::parse_str(
            "sweep\nVin in 0 0\nR1 in out 1k\nI1 out 0 0\n.dc Vin 0 100 1 I1 0 10m 1m\n",
        )
        .unwrap();
        ANALYSES.set(0);
        let results = run(&deck).unwrap();
        assert_eq!(results[0].signal("v(out)").unwrap().len(), 1111);
        assert_eq!(ANALYSES.get(), 1);
    }
}
