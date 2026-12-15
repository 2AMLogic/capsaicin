//! Reader for ngspice raw files.
//!
//! The layout is the one the ngspice user manual describes (ngspice-47
//! manual, sections 14.6.2.1 "Rawfile" and 13.5.108 "Write: Write data to a
//! file"): an ASCII header of `Key: Value` lines, then the data as ASCII
//! text or as a block of native `f64`s. Several analyses in one run are
//! written one after another in the same file. The details the manual leaves
//! open were fixed against the output of ngspice-47, which is also what the
//! test fixtures are:
//!
//! - `Flags:` is `real` or `complex`.
//! - Each variable line is `index`, `name`, `type` and may carry further
//!   `key=value` fields (AC writes `grid=` on the frequency).
//! - ASCII data begins after `Values:`. Each point starts on a line holding
//!   its index and the first value; every further value gets its own line.
//!   A complex value is written `real,imag`. A vector that is real inside a
//!   complex plot is written as one number.
//! - Binary data begins after `Binary:` with no separator: for each point,
//!   every variable as one little-endian `f64`, or two (real, then imaginary)
//!   in a complex plot.
//! - ngspice leaves the imaginary part of the AC frequency unset; it holds
//!   arbitrary bits and is read back as written.
//!
//! Nothing here is taken from the ngspice source; see `CONTRIBUTING.md` for
//! the licence boundary.

use std::fmt;
use std::path::Path;

use crate::Complex;

/// Why a raw file could not be read.
#[derive(Debug)]
pub enum RawError {
    /// The file could not be read.
    Io(std::io::Error),
    /// The content is not a raw file in the layout above.
    Format(String),
    /// [`read`] found several plots; use [`read_all`] to get each of them.
    MultiplePlots(usize),
}

impl fmt::Display for RawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::Format(message) => write!(f, "malformed raw file: {message}"),
            Self::MultiplePlots(count) => {
                write!(f, "the file holds {count} plots where one was expected")
            }
        }
    }
}

impl std::error::Error for RawError {}

impl From<std::io::Error> for RawError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// One column of a plot: its name, its type and any further header fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variable {
    /// Name as written by the simulator, for example `v(out)` or `i(@m1[id])`.
    pub name: String,
    /// Type name from the header, for example `voltage` or `time`.
    pub kind: String,
    /// Further `key=value` fields on the variable line.
    pub extra: Vec<String>,
}

/// The samples of a plot, one vector per variable in header order.
#[derive(Clone, Debug, PartialEq)]
pub enum Data {
    /// Real samples.
    Real(Vec<Vec<f64>>),
    /// Complex samples.
    Complex(Vec<Vec<Complex>>),
}

impl Data {
    /// Whether the samples are complex.
    pub fn is_complex(&self) -> bool {
        matches!(self, Self::Complex(_))
    }

    /// The number of variables.
    pub fn n_variables(&self) -> usize {
        match self {
            Self::Real(columns) => columns.len(),
            Self::Complex(columns) => columns.len(),
        }
    }

    /// The number of points, which is the same for every variable.
    pub fn n_points(&self) -> usize {
        match self {
            Self::Real(columns) => columns.first().map_or(0, Vec::len),
            Self::Complex(columns) => columns.first().map_or(0, Vec::len),
        }
    }

    fn column(&self, index: usize) -> Signal<'_> {
        match self {
            Self::Real(columns) => Signal::Real(&columns[index]),
            Self::Complex(columns) => Signal::Complex(&columns[index]),
        }
    }
}

