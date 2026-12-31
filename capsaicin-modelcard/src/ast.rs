//! The statements a library file is made of, and the parser that turns one
//! logical statement into one.

use std::path::Path;
use std::sync::Arc;

use capsaicin_netlist::expr::normalize_param_name;

use crate::error::{Error, Location};
use crate::expr;

/// The value of a parameter as written: a plain number, or an expression
/// with its braces or quotes removed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ParamValue {
    Num(f64),
    Expr(Box<str>),
}

impl ParamValue {
    pub(crate) fn from_text(text: &str) -> Self {
        let inner = unwrap(text);
        match expr::parse_number(inner) {
            Some(n) => Self::Num(n),
            None => Self::Expr(inner.into()),
        }
    }
}

/// A `name = value` assignment and where its name was written.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Param {
    pub name: Box<str>,
    pub value: ParamValue,
    pub location: Location,
}

/// A `.model` card.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ModelCard {
    pub name: Box<str>,
    /// `nmos`, `pmos`, `d`, `r`, ...
    pub kind: Box<str>,
    pub params: Vec<Param>,
    /// Text the assignment parser could not interpret, such as `xikf 4`,
    /// with the location of its first word. Consumers requiring the whole
    /// card must reject or interpret these words.
    pub unparsed: Option<(String, Location)>,
    pub location: Location,
}

impl ModelCard {
    pub(crate) fn param(&self, name: &str) -> Option<&ParamValue> {
        self.params
            .iter()
            .find(|p| &*p.name == name)
            .map(|p| &p.value)
    }
}

/// The expression of an `.if` or `.elseif`, and where it was written.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Condition {
    pub text: Box<str>,
    pub location: Location,
}

/// One arm of a conditional block: the arm is read when every condition
/// before it is false and its own, which `.else` does not have, is true.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct Arm {
    pub earlier: Vec<Condition>,
    pub when: Option<Condition>,
}

/// One element or subcircuit call: `M`, `X`, `R`, ...
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Element {
    pub name: Box<str>,
    pub nodes: Vec<Box<str>>,
    /// The model name, subcircuit name or value that follows the nodes.
    /// A resistor keeps its delimiters to distinguish a braced or quoted
    /// expression from a bare model name.
    pub target: Option<Box<str>>,
    pub params: Vec<Param>,
    /// The arms of the `.if` blocks around the element, outermost first.
    pub guard: Vec<Arm>,
    pub location: Location,
}

