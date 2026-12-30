//! Catalogue charge comparisons. The grid is defined by the device-oracle
//! catalogue and the corners of the pinned DC suite. Each reference gives the
//! voltages ngspice actually reached inside the wrapper, including at points
//! where its surrounding circuit has to conduct to reach that solution.
use super::*;
use capsaicin_device_oracle::request::{BiasGrid, PdkId};

const TEMPERATURES: [i32; 3] = [-40, 27, 125];
const HEADER: &str = "temp vd vg vb vds vgs vbs qd qg qs qb \
    cdd cdg cdb cgd cgg cgb csd csg csb cbd cbg cbb \
    delta_vd_op delta_vg_op delta_vb_op delta_qd delta_qg delta_qs delta_qb";
const RTOL: f64 = 1e-3;

fn directory() -> PathBuf {
    decks_dir().join("charge_grid")
}

/// Columns following the tuple key, in the order of HEADER. Use the
/// actual internal voltages even when #607 defers the wrapper's DC solve.
fn compare_row(dc: &Dc, inst: &Instance, sign: f64, data: &[f64], what: &str) {
    let (bias, data) = data.split_at(3);
    let (charge, data) = data.split_at(4);
    let (printed, delta) = data.split_at(12);
    let [d, g, b] = <[f64; 3]>::try_from(bias).unwrap();
    let result = dc
        .charges_at_intrinsic_bias(inst, sign * d, sign * g, sign * b)
        .unwrap_or_else(|e| panic!("{what}: {e}"));
    let [dd, dg, db] = [delta[0], delta[1], delta[2]];
    assert!(
        db.abs() > 1e-8,
        "{what}: unresolved intrinsic body step {db:e}"
    );
    for (i, t) in "dgsb".chars().enumerate() {
        let [cd, cg] = [printed[3 * i], printed[3 * i + 1]];
        // The wrapper can move the internal drain and source when its body
        // port is stepped. Remove both contributions to the charge difference
        // before dividing by the change at the internal body.
        let cb = (delta[3 + i] - cd * dd - cg * dg) / db;
        let cs = -(cd + cg + cb);
        for (name, reference) in [
            (format!("q{t}"), charge[i]),
            (format!("c{t}d"), cd),
            (format!("c{t}g"), cg),
            (format!("c{t}s"), cs),
            (format!("c{t}b"), cb),
        ] {
            let (got, floor) = terminal_observable(&result, &name, sign, d < 0.0);
            hold(&format!("{what} {name}"), got, reference, floor, RTOL);
        }
    }
}

#[test]
fn catalogue_intrinsic_charges_and_capacitances() {
    let manifest = fs::read_to_string(directory().join("catalogue.txt")).unwrap();
    let mut devices = HashSet::new();
    let mut cases = HashSet::new();
    let mut files = HashSet::new();
    let mut tuples = 0;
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
            let source = fs::read_to_string(directory().join(&filename))
                .unwrap_or_else(|e| panic!("{filename}: {e}"));
            let mut lines = source.lines();
            let header = format!("# ngspice-47 {device} {corner} W={width}um L={length}um");
            assert_eq!(lines.next(), Some(header.as_str()), "{filename}");
            assert_eq!(
                lines.next().unwrap().split_whitespace().collect::<Vec<_>>(),
                HEADER.split_whitespace().collect::<Vec<_>>(),
                "{filename}"
            );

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
                    (dc_for_device(&fet, &checked), fet.instance)
                });
                for point in &biases {
                    let what = format!(
                        "{filename} {temp} C vd={} vg={} vb={}",
                        point.vds, point.vgs, point.vbs
                    );
                    let line = lines
                        .next()
                        .unwrap_or_else(|| panic!("{what}: missing tuple"));
                    let row: Vec<f64> = line
                        .split_whitespace()
                        .map(|v| v.parse().unwrap())
                        .collect();
                    assert_eq!(row.len(), 30, "{what}");
                    assert!(
                        row.iter().all(|v| v.is_finite()),
                        "{what}: nonfinite reading"
                    );
                    assert_eq!(
                        row[..4],
                        [f64::from(temp), point.vds, point.vgs, point.vbs],
                        "{what}"
                    );
                    if let Some((dc, inst)) = &fet {
                        compare_row(dc, inst, sign, &row[4..], &what);
                    }
                    tuples += 1;
                }
            }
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
    let actual = fs::read_dir(directory())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|f| f.ends_with(".tsv"))
        .collect::<HashSet<_>>();
    assert_eq!(actual, files);
}
