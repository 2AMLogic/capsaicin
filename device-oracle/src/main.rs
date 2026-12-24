//! Command line for the single-device oracle harness.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use capsaicin_device_oracle::compare::{self, Tolerances};
use capsaicin_device_oracle::deck;
use capsaicin_device_oracle::harness::{self, Harness};
use capsaicin_device_oracle::ngspice::Oracle;
use capsaicin_device_oracle::request::{Axis, DeviceKind, PdkId, Polarity, RequestSpec};
use capsaicin_device_oracle::table::ReferenceTable;
use capsaicin_device_oracle::validate::Validation;

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = args.split_first() else {
        print!("{}", HELP);
        return Ok(ExitCode::SUCCESS);
    };
    match command.as_str() {
        "generate" => generate(rest),
        "validate" => validate(rest),
        "compare" => compare_tables(rest),
        "list" => list(rest),
        "version" | "--version" | "-V" => {
            println!(
                "capsaicin-device-oracle {} (table schema {})",
                capsaicin_device_oracle::VERSION,
                capsaicin_device_oracle::SCHEMA_VERSION
            );
            Ok(ExitCode::SUCCESS)
        }
        "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(ExitCode::SUCCESS)
        }
        other => Err(format!(
            "unknown command {other:?}; run `capsaicin-device-oracle help`"
        )),
    }
}

/// Parsed command line: `--flag value` or `--flag=value` options, a record
/// of repeated options, and the positional arguments.
struct Args {
    options: HashMap<String, String>,
    repeated: Vec<(String, String)>,
    positional: Vec<String>,
    flags: Vec<String>,
}

impl Args {
    fn parse(raw: &[String], value_options: &[&str], flags: &[&str]) -> Result<Self, String> {
        let mut args = Args {
            options: HashMap::new(),
            repeated: Vec::new(),
            positional: Vec::new(),
            flags: Vec::new(),
        };
        let mut i = 0;
        while i < raw.len() {
            let token = &raw[i];
            let Some(body) = token.strip_prefix("--") else {
                args.positional.push(token.clone());
                i += 1;
                continue;
            };
            let (name, inline) = match body.split_once('=') {
                Some((name, value)) => (name.to_string(), Some(value.to_string())),
                None => (body.to_string(), None),
            };
            if flags.contains(&name.as_str()) {
                args.flags.push(name);
                i += 1;
                continue;
            }
            if !value_options.contains(&name.as_str()) {
                return Err(format!("unknown option --{name}"));
            }
            let value = match inline {
                Some(value) => value,
                None => {
                    let value = raw
                        .get(i + 1)
                        .ok_or_else(|| format!("--{name} needs a value"))?
                        .clone();
                    i += 1;
                    value
                }
            };
            args.options.insert(name.clone(), value.clone());
            args.repeated.push((name, value));
            i += 1;
        }
        Ok(args)
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.options.get(name).map(String::as_str)
    }

    fn required(&self, name: &str) -> Result<&str, String> {
        self.get(name)
            .ok_or_else(|| format!("--{name} is required"))
    }

    fn number(&self, name: &str) -> Result<Option<f64>, String> {
        self.get(name)
            .map(|v| {
                v.parse::<f64>()
                    .map_err(|_| format!("--{name} {v:?} is not a number"))
            })
            .transpose()
    }

    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }
}

const GENERATE_OPTIONS: &[&str] = &[
    "pdk",
    "device",
    "kind",
    "polarity",
    "w",
    "l",
    "param",
    "corner",
    "temp",
    "vgs",
    "vds",
    "vbs",
    "vdd",
    "freq-lo",
    "out",
    "pdk-root",
    "cache-dir",
    "ngspice",
];
const GENERATE_FLAGS: &[&str] = &["refresh", "print-deck"];