impl Element {
    /// The device letter: `m` for a MOSFET, `x` for a subcircuit call.
    pub fn kind(&self) -> char {
        self.name.chars().next().unwrap_or('?')
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Statement {
    Param(Vec<Param>, Location),
    Global(Vec<Box<str>>, Location),
    Model(Arc<ModelCard>),
    /// `.subckt name nodes... [defaults]`: the header, before its body.
    SubcktStart {
        name: Box<str>,
        ports: Vec<Box<str>>,
        defaults: Vec<Param>,
        location: Location,
    },
    Ends(Option<Box<str>>, Location),
    Element(Element),
    Include(Box<str>, Location),
    /// `.lib name`: the start of a named section in this file.
    LibStart(Box<str>, Location),
    /// `.lib "file" section`: read `section` of `file` here.
    LibReference(Box<str>, Box<str>, Location),
    EndLib(Option<Box<str>>, Location),
    Option(Vec<(Box<str>, Option<ParamValue>)>, Location),
    End(Location),
    /// `.if (condition)`.
    If(Condition),
    ElseIf(Condition),
    Else(Location),
    EndIf(Location),
    /// Any other dot-statement; kept so the count of statements is honest.
    Other(Box<str>, Location),
}

impl Statement {
    pub(crate) fn location(&self) -> &Location {
        match self {
            Statement::Param(_, l)
            | Statement::Global(_, l)
            | Statement::Ends(_, l)
            | Statement::Include(_, l)
            | Statement::LibStart(_, l)
            | Statement::LibReference(_, _, l)
            | Statement::EndLib(_, l)
            | Statement::Option(_, l)
            | Statement::Else(l)
            | Statement::EndIf(l)
            | Statement::End(l)
            | Statement::Other(_, l) => l,
            Statement::Model(m) => &m.location,
            Statement::SubcktStart { location, .. } => location,
            Statement::Element(e) => &e.location,
            Statement::If(c) | Statement::ElseIf(c) => &c.location,
        }
    }
}

/// Parses one logical statement.
pub(crate) fn parse_statement(
    text: &str,
    line: usize,
    file: &Arc<Path>,
) -> Result<Statement, Error> {
    let words = Words::split(text);
    let at = |column: usize| Location::new(file, line, column);
    let first = &words[0];
    let keyword = first.text.to_ascii_lowercase();
    let rest = words.view(1);
    if !keyword.starts_with('.') {
        return element(first, rest, at);
    }
    // `.if(a == 0)` is as good as `.if (a == 0)`.
    let directive = keyword.split('(').next().unwrap_or_default();
    let condition = || {
        let expression = text.trim_ascii()[directive.len()..].trim_ascii();
        if expression.is_empty() {
            return Err(Error::new(format!("`{directive}` needs a condition")).at(at(first.column)));
        }
        Ok(Condition {
            text: unwrap(expression).into(),
            location: at(first.column),
        })
    };
    match directive {
        ".if" => return Ok(Statement::If(condition()?)),
        ".elseif" => return Ok(Statement::ElseIf(condition()?)),
        ".else" => return Ok(Statement::Else(at(first.column))),
        ".endif" => return Ok(Statement::EndIf(at(first.column))),
        _ => {}
    }
    let mut positionals = rest.positionals();
    match keyword.as_str() {
        ".model" => model_card(&words, at),
        ".subckt" => {
            let name = positionals
                .next()
                .ok_or_else(|| Error::new("`.subckt` needs a name").at(at(first.column)))?;
            let mut ports = Vec::new();
            for word in positionals.take_while(|w| !w.eq_ignore_ascii_case("params:")) {
                ports.push(word.into());
            }
            Ok(Statement::SubcktStart {
                name: name.to_ascii_lowercase().into(),
                ports,
                defaults: rest.pairs(&at),
                location: at(first.column),
            })
        }
        ".ends" => Ok(Statement::Ends(
            positionals.next().map(Into::into),
            at(first.column),
        )),
        ".param" | ".params" => {
            if let Some(word) = positionals.next() {
                return Err(Error::new(format!(
                    "`.param` needs `name = value` pairs, found bare `{word}`"
                ))
                .at(at(first.column)));
            }
            Ok(Statement::Param(rest.pairs(&at), at(first.column)))
        }
        ".global" => Ok(Statement::Global(
            positionals.map(Into::into).collect(),
            at(first.column),
        )),
        ".include" | ".inc" => {
            let path = positionals.next().ok_or_else(|| {
                Error::new(format!("`{keyword}` needs a file")).at(at(first.column))
            })?;
            Ok(Statement::Include(path.into(), at(first.column)))
        }
        ".lib" => {
            let first_arg = positionals.next().ok_or_else(|| {
                Error::new("`.lib` needs a section or a file").at(at(first.column))
            })?;
            match positionals.next() {
                None => Ok(Statement::LibStart(first_arg.into(), at(first.column))),
                Some(section) => Ok(Statement::LibReference(
                    first_arg.into(),
                    section.to_ascii_lowercase().into(),
                    at(first.column),
                )),
            }
        }
        ".endl" => Ok(Statement::EndLib(
            positionals.next().map(Into::into),
            at(first.column),
        )),
        ".option" | ".options" => {
            let options = rest
                .pairs(&at)
                .into_iter()
                .map(|p| (p.name, Some(p.value)))
                .chain(positionals.map(|name| (name.into(), None)))
                .collect();
            Ok(Statement::Option(options, at(first.column)))
        }
        ".end" => Ok(Statement::End(at(first.column))),
        _ => Ok(Statement::Other(keyword.into_boxed_str(), at(first.column))),
    }
}

fn model_card(words: &Words, at: impl Fn(usize) -> Location) -> Result<Statement, Error> {
    let location = at(words[0].column);
    let name = words
        .words
        .get(1)
        .ok_or_else(|| Error::new("`.model` needs a name and a type").at(location.clone()))?;
    let name = unwrap(&name.text).to_ascii_lowercase();
    let kind = words
        .words
        .get(2)
        .filter(|word| assignment(&word.text).is_none())
        .ok_or_else(|| Error::new(format!("`.model {name}` needs a type")).at(location.clone()))?;
    let tail = words.view(3);
    // The statement lexer keeps parentheses together for expressions. A
    // model card can also group its entire list, so tokenize that list again.
    let group = match tail.words {
        [word] => word
            .text
            .strip_prefix('(')
            .and_then(|text| text.strip_suffix(')'))
            .map(|text| (Words::split(text), word.column)),
        _ => None,
    };
    let (params, offset) = match &group {
        Some((words, column)) => (words.view(0), *column),
        None => (tail, 0),
    };
    let parameter_at = |column| at(column + offset);
    let unparsed = if kind.text.contains('(') {
        Some((kind.text.clone(), at(kind.column)))
    } else {
        let mut unassigned = params.unassigned_words().peekable();
        unassigned
            .peek()
            .map(|word| parameter_at(word.column))
            .map(|location| {
                let text = unassigned
                    .map(|word| unwrap(&word.text))
                    .collect::<Vec<_>>()
                    .join(" ");
                (text, location)
            })
    };
    Ok(Statement::Model(Arc::new(ModelCard {
        name: name.into_boxed_str(),
        kind: unwrap(&kind.text).to_ascii_lowercase().into_boxed_str(),
        params: params.pairs(&parameter_at),
        unparsed,
        location,
    })))
}

fn element(
    first: &Word,
    rest: WordsView<'_>,
    at: impl Fn(usize) -> Location,
) -> Result<Statement, Error> {
    let name: Box<str> = first.text.to_ascii_lowercase().into();
    let mut positionals: Vec<_> = rest.positional_words().collect();
    let params = rest.pairs(&at);
    // A resistor, a capacitor or an inductor may carry its value as its own
    // letter's parameter (`r = ...`); then no word after its two nodes is
    // a value or a model.
    let kind = name.chars().next().unwrap_or('?');
    let value_parameter = matches!(kind, 'r' | 'c' | 'l')
        && params.iter().any(|p| p.name.parse::<char>() == Ok(kind));
    let target = if value_parameter {
        None
    } else if positionals.len() > 1 {
        positionals
            .pop()
            .map(|word| if kind == 'r' { word } else { unwrap(word) }.into())
    } else {
        None
    };
    let nodes: Vec<_> = positionals
        .into_iter()
        .map(|node| unwrap(node).into())
        .collect();
    if nodes.is_empty() {
        return Err(
            Error::new(format!("element `{name}` has no nodes: `{}`", first.text))
                .at(at(first.column)),
        );
    }
    Ok(Statement::Element(Element {
        name,
        nodes,
        target,
        params,
        guard: Vec::new(),
        location: at(first.column),
    }))
}

/// The words of one statement, split on whitespace outside quotes, braces
/// and parentheses.
struct Words {
    words: Vec<Word>,
}

struct Word {
    text: String,
    /// 1-based column of the word in the statement text.
    column: usize,
}

impl std::ops::Index<usize> for Words {
    type Output = Word;

    fn index(&self, index: usize) -> &Word {
        &self.words[index]
    }
}

impl Words {
    /// The words from `start` on: the keyword or element name is word 0.
    fn view(&self, start: usize) -> WordsView<'_> {
        WordsView {
            words: &self.words[start.min(self.words.len())..],
        }
    }

    fn split(text: &str) -> Self {
        let mut words = Vec::new();
        let bytes = text.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            while index < bytes.len() && bytes[index].is_ascii_whitespace() {
                index += 1;
            }
            if index >= bytes.len() {
                break;
            }
            let start = index;
            let mut depth = 0usize;
            let mut quote: Option<u8> = None;
            while index < bytes.len() {
                let c = bytes[index];
                if let Some(q) = quote {
                    if c == q {
                        quote = None;
                    }
                } else {
                    match c {
                        b'"' | b'\'' => quote = Some(c),
                        b'{' | b'(' => depth += 1,
                        b'}' | b')' => depth = depth.saturating_sub(1),
                        _ if c.is_ascii_whitespace() && depth == 0 => break,
                        _ => {}
                    }
                }
                index += 1;
            }
            words.push(Word {
                text: text[start..index].to_owned(),
                column: start + 1,
            });
        }
        Self { words }
    }
}