/// A borrowed column of samples.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Signal<'a> {
    /// Real samples.
    Real(&'a [f64]),
    /// Complex samples.
    Complex(&'a [Complex]),
}

impl<'a> Signal<'a> {
    /// The number of samples.
    pub fn len(&self) -> usize {
        match self {
            Self::Real(values) => values.len(),
            Self::Complex(values) => values.len(),
        }
    }

    /// Whether there are no samples.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether the samples are complex.
    pub fn is_complex(&self) -> bool {
        matches!(self, Self::Complex(_))
    }

    /// One sample; the imaginary part is zero for real data.
    pub fn get(&self, index: usize) -> Complex {
        match self {
            Self::Real(values) => Complex::new(values[index], 0.0),
            Self::Complex(values) => values[index],
        }
    }

    /// The samples as real values, or `None` for complex data.
    pub fn as_real(&self) -> Option<&'a [f64]> {
        match self {
            Self::Real(values) => Some(values),
            Self::Complex(_) => None,
        }
    }

    /// The samples as complex values, or `None` for real data.
    pub fn as_complex(&self) -> Option<&'a [Complex]> {
        match self {
            Self::Real(_) => None,
            Self::Complex(values) => Some(values),
        }
    }
}

/// One analysis: a header and the samples of its variables.
#[derive(Clone, Debug, PartialEq)]
pub struct Plot {
    /// The netlist's title line.
    pub title: String,
    /// The `Date:` header, when present.
    pub date: Option<String>,
    /// The `Command:` header naming the simulator build, when present.
    pub command: Option<String>,
    /// The `Plotname:` header, for example `Transient Analysis`.
    pub plot_name: Option<String>,
    /// The `Flags:` header, for example `real` or `complex`.
    pub flags: Vec<String>,
    /// The number of points in every variable.
    pub n_points: usize,
    /// The variables in header order; the first is the independent variable.
    pub variables: Vec<Variable>,
    /// The samples, one vector per variable.
    pub data: Data,
}

impl Plot {
    /// Whether the plot holds complex samples.
    pub fn is_complex(&self) -> bool {
        self.data.is_complex()
    }

    /// The position of the named variable.
    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.variables.iter().position(|v| v.name == name)
    }

    /// The samples of the named variable.
    pub fn signal(&self, name: &str) -> Option<Signal<'_>> {
        self.index_of(name).map(|i| self.signal_at(i))
    }

    /// The samples of the variable at `index`.
    pub fn signal_at(&self, index: usize) -> Signal<'_> {
        self.data.column(index)
    }

    /// The samples of the first variable, the independent one.
    ///
    /// Every plot has at least one variable, so this never panics for a
    /// plot that came from [`read`] or [`read_all`].
    pub fn scale(&self) -> Signal<'_> {
        self.signal_at(0)
    }
}

/// Reads the one plot in `bytes`.
pub fn read(bytes: &[u8]) -> Result<Plot, RawError> {
    let mut plots = read_all(bytes)?;
    match plots.len() {
        1 => Ok(plots.pop().expect("one plot")),
        n => Err(RawError::MultiplePlots(n)),
    }
}

/// Reads every plot in `bytes`, in file order.
pub fn read_all(bytes: &[u8]) -> Result<Vec<Plot>, RawError> {
    let mut plots = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at..].iter().all(u8::is_ascii_whitespace) {
            break;
        }
        let (plot, next) = parse_plot(bytes, at)?;
        plots.push(plot);
        at = next;
    }
    if plots.is_empty() {
        return Err(RawError::Format("no plot found".to_string()));
    }
    Ok(plots)
}

/// Reads the one plot in the file at `path`.
pub fn read_file(path: impl AsRef<Path>) -> Result<Plot, RawError> {
    read(&std::fs::read(path)?)
}

/// Reads every plot in the file at `path`, in file order.
pub fn read_file_all(path: impl AsRef<Path>) -> Result<Vec<Plot>, RawError> {
    read_all(&std::fs::read(path)?)
}

fn format_error(message: impl fmt::Display) -> RawError {
    RawError::Format(message.to_string())
}

