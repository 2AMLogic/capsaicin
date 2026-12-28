//! The body of one lane, cut into several methods when it is long.
//!
//! rustc's cost for one function grows much faster than the function: the
//! block of a large compact model, written as one `evaluate`, exhausts the
//! memory of a host when it is optimized and kills the compiler when it
//! carries debug information (`docs/profile/psp-compile.md`). A long body
//! is therefore written as a sequence of `#[inline(never)]` methods, each a
//! run of whole statements in the order they had. A value one part computes
//! and a later one reads goes through a thread-local array, one per scalar
//! type. A value that reads no other local is written again where it is
//! read. A short body is written as it was.
//!
//! The cut works on the statements the emitter wrote, one unit each: a unit
//! is a `let`, a call or a whole loop, so no part ever divides a scope.

use std::collections::{hash_map::Entry, HashMap, HashSet};

/// The size of a part: its lines and the locals they name, each name an
/// upper bound on a value the part has to declare. A body of more than this
/// many lines is cut.
pub(super) const PART_SIZE: usize = 2000;

/// The error terms one `let` of a long lane check joins.
const CHECK_TERMS: usize = 256;
const CHECK_LINES: usize = 3;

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
    /// The statement that invalidates a lane on evaluation error.
    pub invalidate: &'a str,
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
fn check(units: &mut Vec<Vec<String>>, terms: &[String], report: &str, long: bool) {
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
    let check: [String; CHECK_LINES] = [
        format!("{INDENT}if {} {{", joined.join(" || ")),
        format!("{INDENT}    {report}"),
        format!("{INDENT}}}"),
    ];
    units.push(check.into());
}

/// A local the lane body declares at its own level.
struct Local<'a> {
    name: &'a str,
    ty: &'a str,
    unit: usize,
    declaration: &'a str,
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
fn locals(units: &[Vec<String>]) -> Result<(Vec<Local<'_>>, HashMap<&str, usize>), String> {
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
            let (left, value) = rest.split_once(" = ").ok_or_else(|| {
                format!("cannot split a declaration without an initializer: {rest}")
            })?;
            let (name, ty) = match left.split_once(": ") {
                Some((name, ty)) => (name, ty),
                None if left.starts_with("bad_") => (left, "bool"),
                None if left.starts_with('d') => (left, "f64"),
                None => {
                    // The local of a carried variable takes the type of
                    // its initial value.
                    let initial = value.trim_end_matches(';');
                    let &at = named.get(initial).ok_or_else(|| {
                        format!("cannot determine the type of {left} when splitting the evaluation")
                    })?;
                    (left, found[at].ty)
                }
            };
            let leaf = !mutable && identifiers(value).all(|word| !named.contains_key(word));
            named.insert(name, found.len());
            found.push(Local {
                name,
                ty,
                unit,
                declaration: line,
                leaf,
            });
        }
    }
    Ok((found, named))
}

