//! The body of one lane, cut into several methods when it is long.
//!
//! rustc's cost for one function grows much faster than the function: the
//! block of a large compact model, written as one `evaluate`, exhausts the
//! memory of a host when it is optimized and kills the compiler when it
//! carries debug information (`docs/profile/psp-compile.md`). A long body
//! is therefore written as a sequence of `#[inline(never)]` methods, each a
//! run of whole statements in the order they had. A value one part computes
//! and a later one reads goes through an array on the heap, one per scalar
//! type; a value that reads no other local is written again where it is
//! read. A short body is written as it was.
//!
//! The cut works on the statements the emitter wrote, one unit each: a unit
//! is a `let`, a call or a whole loop, so no part ever divides a scope.

use std::collections::{HashMap, HashSet};

/// The size of a part: its lines and the locals they name, each name an
/// upper bound on a value the part has to declare. A body of more than this
/// many lines is cut.
pub(super) const PART_SIZE: usize = 2000;

/// The error terms one `let` of a long lane check joins.
const CHECK_TERMS: usize = 256;

/// The indent of a statement of the lane body.
const INDENT: &str = "            ";

/// The method being written and what its parts take beside the scratch.
pub(super) struct Method<'a> {
    /// The name of the trait method, which the parts' names begin with.
    pub name: &'a str,
    /// The parameters of the trait method after `&self, v: &[f64]`.
    pub parameters: &'a str,
    /// The same parameters as arguments of a call.
    pub arguments: &'a str,
}

/// A method body, and the methods it calls.
pub(super) struct Body {
    /// The lines of the trait method from its lane loop on.
    pub lane_loop: Vec<String>,
    /// The part methods, for an inherent `impl`; empty for a short body.
    pub parts: Vec<String>,
}

/// The statement that reports a lane as invalid when any of `terms` holds,
/// appended to `units`. A long list of terms is joined in pieces, so that no
/// one expression, and no one part, reads all of them.
pub(super) fn check(units: &mut Vec<Vec<String>>, terms: &[String], report: &str, long: bool) {
    if terms.is_empty() {
        return;
    }
    let mut joined: Vec<String> = terms.to_vec();
    if long && terms.len() > CHECK_TERMS {
        joined.clear();
        for (k, piece) in terms.chunks(CHECK_TERMS).enumerate() {
            units.push(vec![format!(
                "{INDENT}let bad_lane{k}: bool = {};",
                piece.join(" || ")
            )]);
            joined.push(format!("bad_lane{k}"));
        }
    }
    units.push(vec![
        format!("{INDENT}if {} {{", joined.join(" || ")),
        format!("{INDENT}    {report}"),
        format!("{INDENT}}}"),
    ]);
}

/// Whether a body of these units is cut into parts.
pub(super) fn is_long(units: &[Vec<String>], part_size: usize) -> bool {
    units.iter().map(Vec::len).sum::<usize>() > part_size
}

/// A local the lane body declares at its own level.
struct Local<'a> {
    name: &'a str,
    ty: &'a str,
    unit: usize,
    /// Whether it reads no other local, so that a part can write it again.
    leaf: bool,
}

/// The identifiers of `line` that can name a local: not a field or method
/// after a `.`, and not the suffix of a number.
fn identifiers(line: &str) -> impl Iterator<Item = &str> {
    let bytes = line.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut at = 0;
    std::iter::from_fn(move || {
        while at < bytes.len() {
            if !word(bytes[at]) {
                at += 1;
                continue;
            }
            let start = at;
            while at < bytes.len() && word(bytes[at]) {
                at += 1;
            }
            let field =
                start > 0 && bytes[start - 1] == b'.' && !(start > 1 && bytes[start - 2] == b'.');
            if !field && !bytes[start].is_ascii_digit() {
                return Some(&line[start..at]);
            }
        }
        None
    })
}

