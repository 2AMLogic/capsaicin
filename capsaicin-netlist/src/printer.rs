//! The debug printer: a [`Deck`] rendered back into canonical netlist text.
//!
//! The output is itself a valid deck that parses to the same tree: names are
//! lowercase, every value is a `{...}` expression, and subcircuits keep
//! their position. That makes `parse(print(parse(d))) == parse(d)` the
//! round-trip property checked by the tests and the fuzz targets. Included
//! files are printed in place; the `.include` card itself is gone.

use std::fmt;

use crate::ast::*;
use crate::expand::{binds_early, parameter_spelling};
use crate::expr::{parse_at, Expr};
use crate::source::SourceMap;

/// Appends `statement` and a newline to `out`.
pub fn write_statement(statement: &Statement, out: &mut String) {
    write_statement_in(statement, out, None);
}

fn write_statement_in(statement: &Statement, out: &mut String, sources: Option<&SourceMap>) {
    match statement {
        Statement::Element(element) => {
            write_element_in(element, out, sources);
            out.push('\n');
        }
        Statement::SubcktDef(def) => write_subckt(def, out, sources),
        Statement::Param(card) => {
            out.push_str(".param");
            write_params(&card.assignments, out, sources);
            out.push('\n');
        }
        Statement::Global(card) => {
            out.push_str(".global");
            for node in &card.nodes {
                out.push_str(&format!(" {node}"));
            }
            out.push('\n');
        }
        Statement::Ic(card) => write_ic(".ic", card, out),
        Statement::Nodeset(card) => write_ic(".nodeset", card, out),
        Statement::Temp(card) => out.push_str(&format!(".temp {{{}}}\n", card.value)),
        Statement::Option(card) => {
            out.push_str(".option");
            for (name, value) in &card.options {
                match value {
                    Some(v) => out.push_str(&format!(" {name}={{{v}}}")),
                    None => out.push_str(&format!(" {name}")),
                }
            }
            out.push('\n');
        }
        Statement::Analysis(card) => write_analysis(&card.analysis, out),
        Statement::Save(card) => {
            out.push_str(".save");
            for vector in &card.vectors {
                match vector {
                    SaveVector::All => out.push_str(" all"),
                    SaveVector::Voltage(name) => out.push_str(&format!(" v({name})")),
                    SaveVector::Current(name) => out.push_str(&format!(" i({name})")),
                }
            }
            out.push('\n');
        }
        Statement::End(_) => out.push_str(".end\n"),
    }
}

fn write_ic(card_name: &str, card: &IcCard, out: &mut String) {
    out.push_str(card_name);
    for (node, value) in &card.items {
        out.push_str(&format!(" v({node})={{{value}}}"));
    }
    out.push('\n');
}

fn write_analysis(analysis: &Analysis, out: &mut String) {
    match analysis {
        Analysis::Op => out.push_str(".op\n"),
        Analysis::Dc(sweeps) => {
            out.push_str(".dc");
            for sweep in sweeps {
                out.push_str(&format!(
                    " {} {{{}}} {{{}}} {{{}}}",
                    sweep.source, sweep.start, sweep.stop, sweep.step
                ));
            }
            out.push('\n');
        }
        Analysis::Ac(sweep) => {
            let kind = match sweep.kind {
                AcSweepKind::Dec => "dec",
                AcSweepKind::Oct => "oct",
                AcSweepKind::Lin => "lin",
            };
            out.push_str(&format!(
                ".ac {kind} {{{}}} {{{}}} {{{}}}\n",
                sweep.points, sweep.fstart, sweep.fstop
            ));
        }
        Analysis::Tran(tran) => {
            out.push_str(&format!(".tran {{{}}} {{{}}}", tran.tstep, tran.tstop));
            match (&tran.tstart, &tran.tmax) {
                (Some(tstart), Some(tmax)) => out.push_str(&format!(" {{{tstart}}} {{{tmax}}}")),
                (Some(tstart), None) => out.push_str(&format!(" {{{tstart}}}")),
                (None, Some(tmax)) => out.push_str(&format!(" {{0}} {{{tmax}}}")),
                (None, None) => {}
            }
            if tran.uic {
                out.push_str(" uic");
            }
            out.push('\n');
        }
    }
}