/// The next line from `at` without its newline, and the offset past it.
fn next_line(bytes: &[u8], at: usize) -> Result<(&str, usize), RawError> {
    let rest = bytes
        .get(at..)
        .ok_or_else(|| format_error("unexpected end of file"))?;
    let (line, next) = match rest.iter().position(|&b| b == b'\n') {
        Some(end) => (&rest[..end], at + end + 1),
        None if rest.is_empty() => return Err(format_error("unexpected end of file")),
        None => (rest, bytes.len()),
    };
    let line = std::str::from_utf8(line).map_err(|_| format_error("line is not UTF-8"))?;
    Ok((line.trim_end_matches('\r'), next))
}

fn header_value<'a>(header: &'a [(String, String)], key: &str) -> Result<&'a str, RawError> {
    header
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .ok_or_else(|| format_error(format!("header lacks {key}:")))
}

fn header_count(header: &[(String, String)], key: &str) -> Result<usize, RawError> {
    header_value(header, key)?
        .parse::<usize>()
        .map_err(|_| format_error(format!("{key} is not a non-negative integer")))
}

/// Parses one plot from `at`; returns it with the offset just past its data.
fn parse_plot(bytes: &[u8], at: usize) -> Result<(Plot, usize), RawError> {
    let mut header = Vec::new();
    let mut at = at;
    loop {
        let (line, next) = next_line(bytes, at)?;
        at = next;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "Variables:" {
            break;
        }
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format_error(format!("header line {line:?} has no colon")))?;
        header.push((key.trim().to_string(), value.trim().to_string()));
    }

    let n_vars = header_count(&header, "No. Variables")?;
    if n_vars == 0 {
        return Err(format_error("a plot needs at least one variable"));
    }
    if n_vars > bytes.len().saturating_sub(at) {
        return Err(format_error("No. Variables: exceeds the file size"));
    }
    let n_points = header_count(&header, "No. Points")?;
    let flags: Vec<String> = header_value(&header, "Flags")?
        .split_whitespace()
        .map(str::to_string)
        .collect();
    let complex = match (
        flags.iter().any(|f| f == "complex"),
        flags.iter().any(|f| f == "real"),
    ) {
        (true, false) => true,
        (false, true) => false,
        _ => return Err(format_error("Flags: must say real or complex")),
    };

    let mut variables = Vec::with_capacity(n_vars);
    for expected in 0..n_vars {
        let (line, next) = next_line(bytes, at)?;
        at = next;
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 3 {
            return Err(format_error(format!(
                "variable {expected}: expected an index, a name and a type, got {line:?}"
            )));
        }
        let index: usize = fields[0].parse().map_err(|_| {
            format_error(format!(
                "variable {expected}: index {:?} is not a number",
                fields[0]
            ))
        })?;
        if index != expected {
            return Err(format_error(format!(
                "variable {expected} is labelled {index}"
            )));
        }
        variables.push(Variable {
            name: fields[1].to_string(),
            kind: fields[2].to_string(),
            extra: fields[3..].iter().map(|s| s.to_string()).collect(),
        });
    }

    let (line, next) = loop {
        let (line, next) = next_line(bytes, at)?;
        at = next;
        if !line.trim().is_empty() {
            break (line, next);
        }
    };
    let (data, end) = match line.trim() {
        "Binary:" => parse_binary(bytes, next, n_vars, n_points, complex)?,
        "Values:" => parse_ascii(bytes, next, n_vars, n_points, complex)?,
        other => {
            return Err(format_error(format!(
                "expected Binary: or Values:, got {other:?}"
            )))
        }
    };

    let optional = |key: &str| {
        header
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    };
    let plot = Plot {
        title: optional("Title").unwrap_or_default(),
        date: optional("Date"),
        command: optional("Command"),
        plot_name: optional("Plotname"),
        flags,
        n_points,
        variables,
        data,
    };
    Ok((plot, end))
}

fn empty_columns(n_vars: usize, complex: bool) -> Data {
    if complex {
        Data::Complex((0..n_vars).map(|_| Vec::new()).collect())
    } else {
        Data::Real((0..n_vars).map(|_| Vec::new()).collect())
    }
}