/// The locals the units declare, in order.
fn locals(units: &[Vec<String>]) -> (Vec<Local<'_>>, HashMap<&str, usize>) {
    let mut found: Vec<Local> = Vec::new();
    let mut named: HashMap<&str, usize> = HashMap::new();
    for (unit, lines) in units.iter().enumerate() {
        for line in lines {
            let Some(rest) = line
                .strip_prefix(INDENT)
                .and_then(|l| l.strip_prefix("let "))
            else {
                continue;
            };
            let mutable = rest.starts_with("mut ");
            let rest = rest.strip_prefix("mut ").unwrap_or(rest);
            let (left, value) = rest.split_once(" = ").expect("a `let` with a value");
            let (name, stated) = match left.split_once(": ") {
                Some((name, ty)) => (name, Some(ty)),
                None => (left, None),
            };
            let ty = stated.unwrap_or_else(|| {
                if name.starts_with("bad_") {
                    "bool"
                } else if name.starts_with('d') {
                    "f64"
                } else {
                    // The local of a carried variable takes the type of
                    // its initial value.
                    let initial = value.trim_end_matches(';');
                    found[named[initial]].ty
                }
            });
            let leaf = !mutable && identifiers(value).all(|word| !named.contains_key(word));
            named.insert(name, found.len());
            found.push(Local {
                name,
                ty,
                unit,
                leaf,
            });
        }
    }
    (found, named)
}

