//! The syntax tree of a deck.
//!
//! A [`Deck`] is a flat list of top-level statements in source order, with
//! subcircuit definitions kept in place as [`Statement::SubcktDef`] nodes.
//! Values are [`Expr`] trees: a number written as `10k` is `Expr::Num`, a
//! parameter reference is `Expr::Ident`, and `{...}` is whatever the
//! expression grammar produced. Nothing is evaluated at parse time.

use crate::expr::Expr;
use crate::source::{SourceMap, Span};

/// A parsed deck: its title, its statements and every file they came from.
///
/// Two decks are equal when they have the same title and print to the same
/// canonical text ([`crate::printer`]); spans and source files are not part
/// of the comparison.
#[derive(Debug, Clone)]
pub struct Deck {
    /// The first line of the top-level file, verbatim.
    pub title: String,
    pub statements: Vec<Statement>,
    /// Every file that contributed: the top-level file first, then each
    /// `.include`/`.lib` target in the order it was read.
    pub sources: SourceMap,
}

impl PartialEq for Deck {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title && self.to_string() == other.to_string()
    }
}

impl std::fmt::Display for Deck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::printer::write_deck(self, f)
    }
}

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Statement {
    Element(Element),
    SubcktDef(SubcktDef),
    /// `.param name=value ...`
    Param(ParamCard),
    /// `.global node ...`
    Global(GlobalCard),
    /// `.ic v(node)=value ...`
    Ic(IcCard),
    /// `.nodeset v(node)=value ...`
    Nodeset(IcCard),
    /// `.temp value`
    Temp(TempCard),
    /// `.option` or `.opt`
    Option(OptionCard),
    Analysis(AnalysisCard),
    /// `.save all v(name) i(name) ...`
    Save(SaveCard),
    /// `.end`
    End(Span),
}