fn little_endian_f64(bytes: &[u8], at: usize) -> f64 {
    let mut buffer = [0u8; 8];
    buffer.copy_from_slice(&bytes[at..at + 8]);
    f64::from_le_bytes(buffer)
}

fn parse_binary(
    bytes: &[u8],
    start: usize,
    n_vars: usize,
    n_points: usize,
    complex: bool,
) -> Result<(Data, usize), RawError> {
    let width = if complex { 2 } else { 1 };
    let count = n_vars
        .checked_mul(n_points)
        .and_then(|n| n.checked_mul(width))
        .ok_or_else(|| format_error("No. Variables times No. Points overflows"))?;
    let end = count
        .checked_mul(8)
        .and_then(|n| start.checked_add(n))
        .ok_or_else(|| format_error("the data block size overflows"))?;
    if bytes.len() < end {
        let found = (bytes.len().saturating_sub(start) / 8) / width;
        return Err(format_error(format!(
            "binary data truncated: expected {count} values, found {found}"
        )));
    }
    let mut data = empty_columns(n_vars, complex);
    for point in 0..n_points {
        for var in 0..n_vars {
            let at = start + ((point * n_vars + var) * width) * 8;
            let re = little_endian_f64(bytes, at);
            let im = if complex {
                little_endian_f64(bytes, at + 8)
            } else {
                0.0
            };
            push_value(&mut data, var, Complex::new(re, im));
        }
    }
    Ok((data, end))
}

fn parse_ascii(
    bytes: &[u8],
    start: usize,
    n_vars: usize,
    n_points: usize,
    complex: bool,
) -> Result<(Data, usize), RawError> {
    let mut data = empty_columns(n_vars, complex);
    let mut at = start;
    for point in 0..n_points {
        let (line, next) = next_line(bytes, at)?;
        at = next;
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() != 2 {
            return Err(format_error(format!(
                "point {point}: expected an index and a value, got {line:?}"
            )));
        }
        let index: usize = fields[0].parse().map_err(|_| {
            format_error(format!(
                "point {point}: index {:?} is not a number",
                fields[0]
            ))
        })?;
        if index != point {
            return Err(format_error(format!("point {point} is labelled {index}")));
        }
        push_value(&mut data, 0, parse_ascii_value(fields[1], complex)?);
        for var in 1..n_vars {
            let (line, next) = next_line(bytes, at)?;
            at = next;
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() != 1 {
                return Err(format_error(format!(
                    "point {point}, variable {var}: expected one value, got {line:?}"
                )));
            }
            push_value(&mut data, var, parse_ascii_value(fields[0], complex)?);
        }
    }
    Ok((data, at))
}

fn parse_ascii_value(text: &str, complex: bool) -> Result<Complex, RawError> {
    let number = |part: &str| {
        part.parse::<f64>()
            .map_err(|_| format_error(format!("value {text:?} is not a number")))
    };
    match text.split_once(',') {
        Some((re, im)) if complex => Ok(Complex::new(number(re)?, number(im)?)),
        Some(_) => Err(format_error(format!(
            "complex value {text:?} in a plot flagged real"
        ))),
        None => Ok(Complex::new(number(text)?, 0.0)),
    }
}