fn generate(raw: &[String]) -> Result<ExitCode, String> {
    let args = Args::parse(raw, GENERATE_OPTIONS, GENERATE_FLAGS)?;
    let pdk = PdkId::parse(args.required("pdk")?)?;
    let mut spec = RequestSpec::new(pdk, args.required("device")?);
    spec.kind = args.get("kind").map(DeviceKind::parse).transpose()?;
    spec.polarity = match args.get("polarity") {
        Some("n") => Some(Polarity::N),
        Some("p") => Some(Polarity::P),
        Some(other) => return Err(format!("--polarity {other:?}: expected n or p")),
        None => None,
    };
    spec.w = args.number("w")?;
    spec.l = args.number("l")?;
    for (name, value) in &args.repeated {
        if name == "param" {
            let (key, val) = value
                .split_once('=')
                .ok_or_else(|| format!("--param {value:?}: expected name=value"))?;
            spec.params
                .push((key.trim().to_string(), val.trim().to_string()));
        }
    }
    spec.corner = args.get("corner").map(str::to_string);
    if let Some(temp) = args.number("temp")? {
        spec.temp_c = temp;
    }
    spec.vdd = args.number("vdd")?;
    spec.vgs = args.get("vgs").map(Axis::parse).transpose()?;
    spec.vds = args.get("vds").map(Axis::parse).transpose()?;
    spec.vbs = args.get("vbs").map(Axis::parse).transpose()?;
    if let Some(f) = args.number("freq-lo")? {
        spec.freq_lo_hz = f;
    }
    let request = spec.resolve()?;
    let pdk_root = harness::default_pdk_root(args.get("pdk-root"));
    let pdk_catalog = request.pdk.catalog();
    if args.flag("print-deck") {
        let biases: Vec<[f64; 3]> = request
            .grid
            .points()
            .iter()
            .map(|b| [b.vgs, b.vds, b.vbs])
            .collect();
        let library = pdk_catalog.library_path(&pdk_root);
        let includes: Vec<String> = pdk_catalog
            .includes
            .split_whitespace()
            .map(|rel| pdk_root.join(rel).to_string_lossy().into_owned())
            .collect();
        let text = std::io::stdout();
        let mut out = text.lock();
        use std::io::Write;
        for chunk in biases.chunks(deck::MAX_POINTS_PER_DECK) {
            let deck = deck::build(&request, &library.to_string_lossy(), &includes, chunk);
            out.write_all(deck.text.as_bytes())
                .map_err(|e| format!("cannot write the deck: {e}"))?;
            out.write_all(b"\n")
                .map_err(|e| format!("cannot write the deck: {e}"))?;
        }
        return Ok(ExitCode::SUCCESS);
    }
    let oracle = Oracle::locate(args.get("ngspice"))?;
    let harness = Harness::new(
        oracle,
        pdk_root,
        harness::default_cache_dir(args.get("cache-dir")),
    );
    let generated = harness.generate(&request, args.flag("refresh"))?;
    if let Some(out) = args.get("out") {
        generated
            .table
            .write_file(&PathBuf::from(out))
            .map_err(|e| e.to_string())?;
    }
    println!("{}", generated.path.display());
    println!(
        "source: {}",
        if generated.from_cache {
            "cache"
        } else {
            "generated"
        }
    );
    println!("{}", describe(&generated.table));
    Ok(ExitCode::SUCCESS)
}

fn describe(table: &ReferenceTable) -> String {
    let mut lines = Vec::new();
    for key in [
        "ngspice",
        "pdk",
        "device",
        "w_um",
        "l_um",
        "corner",
        "temp_c",
        "vgs_axis",
        "vds_axis",
        "vbs_axis",
        "points",
        "kcl_max_rel",
        "copies_max_rel",
        "qs_max_dev_g",
        "qs_max_dev_c",
    ] {
        if let Some(value) = table.get(key) {
            lines.push(format!("{key}: {value}"));
        }
    }
    lines.join("\n")
}

