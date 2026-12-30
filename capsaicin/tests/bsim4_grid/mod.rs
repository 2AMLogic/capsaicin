//! Catalogue charge comparisons. The grid is defined by the device-oracle
//! catalogue and the corners of the pinned DC suite. Each reference gives the
//! voltages ngspice actually reached inside the wrapper, including at points
//! where its surrounding circuit has to conduct to reach that solution.
use super::*;
use bsim4_port::Adjustment;
use capsaicin_device_oracle::request::{BiasGrid, PdkId};

const TEMPERATURES: [i32; 3] = [-40, 27, 125];
const HEADER: &str = "temp vd vg vb vds vgs vbs qd qg qs qb \
    cdd cdg cdb cgd cgg cgb csd csg csb cbd cbg cbb \
    delta_vd_op delta_vg_op delta_vb_op delta_qd delta_qg delta_qs delta_qb";
const RTOL: f64 = 1e-3;

fn directory() -> PathBuf {
    decks_dir().join("charge_grid")
}

/// A row of the intrinsic oracle table, reduced to the same physical
/// D/G/S/B frame as the candidate. The printed three-column table is
/// retained in its original operating frame for the half-step control.
pub(super) struct Observation {
    pub bias: [f64; 3],
    pub reverse: bool,
    charge: [f64; 4],
    pub printed: [[f64; 3]; 4],
    pub intrinsic: bsim4_port::Intrinsic,
}

impl Observation {
    fn new(data: &[f64], sign: f64, what: &str) -> Self {
        let bias: [f64; 3] = data[..3].try_into().unwrap();
        let reverse = bias[0] < 0.0;
        let printed: [[f64; 3]; 4] =
            std::array::from_fn(|i| data[7 + 3 * i..10 + 3 * i].try_into().unwrap());
        let [dd, dg, db] = data[19..22].try_into().unwrap();
        assert!(
            f64::abs(db) > 1e-8,
            "{what}: unresolved intrinsic body step {db:e}"
        );
        // Correct the charge difference for the movement of the other
        // internal voltages while ngspice steps the body port.
        let body =
            std::array::from_fn(|i| (data[22 + i] - printed[i][0] * dd - printed[i][1] * dg) / db);
        let mut charge: [f64; 4] = data[3..7].try_into().unwrap();
        if reverse {
            charge.swap(0, 2);
        }
        Self {
            bias: bias.map(|v| sign * v),
            reverse,
            charge: charge.map(|q| sign * q),
            intrinsic: bsim4_port::Intrinsic::new(printed, body, reverse),
            printed,
        }
    }

    fn compare(&self, dc: &Dc, inst: &Instance, what: &str) {
        let [vd, vg, vb] = self.bias;
        let got = dc
            .charges_at_intrinsic_bias(inst, vd, vg, vb)
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        for (i, t) in "dgsb".chars().enumerate() {
            hold(
                &format!("{what} q{t}"),
                got.charge[i],
                self.charge[i],
                CHARGE_FLOOR,
                RTOL,
            );
            for (j, u) in "dgsb".chars().enumerate() {
                hold(
                    &format!("{what} c{t}{u}"),
                    got.capacitance[i][j],
                    self.intrinsic.derivative[i][j],
                    CAPACITANCE_FLOOR,
                    RTOL,
                );
            }
        }
    }
}

/// A reference must contain exactly one finite reading per named column,
/// at each requested tuple in catalogue order.
struct Table {
    name: String,
    source: String,
}

impl Table {
    fn new(dir: &Path, filename: &str) -> Self {
        let path = dir.join(filename);
        Self {
            name: path.display().to_string(),
            source: fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
        }
    }

    fn rows(&self, title: &str, header: &str) -> impl Iterator<Item = &str> {
        let mut lines = self.source.lines();
        assert_eq!(lines.next(), Some(title), "{}", self.name);
        assert!(
            lines
                .next()
                .unwrap()
                .split_whitespace()
                .eq(header.split_whitespace()),
            "{}: column inventory",
            self.name
        );
        lines
    }
}