fn write_subckt(def: &SubcktDef, out: &mut String, sources: Option<&SourceMap>) {
    out.push_str(&format!(".subckt {}", def.name));
    for node in &def.nodes {
        out.push_str(&format!(" {node}"));
    }
    if !def.params.is_empty() {
        out.push_str(" params:");
    }
    write_params(&def.params, out, sources);
    out.push('\n');
    for statement in &def.body {
        write_statement_in(statement, out, sources);
    }
    out.push_str(&format!(".ends {}\n", def.name));
}

/// Appends one element line, without a newline.
pub fn write_element(element: &Element, out: &mut String) {
    write_element_in(element, out, None);
}

fn write_element_in(element: &Element, out: &mut String, sources: Option<&SourceMap>) {
    match element {
        Element::Resistor(e) | Element::Inductor(e) | Element::Capacitor(e) => {
            write_two_terminal(e, out)
        }
        Element::VoltageSource(s) | Element::CurrentSource(s) => write_source(s, out),
        Element::Vcvs(c) | Element::Vccs(c) => {
            out.push_str(&format!(
                "{} {} {} {} {} {{{}}}",
                c.name, c.n_plus, c.n_minus, c.control_plus, c.control_minus, c.gain
            ));
        }
        Element::Ccvs(s) | Element::Cccs(s) => {
            out.push_str(&format!(
                "{} {} {} {} {{{}}}",
                s.name, s.n_plus, s.n_minus, s.sensing, s.gain
            ));
        }
        Element::Coupling(k) => {
            out.push_str(&format!(
                "{} {} {} {{{}}}",
                k.name, k.inductor1, k.inductor2, k.k
            ));
        }
        Element::SubcktInstance(x) => {
            out.push_str(&x.name);
            for node in &x.nodes {
                out.push_str(&format!(" {node}"));
            }
            out.push_str(&format!(" {}", x.subckt));
            write_params(&x.params, out, sources);
        }
    }
}

fn write_two_terminal(e: &TwoTerminal, out: &mut String) {
    out.push_str(&format!(
        "{} {} {} {{{}}}",
        e.name, e.n_plus, e.n_minus, e.value
    ));
    write_params(&e.params, out, None);
}

fn write_params(params: &[(String, Expr)], out: &mut String, sources: Option<&SourceMap>) {
    for (name, value) in params {
        // Keep the original spelling only if normalizing it would reorder
        // the call. Check that it still describes the value in an edited deck.
        let printed = value.to_string();
        let text = sources
            .and_then(|s| parameter_spelling(value, s))
            .filter(|text| binds_early(text) != binds_early(&printed))
            .filter(|text| {
                parse_at(text, value.span.file, value.span.start as usize)
                    .is_ok_and(|original| original == *value)
            })
            .unwrap_or(&printed);
        out.push_str(&format!(" {name}={{{text}}}"));
    }
}

fn write_source(s: &Source, out: &mut String) {
    out.push_str(&format!("{} {} {}", s.name, s.n_plus, s.n_minus));
    if let Some(dc) = &s.dc {
        out.push_str(&format!(" dc {{{dc}}}"));
    }
    if let Some(ac) = &s.ac {
        out.push_str(&format!(" ac {{{}}}", ac.magnitude));
        if let Some(phase) = &ac.phase {
            out.push_str(&format!(" {{{phase}}}"));
        }
    }
    if let Some(waveform) = &s.waveform {
        out.push(' ');
        write_waveform(waveform, out);
    }
}

fn write_optional(values: &[Option<&Expr>], out: &mut String) {
    let last = values.iter().rposition(Option::is_some);
    if let Some(last) = last {
        for value in &values[..=last] {
            match value {
                Some(v) => out.push_str(&format!(" {{{v}}}")),
                None => out.push_str(" {0}"),
            }
        }
    }
}