/// The lane loop of `method` over `units`, and the parts it calls when the
/// body is long.
pub(super) fn write(
    method: &Method,
    mut units: Vec<Vec<String>>,
    invalid: &[String],
    part_size: usize,
) -> Result<Body, String> {
    let check_lines = if invalid.is_empty() { 0 } else { CHECK_LINES };
    let long = units.iter().map(Vec::len).sum::<usize>() + check_lines > part_size;
    check(&mut units, invalid, method.invalidate, long);
    if !long {
        let mut lane_loop = vec!["        for lane in 0..lanes {".to_owned()];
        lane_loop.extend(units.into_iter().flatten());
        lane_loop.push("        }".to_owned());
        return Ok(Body {
            lane_loop,
            parts: Vec::new(),
        });
    }
    let (locals, named) = locals(&units)?;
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
    const ARRAYS: [(&str, &str); 3] = [("reals", "f64"), ("integers", "i32"), ("flags", "bool")];
    let mut slots = HashMap::new();
    let mut counts = [0; ARRAYS.len()];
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
                let local = &locals[at];
                if local.leaf {
                    continue;
                }
                if let Entry::Vacant(entry) = slots.entry(at) {
                    let kind = ARRAYS
                        .iter()
                        .position(|&(_, ty)| ty == local.ty)
                        .ok_or_else(|| {
                            format!(
                                "cannot pass local {} of type {} between parts of {}",
                                local.name, local.ty, method.name
                            )
                        })?;
                    entry.insert((ARRAYS[kind].0, counts[kind]));
                    counts[kind] += 1;
                }
            }
        }
        read.sort_unstable();
        imports.push(read);
    }
    // The dimensions are known at emission. Const-initialized thread-local
    // storage keeps even a large model's arrays off the call stack and lets
    // threads evaluate the same block independently. The parts call no user
    // code, and each lane writes every carried value before reading it.
    let [reals, integers, flags] = counts;
    let array_types = format!("([f64; {reals}], [i32; {integers}], [bool; {flags}])");
    let zeros = format!("([0.0; {reals}], [0; {integers}], [false; {flags}])");
    let parameters = ARRAYS
        .iter()
        .zip(counts)
        .map(|((array, ty), count)| format!("{array}: &mut [{ty}; {count}]"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut lane_loop = vec![
        "        ::std::thread_local! {".to_owned(),
        format!("            static SCRATCH: ::std::cell::RefCell<{array_types}> ="),
        format!("                const {{ ::std::cell::RefCell::new({zeros}) }};"),
        "        }".to_owned(),
        "        SCRATCH.with_borrow_mut(|(reals, integers, flags)| {".to_owned(),
        "            for lane in 0..lanes {".to_owned(),
    ];
    let mut parts = Vec::new();
    for (k, (range, read)) in ranges.iter().zip(&imports).enumerate() {
        let name = format!("{}_part{k}", method.name);
        lane_loop.push(format!(
            "                self.{name}(v, {}, lane, reals, integers, flags);",
            method.arguments
        ));
        parts.push(String::new());
        parts.push("    #[inline(never)]".to_owned());
        parts.push(
            "    #[allow(unused_variables, unused_mut, clippy::too_many_arguments)]".to_owned(),
        );
        parts.push(format!(
            "    fn {name}(&self, v: &[f64], {}, lane: usize, {parameters}) {{",
            method.parameters
        ));
        parts.push("        let lanes = out.lanes();".to_owned());
        for &at in read {
            let local = &locals[at];
            if let Some((array, slot)) = slots.get(&at) {
                parts.push(format!(
                    "        let {}: {} = {array}[{slot}];",
                    local.name, local.ty,
                ));
            } else {
                parts.push(local.declaration.replacen(INDENT, "        ", 1));
            }
        }
        // The statements keep the indent they had inside the lane loop.
        parts.extend(units[range.clone()].iter().flatten().cloned());
        for (at, local) in locals.iter().enumerate() {
            if range.contains(&local.unit) {
                if let Some((array, slot)) = slots.get(&at) {
                    parts.push(format!("        {array}[{slot}] = {};", local.name));
                }
            }
        }
        parts.push("    }".to_owned());
    }
    lane_loop.push("            }".to_owned());
    lane_loop.push("        });".to_owned());
    Ok(Body { lane_loop, parts })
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
        invalidate: "report();",
    };

    #[test]
    fn a_short_body_stays_as_it_was() {
        let body = write(&METHOD, units(&[&["let n0: f64 = v[lane];"]]), &[], 1).unwrap();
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
            &[],
            1,
        )
        .unwrap();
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
        assert!(parts.contains("integers: &mut [i32; 2]"));
    }

    #[test]
    fn an_unsupported_type_crossing_parts_is_an_error() {
        let result = write(
            &METHOD,
            units(&[
                &["let n0: f64 = v[lane];"],
                &["let lost_1: Option<&str> = if n0 != 0.0 { Some(\"gain\") } else { None };"],
                &["let lost_2: Option<&str> = lost_1;"],
            ]),
            &[],
            1,
        );
        let Err(error) = result else {
            panic!("the splitter carried an unsupported type");
        };
        assert_eq!(
            error,
            "cannot pass local lost_1 of type Option<&str> between parts of evaluate"
        );
    }

    #[test]
    fn the_check_is_counted_when_deciding_to_split_the_body() {
        let terms: Vec<String> = (0..CHECK_TERMS + 1).map(|k| format!("t{k}")).collect();
        let original = units(&[&["let n0: f64 = v[lane];"]]);
        let long = write(&METHOD, original.clone(), &terms, CHECK_LINES).unwrap();
        assert!(long
            .parts
            .join("\n")
            .contains("if bad_lane0 || bad_lane1 {"));
        let short = write(&METHOD, original, &terms, CHECK_LINES + 1).unwrap();
        assert!(short.parts.is_empty());
        assert!(short.lane_loop.join("\n").contains("if t0 || t1"));
    }
}