/// The words after the keyword or element name.
struct WordsView<'a> {
    words: &'a [Word],
}

impl WordsView<'_> {
    /// The spans of words that belong to a `name = value` assignment: the
    /// name, the `=` when it stands alone, and the value.
    ///
    /// A value in quotes or braces is one word. A bare value runs from the
    /// first word after the `=` to the word before the next assignment
    /// starts, so `.param x = 0.0 + S*AGAUSS(0,1,1) .param`-style
    /// expressions with spaces in them stay whole.
    fn assignments(&self) -> Vec<(usize, usize)> {
        let mut spans = Vec::new();
        let mut index = 0;
        while index < self.words.len() {
            let word = &self.words[index].text;
            let Some(eq) = assignment(word) else {
                index += 1;
                continue;
            };
            let mut first = index;
            let mut value = &word[eq + 1..];
            if eq == 0 {
                // `name = value` written with spaces: the name is the word
                // before the `=`.
                match index.checked_sub(1).map(|i| &self.words[i].text) {
                    Some(previous) if assignment(previous).is_none() => first = index - 1,
                    _ => {
                        index += 1;
                        continue;
                    }
                }
                value = "";
            }
            let mut next = index + 1;
            while value.is_empty() {
                match self.words.get(next) {
                    Some(w) => value = &w.text,
                    None => break,
                }
                next += 1;
            }
            // A bare value continues until the next assignment starts.
            let bare = !value.starts_with(['{', '\'', '"', '(']);
            if bare {
                while let Some(w) = self.words.get(next) {
                    if assignment(&w.text).is_some()
                        || self.words.get(next + 1).is_some_and(|w| w.text == "=")
                    {
                        break;
                    }
                    next += 1;
                }
            }
            spans.push((first, next));
            index = next;
        }
        spans
    }

    /// Words that are not part of an assignment, in order, with quotes off.
    fn positionals(&self) -> impl Iterator<Item = &str> {
        self.positional_words().map(unwrap)
    }

    fn positional_words(&self) -> impl Iterator<Item = &str> {
        self.unassigned_words().map(|word| word.text.as_str())
    }

    fn unassigned_words(&self) -> impl Iterator<Item = &Word> {
        let used = self.used();
        self.words
            .iter()
            .enumerate()
            .filter(move |(i, _)| !used[*i])
            .map(|(_, word)| word)
    }

    /// The `name = value` pairs, in order, with quotes and braces removed
    /// from the value, each located where its name stands.
    fn pairs(&self, at: &impl Fn(usize) -> Location) -> Vec<Param> {
        let mut pairs = Vec::new();
        for (first, next) in self.assignments() {
            let head = &self.words[first].text;
            let (name, mut value) = match assignment(head) {
                Some(eq) => (&head[..eq], head[eq + 1..].to_owned()),
                None => (head.as_str(), String::new()),
            };
            for word in &self.words[first + 1..next] {
                let text = word.text.strip_prefix('=').unwrap_or(&word.text);
                if !value.is_empty() && !text.is_empty() {
                    value.push(' ');
                }
                value.push_str(text);
            }
            pairs.push(Param {
                name: normalize_param_name(name).into_boxed_str(),
                value: ParamValue::from_text(value.trim_ascii()),
                location: at(self.words[first].column),
            });
        }
        pairs
    }

    fn used(&self) -> Vec<bool> {
        let mut used = vec![false; self.words.len()];
        for (first, next) in self.assignments() {
            let end = next.min(used.len());
            used[first..end].fill(true);
        }
        used
    }
}