fn write_waveform(waveform: &Waveform, out: &mut String) {
    match waveform {
        Waveform::Pulse {
            v1,
            v2,
            td,
            tr,
            tf,
            pw,
            per,
        } => {
            out.push_str(&format!("pulse({{{v1}}} {{{v2}}}"));
            write_optional(
                &[
                    td.as_ref(),
                    tr.as_ref(),
                    tf.as_ref(),
                    pw.as_ref(),
                    per.as_ref(),
                ],
                out,
            );
            out.push(')');
        }
        Waveform::Sin {
            vo,
            va,
            freq,
            td,
            theta,
            phase,
        } => {
            out.push_str(&format!("sin({{{vo}}} {{{va}}}"));
            write_optional(
                &[freq.as_ref(), td.as_ref(), theta.as_ref(), phase.as_ref()],
                out,
            );
            out.push(')');
        }
        Waveform::Pwl { points } => {
            out.push_str("pwl(");
            for (i, (t, v)) in points.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                out.push_str(&format!("{{{t}}} {{{v}}}"));
            }
            out.push(')');
        }
        Waveform::Exp {
            v1,
            v2,
            td1,
            tau1,
            td2,
            tau2,
        } => {
            out.push_str(&format!("exp({{{v1}}} {{{v2}}}"));
            write_optional(
                &[td1.as_ref(), tau1.as_ref(), td2.as_ref(), tau2.as_ref()],
                out,
            );
            out.push(')');
        }
    }
}

/// Writes the whole deck: the title line followed by every statement.
pub fn write_deck(deck: &Deck, out: &mut impl fmt::Write) -> fmt::Result {
    writeln!(out, "{}", deck.title)?;
    let mut text = String::new();
    for statement in &deck.statements {
        let sources = match statement {
            Statement::SubcktDef(_) | Statement::Element(Element::SubcktInstance(_)) => {
                Some(&deck.sources)
            }
            _ => None,
        };
        text.clear();
        write_statement_in(statement, &mut text, sources);
        out.write_str(&text)?;
    }
    Ok(())
}

impl fmt::Display for Statement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        write_statement(self, &mut out);
        f.write_str(&out)
    }
}

impl fmt::Display for Element {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        write_element(self, &mut out);
        f.write_str(&out)
    }
}

#[cfg(test)]
mod tests {
    use crate::Parser;

    #[test]
    fn printed_deck_parses_back_to_the_same_tree() {
        let deck = Parser::new()
            .parse_str(
                "Title\n.param a=1k b={a*2}\n.global gnd\n.temp 27\n.option nopage reltol=1e-4\n.ic v(1)={a} v(2)=-1\n.nodeset v(3)=1\n\
                 .dc v1 0 5 0.5 v2 0 1 0.1\n.ac dec 10 1 100meg\n.tran 1u 1m 0 0.5u uic\n.op\n\
                 R1 1 2 1k m=2\nX1 a b s p=1 q={a}\nC1 2 0 1u ic=1m\nV1 1 0 DC 5 AC 1 90 PULSE(0 1 1u 2u 3u 4u 5u)\nV2 2 0 SINE(0 1 1k 1m 2 3)\n\
                 V3 3 0 PWL(0 0 1m 1)\nI1 0 4 EXP(0 1 1 2 3 4)\nE1 4 0 1 2 2\nG1 0 4 1 2 0.5\nF1 0 4 v1 2\nH1 5 0 v1 3\nK1 l1 l2 0.9\n\
                 .subckt s p n param: r=1k c={r*1u}\nR1 p n {r}\n.subckt inner x\n.ends inner\nX2 p 0 inner\n.ends s\n.end\n",
            )
            .unwrap();
        let text = deck.to_string();
        let reparsed = Parser::new().parse_str(&text).unwrap();
        assert_eq!(reparsed, deck);
        assert_eq!(reparsed.to_string(), text);
        assert!(
            text.starts_with("Title\n.param a={1000.0} b={a * 2.0}\n"),
            "{text}"
        );
        assert!(
            text.contains(".ac dec {10.0} {1.0} {100000000.0}\n"),
            "{text}"
        );
        assert!(
            text.contains(".tran {1e-6} {0.001} {0.0} {5e-7} uic\n"),
            "{text}"
        );
        assert!(text.contains("v1 1 0 dc {5.0} ac {1.0} {90.0} pulse({0.0} {1.0} {1e-6} {2e-6} {3e-6} {4e-6} {4.9999999999999996e-6})\n"), "{text}");
        assert!(
            text.contains(".subckt s p n params: r={1000.0} c={r * 1e-6}\n"),
            "{text}"
        );
        assert!(text.contains(".ends s\n.end\n"), "{text}");
    }
}