fn readings<const N: usize>(row: Option<&str>, tuple: [f64; 4], what: &str) -> [f64; N] {
    let mut fields = row
        .unwrap_or_else(|| panic!("{what}: missing tuple"))
        .split_whitespace();
    let values: [f64; N] = std::array::from_fn(|_| fields.next().unwrap().parse().unwrap());
    assert!(
        fields.next().is_none() && values.iter().all(|v| v.is_finite()),
        "{what}: invalid readings"
    );
    assert_eq!(values[..4], tuple, "{what}");
    values
}

const PORT_HEADER: &str =
    "temp vd vg vb cdd cdg cds cdb cgd cgg cgs cgb csd csg css csb cbd cbg cbs cbb half_cdb half_cgb half_csb half_cbb";

type Key = (String, i32, usize);

/// The reviewed per-entry evidence. Unlisted entries must match raw AC.
fn port_adjustments() -> HashMap<Key, Vec<Adjustment>> {
    let source = fs::read_to_string(directory().join("ports/adjustments.txt")).unwrap();
    let mut lines = source.lines();
    assert_eq!(
        lines.next(),
        Some("table temp point entry raw printed printed_minus_raw change adjusted candidate")
    );
    let mut by_point: HashMap<Key, Vec<Adjustment>> = HashMap::new();
    for line in lines {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [table, temp, point, entry, raw, printed, residual, change, adjusted, candidate] =
            fields[..]
        else {
            panic!("invalid port adjustment: {line}");
        };
        let key = (
            table.to_owned(),
            temp.parse().unwrap(),
            point.parse().unwrap(),
        );
        let entries = by_point.entry(key).or_default();
        assert!(
            !entries.iter().any(|e| e.entry == entry),
            "duplicate: {line}"
        );
        let evidence = Adjustment {
            entry: entry.into(),
            raw: raw.parse().unwrap(),
            printed: printed.parse().unwrap(),
            change: change.parse().unwrap(),
            adjusted: adjusted.parse().unwrap(),
            candidate: candidate.parse().unwrap(),
        };
        evidence.check_value(
            evidence.printed - evidence.raw,
            residual.parse().unwrap(),
            line,
        );
        entries.push(evidence);
    }
    assert_eq!(
        by_point.values().map(Vec::len).sum::<usize>(),
        13_650,
        "number of recorded BSIM4.5 port adjustments"
    );
    by_point
}

impl Adjustment {
    fn check_raw(&self, raw: &[[f64; 4]; 4], what: &str) {
        let [b'c', i, j] = self.entry.as_bytes() else {
            panic!("{what}: {}", self.entry)
        };
        let index = |t| b"dgsb".iter().position(|v| v == t).unwrap();
        self.check_value(self.raw, raw[index(i)][index(j)], what);
        self.check_value(self.raw + self.change, self.adjusted, what);
        assert!(
            error(self.candidate, self.raw, CAPACITANCE_FLOOR) > RTOL
                && error(self.candidate, self.adjusted, CAPACITANCE_FLOOR) <= RTOL,
            "{what}: candidate residuals"
        );
        assert!(
            error(self.printed, self.raw, CAPACITANCE_FLOOR) <= RTOL,
            "{what}: printed response"
        );
    }

    // The file displays rounded farads. Allow numerical variation in the
    // network reduction while retaining the original per-entry AC tolerance.
    fn check_value(&self, measured: f64, recorded: f64, what: &str) {
        let scale = self
            .raw
            .abs()
            .max(self.adjusted.abs())
            .max(CAPACITANCE_FLOOR);
        assert!(
            (measured - recorded).abs() <= 1e-7 * scale,
            "{what} {}: recorded {recorded:e}, measured {measured:e}",
            self.entry
        );
    }
}

/// The table, temperature, `vds` and `vbs` of each port tuple where, with
/// every port at zero, the oracle leaves the MOSFET's drain and bulk a
/// rounding error above its source, at the first bias of each:
/// `ROUNDED_ZERO` of `record.py`. The candidate's solved state is exactly
/// zero, on the other side of a C-V jump, and does not match there. These
/// tuples stay unresolved (#121): the check on the oracle's side of the
/// jump is conditional and does not count them as compared.
const ROUNDED_ZERO: [(&str, i32, f64, f64); 2] = [
    (
        "sky130_nfet_20v0_leak.tsv",
        -40,
        5.705875937091642e-25,
        4.859749924363069e-27,
    ),
    (
        "sky130_nfet_20v0_wafer.tsv",
        -40,
        4.61686107643131e-33,
        2.082225433701797e-35,
    ),
];

