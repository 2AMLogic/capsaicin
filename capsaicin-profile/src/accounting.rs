use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Accounting {
    pub elapsed_s: f64,
    pub netlist_loading_s: f64,
    pub netlist_prep_s: f64,
    pub netlist_parsing_s: f64,
    pub total_analysis_s: f64,
    pub transient_analysis_s: f64,
    pub ac_analysis_s: f64,
    pub matrix_load_s: f64,
    pub matrix_sync_s: f64,
    pub matrix_reorder_s: f64,
    pub matrix_factor_s: f64,
    pub matrix_solve_s: f64,
    pub transient_load_s: f64,
    pub transient_sync_s: f64,
    pub transient_factor_s: f64,
    pub transient_solve_s: f64,
    pub transient_trunc_s: f64,
    pub ac_load_s: f64,
    pub ac_sync_s: f64,
    pub ac_factor_s: f64,
    pub ac_solve_s: f64,
    pub nominal_temp_c: f64,
    pub operating_temp_c: f64,
    pub total_iterations: u64,
    pub transient_iterations: u64,
    pub transient_last_point_iterations: u64,
    pub equations: u64,
    pub original_nonzeros: u64,
    pub fillin_nonzeros: u64,
    pub total_nonzeros: u64,
    pub transient_timepoints: u64,
    pub accepted_timepoints: u64,
    pub rejected_timepoints: u64,
    pub deck_lines: u64,
    pub raw: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    Circuit,
    DoingAnalysis,
    Solver,
    TransientStart,
    DataRow(u64),
    ControlSection,
    NoSimulations,
    RawFile,
    ParseError,
}

impl Marker {
    fn kind(self) -> u8 {
        match self {
            Marker::Circuit => 0,
            Marker::DoingAnalysis => 1,
            Marker::Solver => 2,
            Marker::TransientStart => 3,
            Marker::DataRow(_) => 4,
            Marker::ControlSection => 5,
            Marker::NoSimulations => 6,
            Marker::RawFile => 7,
            Marker::ParseError => 8,
        }
    }
}

#[derive(Debug, Default)]
pub struct Log {
    pub markers: Vec<Marker>,
    spans: Vec<(usize, usize)>,
    pub solver: Option<String>,
    pub accounting: Option<Accounting>,
    pub error_lines: Vec<String>,
    pub warning_count: usize,
}

impl Log {
    fn push(&mut self, marker: Marker, start: usize, end: usize) {
        self.markers.push(marker);
        self.spans.push((start, end));
    }

    pub fn count(&self, marker: Marker) -> usize {
        self.markers
            .iter()
            .filter(|m| m.kind() == marker.kind())
            .count()
    }

    pub fn has(&self, marker: Marker) -> bool {
        self.count(marker) > 0
    }

    pub fn first(&self, marker: Marker) -> Option<Marker> {
        self.markers
            .iter()
            .copied()
            .find(|found| found.kind() == marker.kind())
    }

    pub fn span(&self, marker: Marker) -> (usize, usize) {
        let index = self
            .markers
            .iter()
            .position(|m| *m == marker)
            .expect("marker belongs to this log");
        self.spans[index]
    }

    pub fn spans(&self, marker: Marker) -> Vec<(usize, usize)> {
        self.markers
            .iter()
            .zip(self.spans.iter())
            .filter(|(found, _)| found.kind() == marker.kind())
            .map(|(_, span)| *span)
            .collect()
    }

    pub fn offset(&self, marker: Marker) -> usize {
        self.span(marker).0
    }

    pub fn data_rows(&self) -> Vec<u64> {
        self.markers
            .iter()
            .filter_map(|m| match m {
                Marker::DataRow(rows) => Some(*rows),
                _ => None,
            })
            .collect()
    }

    pub fn solver_name(&self) -> Option<&str> {
        self.solver.as_deref()
    }
}

const REQUIRED: [&str; 6] = [
    "Total elapsed time (seconds)",
    "Total analysis time (seconds)",
    "Matrix load time",
    "Matrix factor time",
    "Netlist loading time",
    "Subckt and Param expansion time",
];

type SecondsSlot = fn(&mut Accounting) -> &mut f64;
type CountSlot = fn(&mut Accounting) -> &mut u64;

