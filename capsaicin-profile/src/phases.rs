use crate::accounting::Accounting;

const NEGATIVE_TOLERANCE_S: f64 = 0.001;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    NegativeOther,
    NegativeSetup,
    NegativeAnalysisOther,
    NoTransientMarker,
    ControlSection,
    DcOpAnalysesBeforeTransient(usize),
    AnalysesAfterTransient(usize),
}

impl Note {
    pub fn text(self) -> String {
        match self {
            Note::NegativeOther => "the accounting and the transient marker disagree: the part of the wall time before the deck is read came out negative; treat this run as unreliable".to_owned(),
            Note::NegativeSetup => "the accounting timers overlap: setup came out negative; treat this run as unreliable".to_owned(),
            Note::NegativeAnalysisOther => "the accounting timers overlap: the analysis remainder came out negative; treat this run as unreliable".to_owned(),
            Note::NoTransientMarker => "no transient marker in the log: the process start-up and the output after the analysis cannot be separated, so both are in `other` and `output` is null".to_owned(),
            Note::ControlSection => "the deck has a .control section, which runs between parsing and the deck's own analysis: the transient marker cannot place the analysis, so start-up and output are in `other` and `output` is null".to_owned(),
            Note::DcOpAnalysesBeforeTransient(n) => format!("{n} DC or operating-point analysis(es) run before the transient: their iteration control is counted in `setup`"),
            Note::AnalysesAfterTransient(n) => format!("{n} analysis(es) run after the transient (noise, distortion, sensitivity, transfer function or poles and zeros): their whole time is counted in `output`"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Phases {
    pub parse: f64,
    pub setup: f64,
    pub load: f64,
    pub sync: f64,
    pub reorder: f64,
    pub factor: f64,
    pub solve: f64,
    pub truncation: f64,
    pub analysis_other: f64,
    pub output: Option<f64>,
    pub other: f64,
    pub notes: Vec<Note>,
}

impl Phases {
    pub fn sum(&self) -> f64 {
        self.parse
            + self.setup
            + self.load
            + self.sync
            + self.reorder
            + self.factor
            + self.solve
            + self.truncation
            + self.analysis_other
            + self.output.unwrap_or(0.0)
            + self.other
    }

    pub fn coverage(&self, wall_s: f64) -> f64 {
        ((self.sum() - self.other) / wall_s).clamp(0.0, 1.0)
    }

    pub fn within_tolerance(&self, wall_s: f64, tolerance: f64) -> bool {
        self.other >= 0.0 && self.other / wall_s <= tolerance
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct External {
    pub wall_s: f64,
    pub transient_start_s: Option<f64>,
    pub control_section: bool,
    pub ac_present: bool,
    pub rows_before_transient: usize,
    pub rows_after_transient: usize,
}

pub fn derive(acc: &Accounting, ext: &External) -> Phases {
    let mut notes = Vec::new();

    let parse = acc.netlist_loading_s + acc.netlist_prep_s;
    let pre_transient = acc.total_analysis_s - acc.transient_analysis_s - acc.ac_analysis_s;
    let outside_transient = acc.matrix_load_s - acc.transient_load_s - acc.ac_load_s
        + acc.matrix_sync_s
        - acc.transient_sync_s
        - acc.ac_sync_s
        + acc.matrix_reorder_s
        + acc.matrix_factor_s
        - acc.transient_factor_s
        - acc.ac_factor_s
        + acc.matrix_solve_s
        - acc.transient_solve_s
        - acc.ac_solve_s;
    let setup = pre_transient - outside_transient;
    let analysis_other = acc.transient_analysis_s + acc.ac_analysis_s
        - (acc.transient_load_s
            + acc.transient_sync_s
            + acc.transient_factor_s
            + acc.transient_solve_s
            + acc.transient_trunc_s
            + acc.ac_load_s
            + acc.ac_sync_s
            + acc.ac_factor_s
            + acc.ac_solve_s);

    let output = match (ext.transient_start_s, ext.control_section) {
        (Some(transient_start), false) => {
            let other = transient_start - pre_transient - parse;
            Some((
                other,
                ext.wall_s - transient_start - acc.transient_analysis_s - acc.ac_analysis_s,
            ))
        }
        _ => None,
    };
    let (other, output) = match output {
        Some((other, output)) if output < 0.0 => (other + output, Some(0.0)),
        Some((other, output)) => (other, Some(output)),
        None => (ext.wall_s - parse - acc.total_analysis_s, None),
    };

    if other < -NEGATIVE_TOLERANCE_S {
        notes.push(Note::NegativeOther);
    }
    if setup < -NEGATIVE_TOLERANCE_S {
        notes.push(Note::NegativeSetup);
    }
    if analysis_other < -NEGATIVE_TOLERANCE_S {
        notes.push(Note::NegativeAnalysisOther);
    }
    if ext.transient_start_s.is_none() {
        notes.push(Note::NoTransientMarker);
    } else if ext.control_section {
        notes.push(Note::ControlSection);
    }
    if ext.transient_start_s.is_some() && !ext.control_section {
        let dc_op_before = ext
            .rows_before_transient
            .saturating_sub(usize::from(ext.ac_present));
        if dc_op_before > 0 {
            notes.push(Note::DcOpAnalysesBeforeTransient(dc_op_before));
        }
        let after = ext.rows_after_transient.saturating_sub(1);
        if after > 0 {
            notes.push(Note::AnalysesAfterTransient(after));
        }
    }

    Phases {
        parse,
        setup,
        load: acc.matrix_load_s,
        sync: acc.matrix_sync_s,
        reorder: acc.matrix_reorder_s,
        factor: acc.matrix_factor_s,
        solve: acc.matrix_solve_s,
        truncation: acc.transient_trunc_s,
        analysis_other,
        output,
        other,
        notes,
    }
}