fn push_value(data: &mut Data, var: usize, value: Complex) {
    match data {
        Data::Real(columns) => columns[var].push(value.re),
        Data::Complex(columns) => columns[var].push(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(flags: &str, variables: &str, points: usize) -> String {
        let n_vars = variables.lines().count();
        format!(
            "Title: hand-written\nDate: none\nPlotname: Transient Analysis\nFlags: {flags}\n\
             No. Variables: {n_vars}\nNo. Points: {points}\nVariables:\n{variables}"
        )
    }

    fn ascii(flags: &str, variables: &str, values: &str, points: usize) -> Vec<u8> {
        format!("{}Values:\n{values}", header(flags, variables, points)).into_bytes()
    }

    fn binary(flags: &str, variables: &str, data: &[f64], points: usize) -> Vec<u8> {
        let mut bytes = format!("{}Binary:\n", header(flags, variables, points)).into_bytes();
        for value in data {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes
    }

    fn expect_format(bytes: &[u8], part: &str) {
        match read(bytes) {
            Err(RawError::Format(m)) => assert!(m.contains(part), "message {m:?} lacks {part:?}"),
            other => panic!("expected a format error mentioning {part:?}, got {other:?}"),
        }
    }

    fn real(v: &[f64]) -> Vec<Complex> {
        v.iter().map(|x| Complex::new(*x, 0.0)).collect()
    }

    const VARS: &str = "\t0\ttime\ttime\n\t1\tv(1)\tvoltage\n\t2\ti(v1)\tcurrent\n";

    #[test]
    fn parses_ascii_real_data() {
        let bytes = ascii(
            "real",
            VARS,
            "0\t\t0.0\n\t1.5\n\t-1e-3\n1\t\t1.0\n\t2.5\n\t-2e-3\n",
            2,
        );
        let plot = read(&bytes).unwrap();
        assert_eq!(plot.title, "hand-written");
        assert_eq!(plot.date.as_deref(), Some("none"));
        assert_eq!(plot.plot_name.as_deref(), Some("Transient Analysis"));
        assert_eq!(plot.flags, ["real"]);
        assert_eq!(plot.n_points, 2);
        let names: Vec<_> = plot.variables.iter().map(|v| v.name.as_str()).collect();
        assert_eq!(names, ["time", "v(1)", "i(v1)"]);
        assert_eq!(values(&plot, "time"), real(&[0.0, 1.0]));
        assert_eq!(values(&plot, "v(1)"), real(&[1.5, 2.5]));
        assert_eq!(values(&plot, "i(v1)"), real(&[-1e-3, -2e-3]));
    }

    #[test]
    fn parses_ascii_complex_data_and_bare_reals_inside_it() {
        let vars =
            "\t0\tfrequency\tfrequency\tgrid=3\n\t1\tv(1)\tvoltage\n\t2\ti(@d1[id])\tcurrent\n";
        let bytes = ascii(
            "complex",
            vars,
            "0\t\t1e3,0.0\n\t1.0,-2e-3\n\t5e-41\n1\t\t1e4,0.0\n\t0.5,-1e-2\n\t6e-41\n",
            2,
        );
        let plot = read(&bytes).unwrap();
        assert!(plot.is_complex());
        assert_eq!(plot.variables[0].extra, ["grid=3"]);
        assert_eq!(
            values(&plot, "v(1)"),
            vec![Complex::new(1.0, -2e-3), Complex::new(0.5, -1e-2)]
        );
        assert_eq!(values(&plot, "i(@d1[id])"), real(&[5e-41, 6e-41]));
    }

    #[test]
    fn parses_binary_data_from_hand_built_bytes() {
        let bytes = binary("real", VARS, &[0.0, 1.5, -1.0, 1.0, 2.5, -2.0], 2);
        let plot = read(&bytes).unwrap();
        assert_eq!(values(&plot, "v(1)"), real(&[1.5, 2.5]));
        assert_eq!(values(&plot, "i(v1)"), real(&[-1.0, -2.0]));
        let bytes = binary(
            "complex",
            VARS,
            &[
                0.0, 9e-310, 1.5, -0.5, -1.0, 0.0, 1.0, 9e-310, 2.5, -1.5, -2.0, 0.0,
            ],
            2,
        );
        let plot = read(&bytes).unwrap();
        assert!(plot.is_complex());
        assert_eq!(
            values(&plot, "v(1)"),
            vec![Complex::new(1.5, -0.5), Complex::new(2.5, -1.5)]
        );
        assert_eq!(
            values(&plot, "time"),
            vec![Complex::new(0.0, 9e-310), Complex::new(1.0, 9e-310)]
        );
    }

    #[test]
    fn accepts_crlf_line_endings() {
        let text = String::from_utf8(ascii("real", VARS, "0\t\t0.0\n\t1.5\n\t-1e-3\n", 1))
            .unwrap()
            .replace('\n', "\r\n");
        let plot = read(text.as_bytes()).unwrap();
        assert_eq!(plot.title, "hand-written");
        assert_eq!(plot.variables[1].name, "v(1)");
        assert_eq!(values(&plot, "i(v1)"), real(&[-1e-3]));
    }

    #[test]
    fn parses_inf_and_nan() {
        let bytes = ascii("real", VARS, "0\t\tinf\n\t-nan\n\t-INF\n", 1);
        let plot = read(&bytes).unwrap();
        let v = values(&plot, "v(1)")[0];
        assert!(v.re.is_nan());
        assert!(values(&plot, "time")[0].re.is_infinite() && values(&plot, "time")[0].re > 0.0);
        assert_eq!(values(&plot, "i(v1)")[0].re, f64::NEG_INFINITY);
    }

    #[test]
    fn tolerates_unknown_header_keys_and_blank_lines() {
        let bytes = "\nTitle: t: with colons\nNo. of Data Columns : 3\nPlotname: X\nFlags: real\nExtra: 1\n\
             No. Variables: 1\nNo. Points: 1\nVariables:\n\t0\tv(v-sweep)\tvoltage\tdims=1\n\nValues:\n0\t\t1\n".to_string();
        let plot = read(bytes.as_bytes()).unwrap();
        assert_eq!(plot.title, "t: with colons");
        assert_eq!(plot.plot_name.as_deref(), Some("X"));
        assert_eq!(plot.variables[0].extra, ["dims=1"]);
        assert_eq!(plot.n_points, 1);
        assert_eq!(values(&plot, "v(v-sweep)"), real(&[1.0]));
    }

    #[test]
    fn reads_plots_back_to_back_in_ascii_and_binary() {
        let first = ascii("real", VARS, "0\t\t0.0\n\t1.5\n\t-1e-3\n", 1);
        let second = binary("real", VARS, &[1.0, 2.5, -2e-3], 1);
        let plots = read_all(&[first.as_slice(), second.as_slice()].concat()).unwrap();
        assert_eq!(plots.len(), 2);
        assert_eq!(values(&plots[1], "v(1)"), real(&[2.5]));
        let trailing = [&second[..], b"\n \n"].concat();
        assert_eq!(read_all(&trailing).unwrap().len(), 1);
        assert!(matches!(read_all(b"\n"), Err(RawError::Format(_))));
    }

    #[test]
    fn rejects_truncated_binary_data() {
        let full = binary("real", VARS, &[0.0, 1.5, -1.0], 1);
        expect_format(&full[..full.len() - 4], "truncated");
        expect_format(&full[..full.len() - 8], "truncated");
    }

    #[test]
    fn rejects_truncated_ascii_data() {
        let bytes = ascii("real", VARS, "0\t\t0.0\n\t1.5\n", 1);
        expect_format(&bytes, "unexpected end of file");
        let bytes = ascii("real", VARS, "0\t\t0.0\n\t1.5\n\t-1e-3\n", 2);
        expect_format(&bytes, "unexpected end of file");
    }

    #[test]
    fn rejects_a_bad_number() {
        expect_format(
            &ascii("real", VARS, "0\t\t0.0\n\t1,5\n\t-1e-3\n", 1),
            "flagged real",
        );
        expect_format(
            &ascii("real", VARS, "0\t\t0.0\n\t1.5x\n\t-1e-3\n", 1),
            "not a number",
        );
        expect_format(
            &ascii("complex", VARS, "0\t\t0.0\n\t1.5,\n\t-1e-3\n", 1),
            "not a number",
        );
    }

    #[test]
    fn rejects_variable_count_mismatch() {
        let body = "Values:\n0\t\t0.0\n\t1.5\n\t-1e-3\n";
        let too_many =
            header("real", VARS, 1).replacen("No. Variables: 3", "No. Variables: 4", 1) + body;
        expect_format(too_many.as_bytes(), "variable 3");
        let too_few =
            header("real", VARS, 1).replacen("No. Variables: 3", "No. Variables: 2", 1) + body;
        expect_format(too_few.as_bytes(), "expected Binary: or Values:");
    }

    #[test]
    fn rejects_variable_index_out_of_order() {
        let vars = "\t0\ttime\ttime\n\t2\tv(1)\tvoltage\n\t1\ti(v1)\tcurrent\n";
        expect_format(
            &ascii("real", vars, "0\t\t0.0\n\t1.5\n\t-1e-3\n", 1),
            "labelled 2",
        );
        expect_format(
            &ascii("real", "\tx\ttime\ttime\n", "0\t\t0.0\n", 1),
            "index \"x\"",
        );
    }

    #[test]
    fn rejects_point_index_out_of_order() {
        expect_format(
            &ascii("real", VARS, "1\t\t0.0\n\t1.5\n\t-1e-3\n", 1),
            "labelled 1",
        );
        let loose = read(&ascii("real", VARS, "0 0.0\n  1.5\n  -1e-3\n", 1)).unwrap();
        assert_eq!(
            values(&loose, "i(v1)"),
            real(&[-1e-3]),
            "any whitespace separates fields"
        );
    }

    #[test]
    fn rejects_missing_data_section() {
        let bytes = format!("{}Data:\n0\t0\n", header("real", VARS, 1));
        expect_format(bytes.as_bytes(), "expected Binary: or Values:");
        expect_format(header("real", VARS, 1).as_bytes(), "unexpected end of file");
    }

    #[test]
    fn rejects_complex_value_in_real_plot() {
        expect_format(
            &ascii("real", VARS, "0\t\t0.0\n\t1.5,0\n\t-1e-3\n", 1),
            "flagged real",
        );
    }

    #[test]
    fn rejects_missing_or_ambiguous_flags() {
        for flags in ["", "complex real", "unwrapped"] {
            expect_format(&ascii(flags, VARS, "0\t\t0.0\n", 1), "Flags:");
        }
        let text = header("real", VARS, 1).replacen("Flags: real\n", "", 1);
        expect_format(text.as_bytes(), "Flags:");
    }

    #[test]
    fn rejects_header_line_without_colon() {
        let bytes = "* rc low-pass, transient\nV1 in 0 1\n";
        expect_format(bytes.as_bytes(), "no colon");
    }

    #[test]
    fn rejects_empty_file() {
        expect_format(b"", "no plot");
        expect_format(b"\n \n", "no plot");
        expect_format(b"Title: x\n", "unexpected end of file");
    }

    #[test]
    fn rejects_zero_variables() {
        let bytes = format!("{}Values:\n", header("real", "", 0));
        expect_format(bytes.as_bytes(), "at least one variable");
    }

    #[test]
    fn rejects_overflowing_counts() {
        let text = header("real", VARS, 1).replacen(
            "No. Variables: 3",
            "No. Variables: 18446744073709551615",
            1,
        ) + "Values:\n";
        expect_format(text.as_bytes(), "exceeds the file size");
        let text = header("real", VARS, 1).replacen(
            "No. Points: 1",
            "No. Points: 18446744073709551615",
            1,
        ) + "Binary:\n";
        expect_format(text.as_bytes(), "overflows");
        let text =
            header("real", VARS, 1).replacen("No. Points: 1", "No. Points: -1", 1) + "Values:\n";
        expect_format(text.as_bytes(), "non-negative integer");
    }

    fn values(plot: &Plot, name: &str) -> Vec<Complex> {
        let signal = plot.signal(name).unwrap();
        (0..signal.len()).map(|i| signal.get(i)).collect()
    }
}