/// The index in `text` of the `=` that assigns a value, if the word
/// carries one outside quotes and braces.
fn assignment(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    for (index, &c) in bytes.iter().enumerate() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            b'"' | b'\'' => quote = Some(c),
            b'{' | b'(' => depth += 1,
            b'}' | b')' => depth = depth.saturating_sub(1),
            b'=' if depth == 0 => return Some(index),
            _ => {}
        }
    }
    None
}

/// Removes one layer of braces or quotes from `text` when it wraps it.
fn unwrap(text: &str) -> &str {
    let bytes = text.as_bytes();
    if bytes.len() >= 2 {
        let (first, last) = (bytes[0], bytes[bytes.len() - 1]);
        if (first == b'{' && last == b'}')
            || (first == b'(' && last == b')')
            || (first == b'\'' && last == b'\'')
            || (first == b'"' && last == b'"')
        {
            return &text[1..text.len() - 1];
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Statement, Error> {
        parse_statement(text, 7, &Arc::from(Path::new("/lib/spice/test.spice")))
    }

    fn nv(p: &Param) -> (&str, &ParamValue) {
        (&p.name, &p.value)
    }

    fn model(text: &str) -> ModelCard {
        match parse(text).unwrap() {
            Statement::Model(m) => (*m).clone(),
            other => panic!("not a model: {other:?}"),
        }
    }

    fn element(text: &str) -> Element {
        match parse(text).unwrap() {
            Statement::Element(e) => e,
            other => panic!("not an element: {other:?}"),
        }
    }

    #[test]
    fn model_card_with_bounds_and_expressions() {
        let m = model(".model sky130_fd_pr__nfet_01v8__model.0 nmos lmin = 2.0e-05 lmax = 0.0001 wmin = 7.0e-06 wmax = 0.0001 level = 54.0 toxe = {4.148e-09+MC_MM_SWITCH*AGAUSS(0,1.0,1)*(4.148e-9*1.0*(sky130_fd_pr__nfet_01v8__toxe_slope/sqrt(l*w*mult)))} vth0 = {-0.1052686+1}");
        assert_eq!(&*m.name, "sky130_fd_pr__nfet_01v8__model.0");
        assert_eq!(&*m.kind, "nmos");
        assert_eq!(m.params.len(), 7);
        assert_eq!(nv(&m.params[0]), ("lmin", &ParamValue::Num(2.0e-5)));
        assert_eq!(nv(&m.params[3]), ("wmax", &ParamValue::Num(1.0e-4)));
        assert_eq!(nv(&m.params[4]), ("level", &ParamValue::Num(54.0)));
        assert_eq!(
            m.params[5].value,
            ParamValue::Expr(
                "4.148e-09+MC_MM_SWITCH*AGAUSS(0,1.0,1)*(4.148e-9*1.0*(sky130_fd_pr__nfet_01v8__toxe_slope/sqrt(l*w*mult)))"
                    .into()
            )
        );
        assert_eq!(
            nv(&m.params[6]),
            ("vth0", &ParamValue::Expr("-0.1052686+1".into()))
        );
        assert_eq!(m.param("level"), Some(&ParamValue::Num(54.0)));
        assert_eq!(m.param("nope"), None);
    }

    #[test]
    fn model_card_with_no_spaces_and_quoted_references() {
        let m = model(".MODEL nfet_06v0.0 nmos + a0=0.72499969 cgdl='1.5e-010*nfet_06v0_cgdo' noia='nfet_06v0_noia' vth0='0.67314+nfet_06v0_vth0' level=54");
        assert_eq!(&*m.name, "nfet_06v0.0");
        assert_eq!(nv(&m.params[0]), ("a0", &ParamValue::Num(0.72499969)));
        assert_eq!(
            m.params[1].value,
            ParamValue::Expr("1.5e-010*nfet_06v0_cgdo".into())
        );
        assert_eq!(
            &m.params[2].value,
            &ParamValue::Expr("nfet_06v0_noia".into())
        );
        assert_eq!(
            m.params[3].value,
            ParamValue::Expr("0.67314+nfet_06v0_vth0".into())
        );
    }

    #[test]
    fn subckt_header_in_both_styles() {
        match parse(".subckt nfet_03v3 d g s b w=1e-5 l=2.8e-7 nf=1 m=1 as=0").unwrap() {
            Statement::SubcktStart {
                name,
                ports,
                defaults,
                ..
            } => {
                assert_eq!(&*name, "nfet_03v3");
                assert_eq!(ports.len(), 4);
                assert_eq!(defaults.len(), 5);
                assert_eq!(nv(&defaults[0]), ("w", &ParamValue::Num(1e-5)));
            }
            other => panic!("{other:?}"),
        }
        match parse(".SUBCKT inv a y vdd gnd PARAMS: WP=1U LP=0.15").unwrap() {
            Statement::SubcktStart {
                ports, defaults, ..
            } => {
                assert_eq!(ports.len(), 4);
                assert_eq!(nv(&defaults[0]), ("wp", &ParamValue::Num(1e-6)));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn element_with_quoted_and_braced_values() {
        let e = element("m0 d g s b nfet_03v3 ad=ad as=as delvto='mis_vth*sw_stat_mismatch' l='l' m=m mulu0='1-mis_k*sw_stat_mismatch' w='w'");
        assert_eq!(e.kind(), 'm');
        assert_eq!(e.nodes.len(), 4);
        assert_eq!(e.target.as_deref(), Some("nfet_03v3"));
        assert_eq!(e.params.len(), 7);
        assert_eq!(
            nv(&e.params[2]),
            (
                "delvto",
                &ParamValue::Expr("mis_vth*sw_stat_mismatch".into())
            )
        );
        assert_eq!(nv(&e.params[3]), ("l", &ParamValue::Expr("l".into())));
        assert_eq!(nv(&e.params[6]), ("w", &ParamValue::Expr("w".into())));

        let e = element("msky130_fd_pr__nfet_01v8 d g s b sky130_fd_pr__nfet_01v8__model l = {l} w = {w} nf = {nf} nrd = 0");
        assert_eq!(e.target.as_deref(), Some("sky130_fd_pr__nfet_01v8__model"));
        assert_eq!(nv(&e.params[0]), ("l", &ParamValue::Expr("l".into())));
        assert_eq!(nv(&e.params[3]), ("nrd", &ParamValue::Num(0.0)));
        assert_eq!(
            e.nodes.len(),
            4,
            "the words around a lone `=` are not nodes"
        );

        let e = element("xr1 d d1 b nplus_u_m1 wr='w' lr='(d_sab==0)?1e-15:d_sab'");
        assert_eq!(e.kind(), 'x');
        assert_eq!(e.nodes.len(), 3);
        assert_eq!(e.target.as_deref(), Some("nplus_u_m1"));
        assert_eq!(
            e.params[1].value,
            ParamValue::Expr("(d_sab==0)?1e-15:d_sab".into())
        );
    }

    #[test]
    fn a_bare_value_with_spaces_runs_to_the_next_assignment() {
        match parse(".param cnwvc = 0.0 + MC_PR_SWITCH*AGAUSS(0,1.0,1) diff_cd = 0.0 + MC_PR_SWITCH*AGAUSS(0,1.5,1)").unwrap() {
            Statement::Param(p, _) => {
                assert_eq!(p.len(), 2);
                assert_eq!(&*p[0].name, "cnwvc");
                assert_eq!(&p[0].value, &ParamValue::Expr("0.0 + MC_PR_SWITCH*AGAUSS(0,1.0,1)".into()));
                assert_eq!(&*p[1].name, "diff_cd");
                assert_eq!(&p[1].value, &ParamValue::Expr("0.0 + MC_PR_SWITCH*AGAUSS(0,1.5,1)".into()));
            }
            other => panic!("{other:?}"),
        }
        // A value in braces is one word and does not swallow its neighbour.
        match parse(".param a = {1 + 2} b=3").unwrap() {
            Statement::Param(p, _) => {
                assert_eq!(p.len(), 2);
                assert_eq!(&p[0].value, &ParamValue::Expr("1 + 2".into()));
                assert_eq!(&p[1].value, &ParamValue::Num(3.0));
            }
            other => panic!("{other:?}"),
        }
        match parse(".model m nmos vth0 = 0.3 + x lmin = 1e-7").unwrap() {
            Statement::Model(m) => {
                assert_eq!(m.params.len(), 2);
                assert_eq!(&m.params[0].value, &ParamValue::Expr("0.3 + x".into()));
                assert_eq!(&m.params[1].value, &ParamValue::Num(1e-7));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn param_statement() {
        match parse(".param  l = 1 w = 1 nf = 1.0 ad = 0 mult = 1").unwrap() {
            Statement::Param(p, _) => {
                assert_eq!(p.len(), 5);
                assert_eq!(nv(&p[0]), ("l", &ParamValue::Num(1.0)));
                assert_eq!(nv(&p[3]), ("ad", &ParamValue::Num(0.0)));
                assert_eq!(nv(&p[4]), ("mult", &ParamValue::Num(1.0)));
            }
            other => panic!("{other:?}"),
        }
        match parse(".PARAM nfet_06v0_vsat='0.0846*0.67+1' mc_skew=3").unwrap() {
            Statement::Param(p, _) => {
                assert_eq!(&p[0].value, &ParamValue::Expr("0.0846*0.67+1".into()));
                assert_eq!(&p[1].value, &ParamValue::Num(3.0));
            }
            other => panic!("{other:?}"),
        }
        assert!(parse(".param l 1").is_err());
        match parse(".param").unwrap() {
            Statement::Param(p, _) => assert!(p.is_empty()),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn include_lib_and_endl() {
        let file = Arc::from(Path::new("/lib/spice/test.spice"));
        assert_eq!(
            parse(".include \"../../../libs.ref/x.spice\"").unwrap(),
            Statement::Include(
                "../../../libs.ref/x.spice".into(),
                Location::new(&file, 7, 1)
            )
        );
        match parse(".LIB 'sm141064.spice' nfet_03v3_t").unwrap() {
            Statement::LibReference(path, section, _) => {
                assert_eq!(&*path, "sm141064.spice");
                assert_eq!(&*section, "nfet_03v3_t");
            }
            other => panic!("{other:?}"),
        }
        match parse(".lib tt").unwrap() {
            Statement::LibStart(name, _) => assert_eq!(&*name, "tt"),
            other => panic!("{other:?}"),
        }
        match parse(".endl tt").unwrap() {
            Statement::EndLib(name, _) => assert_eq!(name.as_deref(), Some("tt")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn option_scale() {
        match parse(".option scale=1.0u").unwrap() {
            Statement::Option(opts, _) => {
                assert_eq!(opts.len(), 1);
                assert_eq!(opts[0].0.as_ref(), "scale");
                assert_eq!(opts[0].1, Some(ParamValue::Num(1e-6)));
            }
            other => panic!("{other:?}"),
        }
        match parse(".option noinit klu").unwrap() {
            Statement::Option(opts, _) => assert_eq!(opts.len(), 2),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn errors_name_the_line_and_column() {
        let err = parse("  .model").unwrap_err();
        assert_eq!(
            err.to_string(),
            "/lib/spice/test.spice:7:3: `.model` needs a name and a type"
        );
        let err = parse("m1").unwrap_err();
        assert_eq!(
            err.to_string(),
            "/lib/spice/test.spice:7:1: element `m1` has no nodes: `m1`"
        );
        assert!(parse(".include").is_err());
        assert!(parse(".lib").is_err());
        assert!(parse(".subckt").is_err());
    }

    #[test]
    fn a_parameter_is_located_where_its_name_stands() {
        let m = model(".model m.0 nmos lmin = 2e-5\n".trim_end());
        assert_eq!(
            m.params[0].location.to_string(),
            "/lib/spice/test.spice:7:17"
        );
        let m = model(".model m.0 nmos   lmin=2e-5 wmax = 1e-4");
        assert_eq!(m.params[0].location.column, 19);
        assert_eq!(m.params[1].location.column, 29);
        let m = model(".model m.0 nmos   lmin = 2e-5");
        assert_eq!(
            m.params[0].location.column, 19,
            "the name word, not the `=`"
        );
    }

    #[test]
    fn words_split_outside_quotes_and_braces() {
        let w = Words::split("x1 a b sub p = {1 + 2} q='a b' r( 1 ) s=3");
        let texts: Vec<&str> = w.words.iter().map(|x| x.text.as_str()).collect();
        assert_eq!(
            texts,
            ["x1", "a", "b", "sub", "p", "=", "{1 + 2}", "q='a b'", "r( 1 )", "s=3"]
        );
        assert_eq!(w[5].column, 14);
        let rest = w.view(1);
        let positionals: Vec<&str> = rest.positionals().collect();
        assert_eq!(positionals, ["a", "b", "sub", "r( 1 )"]);
        let pairs = rest.pairs(&|_| Location::default());
        assert_eq!(pairs.len(), 3);
        assert_eq!(nv(&pairs[0]), ("p", &ParamValue::Expr("1 + 2".into())));
        assert_eq!(nv(&pairs[1]), ("q", &ParamValue::Expr("a b".into())));
        assert_eq!(nv(&pairs[2]), ("s", &ParamValue::Num(3.0)));
    }
}