const SECONDS: [(&str, SecondsSlot); 23] = [
    ("Total elapsed time (seconds)", |a| &mut a.elapsed_s),
    ("Netlist loading time", |a| &mut a.netlist_loading_s),
    ("Subckt and Param expansion time", |a| &mut a.netlist_prep_s),
    ("Netlist parsing time", |a| &mut a.netlist_parsing_s),
    ("Total analysis time (seconds)", |a| &mut a.total_analysis_s),
    ("Transient analysis time", |a| &mut a.transient_analysis_s),
    ("AC analysis time", |a| &mut a.ac_analysis_s),
    ("Matrix load time", |a| &mut a.matrix_load_s),
    ("Matrix synchronize time", |a| &mut a.matrix_sync_s),
    ("Matrix reorder time", |a| &mut a.matrix_reorder_s),
    ("Matrix factor time", |a| &mut a.matrix_factor_s),
    ("Matrix solve time", |a| &mut a.matrix_solve_s),
    ("Transient load time", |a| &mut a.transient_load_s),
    ("Transient sync time", |a| &mut a.transient_sync_s),
    ("Transient factor time", |a| &mut a.transient_factor_s),
    ("Transient solve time", |a| &mut a.transient_solve_s),
    ("Transient trunc time", |a| &mut a.transient_trunc_s),
    ("AC load time", |a| &mut a.ac_load_s),
    ("AC sync time", |a| &mut a.ac_sync_s),
    ("AC factor time", |a| &mut a.ac_factor_s),
    ("AC solve time", |a| &mut a.ac_solve_s),
    ("Nominal temperature", |a| &mut a.nominal_temp_c),
    ("Operating temperature", |a| &mut a.operating_temp_c),
];

const COUNTS: [(&str, CountSlot); 11] = [
    ("Total iterations", |a| &mut a.total_iterations),
    ("Transient iterations", |a| &mut a.transient_iterations),
    ("Transient iterations for the last time point", |a| {
        &mut a.transient_last_point_iterations
    }),
    ("Circuit Equations", |a| &mut a.equations),
    ("Circuit original non-zeroes", |a| &mut a.original_nonzeros),
    ("Circuit fill-in non-zeroes", |a| &mut a.fillin_nonzeros),
    ("Circuit total non-zeroes", |a| &mut a.total_nonzeros),
    ("Transient timepoints", |a| &mut a.transient_timepoints),
    ("Accepted timepoints", |a| &mut a.accepted_timepoints),
    ("Rejected timepoints", |a| &mut a.rejected_timepoints),
    ("Number of lines in the deck", |a| &mut a.deck_lines),
];

fn classify(line: &str) -> Option<Marker> {
    let trimmed = line.trim();
    if trimmed.starts_with("Circuit: ") {
        Some(Marker::Circuit)
    } else if trimmed.starts_with("Doing analysis at TEMP") {
        Some(Marker::DoingAnalysis)
    } else if trimmed.starts_with("Using ") && trimmed.contains("Direct Linear Solver") {
        Some(Marker::Solver)
    } else if trimmed == "Initial Transient Solution"
        || trimmed.starts_with("Operating point simulation skipped by 'uic'")
    {
        Some(Marker::TransientStart)
    } else if let Some(rows) = trimmed
        .strip_prefix("No. of Data Rows :")
        .and_then(|rest| rest.trim().parse::<u64>().ok())
    {
        Some(Marker::DataRow(rows))
    } else if trimmed.starts_with("Note: Simulation executed from .control section") {
        Some(Marker::ControlSection)
    } else if trimmed.contains("no simulations run!") {
        Some(Marker::NoSimulations)
    } else if trimmed.contains("raw file \"") {
        Some(Marker::RawFile)
    } else if trimmed.starts_with("Error on line")
        || trimmed.contains("Simulation interrupted due to error!")
        || trimmed.contains("circuit not parsed")
    {
        Some(Marker::ParseError)
    } else {
        None
    }
}

pub fn scan(text: &str) -> Log {
    let mut log = Log::default();
    let mut accounting = Accounting::default();
    let mut complete = [false; REQUIRED.len()];
    let mut offset = 0;

    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let body = line.trim_end_matches(['\r', '\n']);
        let trimmed = body.trim_start();

        if trimmed.starts_with("Error") {
            log.error_lines.push(trimmed.to_owned());
        } else if trimmed.starts_with("Warning") {
            log.warning_count += 1;
        }

        match classify(body) {
            Some(Marker::Solver) => {
                log.solver = Some(
                    trimmed["Using ".len()..]
                        .trim_end_matches(" as Direct Linear Solver")
                        .to_owned(),
                );
                log.push(Marker::Solver, start, offset);
            }
            Some(marker) => log.push(marker, start, offset),
            None => {}
        }

        if let Some((label, value)) = body.split_once(" = ") {
            let label = label.trim();
            let value = value.trim();
            if let Some(index) = REQUIRED.iter().position(|r| *r == label) {
                complete[index] = true;
            }
            if let Some((_, slot)) = SECONDS.iter().find(|(l, _)| *l == label) {
                if let Ok(v) = value.parse::<f64>() {
                    *slot(&mut accounting) = v;
                    accounting.raw.insert(label.to_owned(), value.to_owned());
                }
            }
            if let Some((_, slot)) = COUNTS.iter().find(|(l, _)| *l == label) {
                if let Ok(v) = value.parse::<u64>() {
                    *slot(&mut accounting) = v;
                    accounting.raw.insert(label.to_owned(), value.to_owned());
                }
            }
        }
    }

    if complete.iter().all(|c| *c) {
        log.accounting = Some(accounting);
    }
    log
}