impl Statement {
    pub fn span(&self) -> Span {
        match self {
            Statement::Element(e) => e.span(),
            Statement::SubcktDef(s) => s.span,
            Statement::Param(c) => c.span,
            Statement::Global(c) => c.span,
            Statement::Ic(c) | Statement::Nodeset(c) => c.span,
            Statement::Temp(c) => c.span,
            Statement::Option(c) => c.span,
            Statement::Analysis(c) => c.span,
            Statement::Save(c) => c.span,
            Statement::End(span) => *span,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamCard {
    /// Assignments in source order. A name may repeat; the last one wins.
    pub assignments: Vec<(String, Expr)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalCard {
    pub nodes: Vec<String>,
    pub span: Span,
}

/// Initial condition or nodeset: node names and their values.
#[derive(Debug, Clone, PartialEq)]
pub struct IcCard {
    pub items: Vec<(String, Expr)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TempCard {
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OptionCard {
    /// Option name and its value, if the option was written as `name=value`.
    pub options: Vec<(String, Option<Expr>)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnalysisCard {
    pub analysis: Analysis,
    pub span: Span,
}

/// A `.save` card: the vectors an analysis keeps. The card selects
/// output; it changes no matrix, and a name is checked by nothing here.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveCard {
    /// The vectors in the order they are written. A vector may repeat, and
    /// the `.save` cards of a deck are read together.
    pub vectors: Vec<SaveVector>,
    pub span: Span,
}

/// One vector of a `.save` card.
#[derive(Debug, Clone, PartialEq)]
pub enum SaveVector {
    /// `all`: every vector of the analysis.
    All,
    /// `v(name)`: the voltage at node `name` or, for a name of the form
    /// `vname#branch`, the current through the voltage source `vname`.
    Voltage(String),
    /// `i(name)`: the current through the voltage source `name`.
    Current(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Analysis {
    /// `.op`
    Op,
    /// `.dc src start stop step [src2 start2 stop2 step2]`
    Dc(Vec<DcSweep>),
    /// `.ac dec|oct|lin points fstart fstop`
    Ac(AcSweep),
    /// `.tran tstep tstop [tstart [tmax]] [uic]`
    Tran(Tran),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DcSweep {
    pub source: String,
    pub start: Expr,
    pub stop: Expr,
    pub step: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AcSweep {
    pub kind: AcSweepKind,
    pub points: Expr,
    pub fstart: Expr,
    pub fstop: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcSweepKind {
    Dec,
    Oct,
    Lin,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tran {
    pub tstep: Expr,
    pub tstop: Expr,
    pub tstart: Option<Expr>,
    pub tmax: Option<Expr>,
    pub uic: bool,
}

/// A `.subckt` definition with its body, in place in the statement list.
#[derive(Debug, Clone, PartialEq)]
pub struct SubcktDef {
    pub name: String,
    pub nodes: Vec<String>,
    /// Default parameters, in header order.
    pub params: Vec<(String, Expr)>,
    pub body: Vec<Statement>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Element {
    Resistor(TwoTerminal),
    Inductor(TwoTerminal),
    Capacitor(TwoTerminal),
    VoltageSource(Source),
    CurrentSource(Source),
    /// `E`: output voltage is `gain` times the control voltage.
    Vcvs(Controlled),
    /// `G`: output current is `gain` times the control voltage.
    Vccs(Controlled),
    /// `H`: output voltage is `gain` times the current through `sensing`.
    Ccvs(Sensed),
    /// `F`: output current is `gain` times the current through `sensing`.
    Cccs(Sensed),
    /// `K`: coupling between two inductors.
    Coupling(Coupling),
    SubcktInstance(SubcktInstance),
}

impl Element {
    /// Visit each complete value, including optional source and waveform
    /// arguments. The expander checks their spelling before instantiation.
    pub(crate) fn visit_values(&self, mut visit: impl FnMut(&Expr)) {
        match self {
            Self::Resistor(e) | Self::Inductor(e) | Self::Capacitor(e) => {
                visit(&e.value);
                for (_, value) in &e.params {
                    visit(value);
                }
            }
            Self::VoltageSource(s) | Self::CurrentSource(s) => {
                s.dc.iter().for_each(&mut visit);
                if let Some(ac) = &s.ac {
                    visit(&ac.magnitude);
                    ac.phase.iter().for_each(&mut visit);
                }
                if let Some(waveform) = &s.waveform {
                    waveform.visit_arguments(|arg| {
                        if let Some(value) = arg {
                            visit(value);
                        }
                    });
                }
            }
            Self::Vcvs(c) | Self::Vccs(c) => visit(&c.gain),
            Self::Ccvs(s) | Self::Cccs(s) => visit(&s.gain),
            Self::Coupling(k) => visit(&k.k),
            Self::SubcktInstance(x) => {
                for (_, value) in &x.params {
                    visit(value);
                }
            }
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Element::Resistor(e) | Element::Inductor(e) | Element::Capacitor(e) => &e.name,
            Element::VoltageSource(s) | Element::CurrentSource(s) => &s.name,
            Element::Vcvs(c) | Element::Vccs(c) => &c.name,
            Element::Ccvs(s) | Element::Cccs(s) => &s.name,
            Element::Coupling(k) => &k.name,
            Element::SubcktInstance(x) => &x.name,
        }
    }

    pub fn span(&self) -> Span {
        match self {
            Element::Resistor(e) | Element::Inductor(e) | Element::Capacitor(e) => e.span,
            Element::VoltageSource(s) | Element::CurrentSource(s) => s.span,
            Element::Vcvs(c) | Element::Vccs(c) => c.span,
            Element::Ccvs(s) | Element::Cccs(s) => s.span,
            Element::Coupling(k) => k.span,
            Element::SubcktInstance(x) => x.span,
        }
    }

    /// The two terminal node names, for the elements that have exactly two.
    pub fn terminals(&self) -> Option<(&str, &str)> {
        match self {
            Element::Resistor(e) | Element::Inductor(e) | Element::Capacitor(e) => {
                Some((&e.n_plus, &e.n_minus))
            }
            Element::VoltageSource(s) | Element::CurrentSource(s) => Some((&s.n_plus, &s.n_minus)),
            Element::Vcvs(c) | Element::Vccs(c) => Some((&c.n_plus, &c.n_minus)),
            Element::Ccvs(s) | Element::Cccs(s) => Some((&s.n_plus, &s.n_minus)),
            Element::Coupling(_) | Element::SubcktInstance(_) => None,
        }
    }
}

/// `R`, `L` or `C`: two nodes, a value and keyword parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct TwoTerminal {
    pub name: String,
    pub n_plus: String,
    pub n_minus: String,
    pub value: Expr,
    pub params: Vec<(String, Expr)>,
    pub span: Span,
}

/// `V` or `I`: an optional DC value, an optional AC specification and an
/// optional transient waveform.
#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub name: String,
    pub n_plus: String,
    pub n_minus: String,
    pub dc: Option<Expr>,
    pub ac: Option<AcSpec>,
    pub waveform: Option<Waveform>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AcSpec {
    pub magnitude: Expr,
    /// Phase in degrees; absent means `0`.
    pub phase: Option<Expr>,
}

/// `E` or `G`.
#[derive(Debug, Clone, PartialEq)]
pub struct Controlled {
    pub name: String,
    pub n_plus: String,
    pub n_minus: String,
    pub control_plus: String,
    pub control_minus: String,
    pub gain: Expr,
    pub span: Span,
}

/// `F` or `H`, controlled by the current through the voltage source `sensing`.
#[derive(Debug, Clone, PartialEq)]
pub struct Sensed {
    pub name: String,
    pub n_plus: String,
    pub n_minus: String,
    pub sensing: String,
    pub gain: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Coupling {
    pub name: String,
    pub inductor1: String,
    pub inductor2: String,
    pub k: Expr,
    pub span: Span,
}

/// `X`: an instance of a subcircuit.
#[derive(Debug, Clone, PartialEq)]
pub struct SubcktInstance {
    pub name: String,
    pub nodes: Vec<String>,
    pub subckt: String,
    pub params: Vec<(String, Expr)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Waveform {
    /// `PULSE(v1 v2 [td [tr [tf [pw [per]]]]])`
    Pulse {
        v1: Expr,
        v2: Expr,
        td: Option<Expr>,
        tr: Option<Expr>,
        tf: Option<Expr>,
        pw: Option<Expr>,
        per: Option<Expr>,
    },
    /// `SIN(vo va [freq [td [theta [phase]]]])`, also written `SINE`
    Sin {
        vo: Expr,
        va: Expr,
        freq: Option<Expr>,
        td: Option<Expr>,
        theta: Option<Expr>,
        phase: Option<Expr>,
    },
    /// `PWL(t1 v1 t2 v2 ...)`
    Pwl { points: Vec<(Expr, Expr)> },
    /// `EXP(v1 v2 [td1 [tau1 [td2 [tau2]]]])`, also written `EX`
    Exp {
        v1: Expr,
        v2: Expr,
        td1: Option<Expr>,
        tau1: Option<Expr>,
        td2: Option<Expr>,
        tau2: Option<Expr>,
    },
}

impl Waveform {
    /// Visit arguments in netlist order. Include gaps between arguments
    /// so that the printer can fill them with zeroes.
    pub(crate) fn visit_arguments(&self, mut visit: impl FnMut(Option<&Expr>)) {
        let values: &[Option<&Expr>] = match self {
            Self::Pulse {
                v1,
                v2,
                td,
                tr,
                tf,
                pw,
                per,
            } => &[
                Some(v1),
                Some(v2),
                td.as_ref(),
                tr.as_ref(),
                tf.as_ref(),
                pw.as_ref(),
                per.as_ref(),
            ],
            Self::Sin {
                vo,
                va,
                freq,
                td,
                theta,
                phase,
            } => &[
                Some(vo),
                Some(va),
                freq.as_ref(),
                td.as_ref(),
                theta.as_ref(),
                phase.as_ref(),
            ],
            Self::Exp {
                v1,
                v2,
                td1,
                tau1,
                td2,
                tau2,
            } => &[
                Some(v1),
                Some(v2),
                td1.as_ref(),
                tau1.as_ref(),
                td2.as_ref(),
                tau2.as_ref(),
            ],
            Self::Pwl { points } => {
                for (t, v) in points {
                    visit(Some(t));
                    visit(Some(v));
                }
                return;
            }
        };
        if let Some(last) = values.iter().rposition(Option::is_some) {
            values[..=last].iter().copied().for_each(visit);
        }
    }
}