/// The lane loop of `method` over `units`, and the parts it calls when the
/// body is long.
pub(super) fn write(method: &Method, units: Vec<Vec<String>>, part_size: usize) -> Body {
    if !is_long(&units, part_size) {
        let mut lane_loop = vec!["        for lane in 0..lanes {".to_owned()];
        lane_loop.extend(units.into_iter().flatten());
        lane_loop.push("        }".to_owned());
        return Body {
            lane_loop,
            parts: Vec::new(),
        };
    }
    let (locals, named) = locals(&units);
    // The units of each part.
    let mut ranges = Vec::new();
    let (mut start, mut held) = (0, 0);
    for (unit, lines) in units.iter().enumerate() {
        let names = lines
            .iter()
            .flat_map(|line| identifiers(line))
            .filter(|word| named.contains_key(word))
            .count();
        held += lines.len() + names;
        if held >= part_size || unit + 1 == units.len() {
            ranges.push(start..unit + 1);
            (start, held) = (unit + 1, 0);
        }
    }
    // What each part reads of the parts before it, and which of those values
    // it writes again itself.
    let mut imports = Vec::with_capacity(ranges.len());
    let mut slots: HashMap<usize, usize> = HashMap::new();
    let mut counts: [usize; 3] = [0; 3];
    let kind = |ty: &str| match ty {
        "f64" => 0,
        "i32" => 1,
        "bool" => 2,
        other => unreachable!("a local of type {other} is read from another part"),
    };
    for range in &ranges {
        let mut seen = HashSet::new();
        let mut read = Vec::new();
        for line in units[range.clone()].iter().flatten() {
            for word in identifiers(line) {
                let Some(&at) = named.get(word) else {
                    continue;
                };
                if locals[at].unit >= range.start || !seen.insert(at) {
                    continue;
                }
                read.push(at);
                if !locals[at].leaf {
                    slots.entry(at).or_insert_with(|| {
                        let count = &mut counts[kind(locals[at].ty)];
                        *count += 1;
                        *count - 1
                    });
                }
            }
        }
        read.sort_unstable();
        imports.push(read);
    }
    const ARRAYS: [(&str, &str, &str); 3] = [
        ("reals", "f64", "0.0"),
        ("integers", "i32", "0"),
        ("flags", "bool", "false"),
    ];
    // The line that declares a leaf, to write it again.
    let declaration = |local: &Local| {
        let start = format!("{INDENT}let {}: ", local.name);
        let untyped = format!("{INDENT}let {} = ", local.name);
        units[local.unit]
            .iter()
            .find(|line| line.starts_with(&start) || line.starts_with(&untyped))
            .expect("the declaration of a local")
            .replacen(INDENT, "        ", 1)
    };
    let mut lane_loop = Vec::new();
    for ((array, ty, zero), count) in ARRAYS.iter().zip(counts) {
        lane_loop.push(format!(
            "        let mut {array}: Box<[{ty}; {count}]> = Box::new([{zero}; {count}]);"
        ));
    }
    lane_loop.push("        for lane in 0..lanes {".to_owned());
    let mut parts = Vec::new();
    for (k, (range, read)) in ranges.iter().zip(&imports).enumerate() {
        let name = format!("{}_part{k}", method.name);
        lane_loop.push(format!(
            "            self.{name}(v, {}, lane, &mut reals, &mut integers, &mut flags);",
            method.arguments
        ));
        parts.push(String::new());
        parts.push("    #[inline(never)]".to_owned());
        parts.push(
            "    #[allow(unused_variables, unused_mut, clippy::too_many_arguments)]".to_owned(),
        );
        parts.push(format!(
            "    fn {name}(&self, v: &[f64], {}, lane: usize, {}) {{",
            method.parameters,
            ARRAYS
                .iter()
                .zip(counts)
                .map(|((array, ty, _), count)| format!("{array}: &mut [{ty}; {count}]"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        parts.push("        let lanes = out.lanes();".to_owned());
        for &at in read {
            let local = &locals[at];
            if local.leaf {
                parts.push(declaration(local));
            } else {
                parts.push(format!(
                    "        let {}: {} = {}[{}];",
                    local.name,
                    local.ty,
                    ARRAYS[kind(local.ty)].0,
                    slots[&at]
                ));
            }
        }
        // The statements keep the indent they had inside the lane loop.
        parts.extend(units[range.clone()].iter().flatten().cloned());
        for (at, local) in locals.iter().enumerate() {
            if range.contains(&local.unit) {
                if let Some(slot) = slots.get(&at) {
                    parts.push(format!(
                        "        {}[{slot}] = {};",
                        ARRAYS[kind(local.ty)].0,
                        local.name
                    ));
                }
            }
        }
        parts.push("    }".to_owned());
    }
    lane_loop.push("        }".to_owned());
    Body { lane_loop, parts }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(statements: &[&[&str]]) -> Vec<Vec<String>> {
        statements
            .iter()
            .map(|lines| lines.iter().map(|l| format!("{INDENT}{l}")).collect())
            .collect()
    }

    const METHOD: Method = Method {
        name: "evaluate",
        parameters: "out: &mut Linearized",
        arguments: "out",
    };

    #[test]
    fn a_short_body_stays_as_it_was() {
        let body = write(&METHOD, units(&[&["let n0: f64 = v[lane];"]]), 1);
        assert!(body.parts.is_empty());
        assert_eq!(
            body.lane_loop,
            [
                "        for lane in 0..lanes {",
                "            let n0: f64 = v[lane];",
                "        }",
            ]
        );
    }

    #[test]
    fn a_long_body_passes_values_between_its_parts() {
        let body = write(
            &METHOD,
            units(&[
                &["let n0: i32 = self.columns.n1[lane];"],
                &["let n1: i32 = n0 + 1;"],
                &[
                    "let mut c2 = n1;",
                    "let mut bad_n3 = false;",
                    "loop {",
                    "    break;",
                    "}",
                ],
                &["out.set_current(0, lane, f64::from(c2 + n0));"],
                &["if bad_n3 {", "}"],
            ]),
            1,
        );
        let parts = body.parts.join("\n");
        // A value that reads no local is written again, not passed: the
        // field `n1` of the columns is not the local `n1`.
        assert_eq!(parts.matches("let n0: i32 = self.columns.n1").count(), 3);
        // `n1`, and the carried local with the type of its initial value.
        assert!(parts.contains("integers[0] = n1;"));
        assert!(parts.contains("let n1: i32 = integers[0];"));
        assert!(parts.contains("integers[1] = c2;"));
        assert!(parts.contains("let c2: i32 = integers[1];"));
        assert!(parts.contains("flags[0] = bad_n3;"));
        assert!(parts.contains("let bad_n3: bool = flags[0];"));
        assert!(body.lane_loop[1].contains("Box<[i32; 2]>"));
    }

    #[test]
    fn a_long_check_is_joined_in_pieces() {
        let terms: Vec<String> = (0..CHECK_TERMS + 1).map(|k| format!("t{k}")).collect();
        let mut long = Vec::new();
        check(&mut long, &terms, "report();", true);
        assert_eq!(long.len(), 3);
        assert_eq!(long[2][0], format!("{INDENT}if bad_lane0 || bad_lane1 {{"));
        let mut short = Vec::new();
        check(&mut short, &terms, "report();", false);
        assert_eq!(short.len(), 1);
    }
}