#[test]
fn catalogue_charges_and_capacitances() {
    let manifest = fs::read_to_string(directory().join("catalogue.txt")).unwrap();
    let mut devices = HashSet::new();
    let mut cases = HashSet::new();
    let mut files = HashSet::new();
    let mut tuples = 0;
    let mut port_files = HashSet::new();
    let mut port_tuples = 0;
    let mut compared_tuples = 0;
    let mut conditional_tuples = 0;
    let mut ledger = port_adjustments();
    let mut measured = Vec::new();
    let mut documented = Vec::new();
    let report = std::env::var_os("CAPSAICIN_BSIM4_PORT_REPORT").is_some();
    let mut loaded = Libraries::new();
    for line in manifest.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [device, width, length, supply, corners @ ..] = fields.as_slice() else {
            panic!("invalid catalogue entry: {line}")
        };
        let (pdk, short) = device.split_once('_').unwrap();
        let pdk = PdkId::parse(pdk).unwrap();
        let sky = pdk == PdkId::Sky130;
        let cell = if sky {
            format!("sky130_fd_pr__{short}")
        } else {
            short.to_owned()
        };
        assert!(
            devices.insert(cell.clone()),
            "duplicate catalogue device {cell}"
        );
        let spec = pdk.catalog().device(&cell).unwrap();
        let sign = spec.polarity.sign();
        assert_eq!(spice_number(width), spec.default_w, "{device}");
        assert_eq!(spice_number(length), spec.default_l, "{device}");
        assert_eq!(spice_number(supply), sign * spec.vdd, "{device}");
        let nominal = if sky { "tt" } else { "typical" };
        let (_, extra) = GRID_DEVICES
            .iter()
            .find(|(name, _)| name == device)
            .unwrap();
        assert_eq!(corners[0], nominal, "{device}");
        assert_eq!(&corners[1..], *extra, "{device}");
        let biases = BiasGrid::defaults(spec.polarity, spec.vdd).points();
        assert_eq!(biases.len(), 195);
        for &corner in corners {
            assert!(
                cases.insert((*device, corner)),
                "duplicate {device} {corner}"
            );
            let filename = format!("{device}_{corner}.tsv");
            files.insert(filename.clone());
            let title = format!("# ngspice-47 {device} {corner} W={width}um L={length}um");
            let intrinsic = Table::new(&directory(), &filename);
            let mut lines = intrinsic.rows(&title, HEADER);
            // The 16 V sky130 wrapper circuits remain open on #121
            // (`docs/bsim4.md`).
            let has_port_grid =
                !matches!(*device, "sky130_nfet_g5v0d16v0" | "sky130_pfet_g5v0d16v0");
            let ports = has_port_grid.then(|| {
                port_files.insert(filename.clone());
                Table::new(&directory().join("ports"), &filename)
            });
            let mut port_lines = ports.as_ref().map(|t| t.rows(&title, PORT_HEADER));
            let suffix = if corner == nominal {
                String::new()
            } else {
                format!("_{corner}")
            };
            let base = pinned_deck(device, "grid", &suffix);
            let mut deck = parse(&decks_dir().join(&base));
            // The 20 V wrappers consume fixed internal geometries. Drive
            // their call parameters at the catalogue W/L as on the oracle.
            let device = &mut deck.devices[0];
            assert_eq!(device.model, cell);
            let unit = if sky { 1.0 } else { 1e-6 };
            device.call = vec![
                ("w".into(), unit * spec.default_w),
                ("l".into(), unit * spec.default_l),
            ];
            let library = load_library(&deck, &base, &mut loaded);
            assert!(
                library.is_some() || !require_pdk(),
                "{base} requires its pinned PDK"
            );
            for temp in TEMPERATURES {
                deck.temp = f64::from(temp);
                deck.devices[0].instance.temp = deck.temp;
                let fet = library.map(|lib| {
                    let fets = resolve(&deck, Some(lib), &base, &deck.devices[0]);
                    let [fet] = <[Resolved; 1]>::try_from(fets)
                        .unwrap_or_else(|_| panic!("{base}: expected one MOSFET"));
                    let checked = checked_geometries(&deck, std::slice::from_ref(&fet));
                    (dc_for_device(&fet, &checked), fet, checked)
                });
                for (index, point) in biases.iter().enumerate() {
                    let what = format!(
                        "{filename} {temp} C vd={} vg={} vb={}",
                        point.vds, point.vgs, point.vbs
                    );
                    let tuple = [f64::from(temp), point.vds, point.vgs, point.vbs];
                    let row = readings::<30>(lines.next(), tuple, &what);
                    let observation = Observation::new(&row[4..], sign, &what);
                    if let Some((dc, resolved, _)) = &fet {
                        observation.compare(dc, &resolved.instance, &what);
                    }
                    if let Some(port_lines) = &mut port_lines {
                        let data = readings::<24>(port_lines.next(), tuple, &what);
                        let raw =
                            std::array::from_fn(|i| data[4 + i * 4..8 + i * 4].try_into().unwrap());
                        let key = (filename.clone(), temp, index + 1);
                        let listed = ledger.remove(&key).unwrap_or_default();
                        for reference in &listed {
                            reference.check_raw(&raw, &what);
                        }
                        if let Some((_, resolved, checked)) = &fet {
                            let bias = [point.vds, point.vgs, point.vbs];
                            let mut network = bsim4_port::Network::for_grid(
                                resolved,
                                checked,
                                &cell,
                                corner,
                                bias,
                                observation.bias,
                            )
                            .unwrap_or_else(|e| panic!("{what}: {e}"));
                            let rounded = ROUNDED_ZERO
                                .iter()
                                .find(|r| (r.0, r.1) == (filename.as_str(), temp));
                            if let Some(&(.., vds, vbs)) = rounded.filter(|_| index == 0) {
                                network.round_zero(vds, vbs);
                                conditional_tuples += 1;
                            } else {
                                compared_tuples += 1;
                            }
                            let half_body = data[20..24].try_into().unwrap();
                            for a in network.compare_grid(
                                resolved.params.release,
                                &observation,
                                raw,
                                half_body,
                                &what,
                            ) {
                                if report {
                                    eprintln!(
                                        "PORT {filename} {temp} {} {} {:.15e} {:.15e} {:.15e} {:.15e} {:.15e} {:.15e}",
                                        index + 1, a.entry, a.raw, a.printed, a.printed - a.raw,
                                        a.change, a.adjusted, a.candidate
                                    );
                                }
                                measured.push((key.clone(), a));
                            }
                            documented.extend(listed.into_iter().map(|a| (key.clone(), a)));
                        }
                        port_tuples += 1;
                    }
                    tuples += 1;
                }
            }
            assert!(
                port_lines.iter_mut().all(|l| l.next().is_none()),
                "{filename}: unexpected port tuple"
            );
            assert!(lines.next().is_none(), "{filename}: unexpected tuple");
        }
    }
    let catalogue: HashSet<_> = PdkId::ALL
        .into_iter()
        .flat_map(|pdk| pdk.catalog().devices.iter().map(|dev| dev.name.to_owned()))
        .collect();
    assert_eq!(devices, catalogue);
    assert_eq!(cases.len(), 137);
    assert_eq!(tuples, 80_145);
    assert_eq!(port_files.len(), 127);
    assert_eq!(port_tuples, 74_295);
    // Without the PDKs no network is built.
    if require_pdk() {
        assert_eq!((compared_tuples, conditional_tuples), (74_293, 2));
    }
    assert!(
        ledger.is_empty(),
        "unknown tuple(s) in the adjustment inventory"
    );
    assert_eq!(
        measured.len(),
        documented.len(),
        "number of adjusted port entries"
    );
    for ((key, got), (listed, want)) in measured.iter().zip(&documented) {
        assert_eq!(
            (key, &got.entry),
            (listed, &want.entry),
            "adjusted entry inventory"
        );
        let what = format!("{key:?}");
        got.check_value(got.printed, want.printed, &what);
        got.check_value(got.change, want.change, &what);
        got.check_value(got.adjusted, want.adjusted, &what);
    }
    for (dir, files) in [
        (directory(), files),
        (directory().join("ports"), port_files),
    ] {
        let actual = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|f| f.ends_with(".tsv"))
            .collect::<HashSet<_>>();
        assert_eq!(actual, files);
    }
}