fn validate(raw: &[String]) -> Result<ExitCode, String> {
    if raw.is_empty() {
        return Err("validate needs at least one table file".to_string());
    }
    let mut ok = true;
    for path in raw {
        let table = ReferenceTable::read_file(&PathBuf::from(path))?;
        match Validation::from_points(&table.points).and_then(|v| {
            v.check()?;
            Ok(v)
        }) {
            Ok(v) => println!("{}: ok ({})", path, v.summary()),
            Err(e) => {
                println!("{}: FAILED\n  {}", path, e);
                ok = false;
            }
        }
        if let Some(recorded) = Validation::from_meta(&table) {
            if recorded.check().is_err() {
                println!(
                    "{}: the recorded residuals in the header fail: {}",
                    path,
                    recorded.summary()
                );
                ok = false;
            }
        }
    }
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn compare_tables(raw: &[String]) -> Result<ExitCode, String> {
    let args = Args::parse(
        raw,
        &[
            "rtol",
            "atol-current",
            "atol-conductance",
            "atol-capacitance",
        ],
        &[],
    )?;
    let [reference, candidate] = args.positional.as_slice() else {
        return Err("compare needs a reference table and a candidate table".to_string());
    };
    let reference = ReferenceTable::read_file(&PathBuf::from(reference))?;
    let candidate = ReferenceTable::read_file(&PathBuf::from(candidate))?;
    let defaults = Tolerances::default();
    let tolerances = Tolerances {
        rtol: args.number("rtol")?.unwrap_or(defaults.rtol),
        atol_current: args
            .number("atol-current")?
            .unwrap_or(defaults.atol_current),
        atol_conductance: args
            .number("atol-conductance")?
            .unwrap_or(defaults.atol_conductance),
        atol_capacitance: args
            .number("atol-capacitance")?
            .unwrap_or(defaults.atol_capacitance),
    };
    if tolerances.rtol <= 0.0 {
        return Err("--rtol must be positive".to_string());
    }
    let result = compare::compare(&reference, &candidate, &tolerances)?;
    print!("{}", result.report());
    Ok(if result.passed() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn list(raw: &[String]) -> Result<ExitCode, String> {
    let args = Args::parse(raw, &["pdk"], &[])?;
    let pdks: Vec<PdkId> = match args.get("pdk") {
        Some(name) => vec![PdkId::parse(name)?],
        None => PdkId::ALL.to_vec(),
    };
    for pdk in pdks {
        let catalog = pdk.catalog();
        println!(
            "{pdk}: library {}, corners [{}]",
            catalog.library, catalog.corners
        );
        println!(
            "  {:<34} {:<4} {:>3} {:>6} {:>6} {:>6}",
            "device", "kind", "pol", "vdd", "w_um", "l_um"
        );
        for device in catalog.devices {
            println!(
                "  {:<34} {:<4} {:>3} {:>6} {:>6} {:>6}",
                device.name,
                match device.kind {
                    DeviceKind::Mosfet => "M",
                    DeviceKind::Subcircuit => "X",
                },
                device.polarity.as_str(),
                device.vdd,
                device.default_w,
                device.default_l
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

const HELP: &str = "\
capsaicin-device-oracle: reference tables from the pinned ngspice

USAGE:
  capsaicin-device-oracle generate --pdk PDK --device NAME [options]
  capsaicin-device-oracle validate FILE...
  capsaicin-device-oracle compare REFERENCE CANDIDATE [options]
  capsaicin-device-oracle list [--pdk PDK]
  capsaicin-device-oracle help | version

PDK is sky130 or gf180mcu.

generate: one command produces the reference table for a device
  --pdk NAME            sky130 or gf180mcu
  --device NAME         model or subcircuit name as the PDK spells it
  --kind m|x            instance card for a device outside the catalogue
  --polarity n|p        for a device outside the catalogue
  --w MICRONS           width in micrometres (catalogue default otherwise)
  --l MICRONS           length in micrometres
  --param NAME=VALUE    extra instance parameter; repeatable
  --corner NAME         library corner (default: the PDK's typical corner)
  --temp CELSIUS        temperature (default: the PDK's, 27 or 25)
  --vgs A:B:S           gate axis start:stop:step in volts, or one value
  --vds A:B:S           drain axis
  --vbs A:B:S           bulk axis
  --vdd VOLTS           nominal supply, for the default grid of a device
                        outside the catalogue (default grid: V_gs 13 points
                        0 to V_DD, V_ds 5 points, V_BS 3 points to -V_DD,
                        signs following the polarity)
  --freq-lo HZ          where G and C are read (default 1000); the harness
                        also probes one decade above to check they are
                        frequency independent there
  --out FILE            also write the table to FILE
  --refresh             regenerate even if the cache holds the table
  --print-deck          print the ngspice deck to stdout and exit
  --pdk-root DIR        PDK root from 2AMLogic/pdks (default $CAPSAICIN_PDK_ROOT,
                        $PDK_ROOT or ~/pdks)
  --cache-dir DIR       table cache (default $XDG_CACHE_HOME/capsaicin/device-oracle)
  --ngspice PATH        oracle binary, or the repository's wrapper for it
                        (default $CAPSAICIN_NGSPICE, tools/oracle/ngspice in the
                        current directory, or ngspice on PATH)

validate: check a table against the consistency rules in docs/models.md

compare: apply the metric and tolerances to a candidate table
  --rtol X              relative tolerance (default 1e-3)
  --atol-current A      current floor in amperes (default 1e-12)
  --atol-conductance S  conductance floor in siemens (default 1e-14)
  --atol-capacitance F  capacitance floor in farads (default 1e-18)

list: the device catalogue

Environment: CAPSAICIN_NGSPICE, CAPSAICIN_PDK_ROOT, CAPSAICIN_ORACLE_CACHE.
";

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_options_flags_and_positionals() {
        let args = Args::parse(
            &raw(&[
                "--pdk",
                "sky130",
                "--w=2",
                "--refresh",
                "extra",
                "--param",
                "a=1",
                "--param",
                "b=2",
            ]),
            GENERATE_OPTIONS,
            GENERATE_FLAGS,
        )
        .unwrap();
        assert_eq!(args.get("pdk"), Some("sky130"));
        assert_eq!(args.get("w"), Some("2"));
        assert!(args.flag("refresh"));
        assert_eq!(args.positional, vec!["extra"]);
        assert_eq!(args.repeated.len(), 4);
        assert!(Args::parse(&raw(&["--pdk"]), GENERATE_OPTIONS, GENERATE_FLAGS).is_err());
        assert!(Args::parse(&raw(&["--bogus", "x"]), GENERATE_OPTIONS, GENERATE_FLAGS).is_err());
    }
}
