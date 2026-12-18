//! The harness: turn a request into a validated reference table, cached
//! outside the tree under a key of everything that can change the numbers.

use std::path::{Path, PathBuf};

use crate::compare::BIAS_MATCH_V;
use crate::deck::{build, Deck, MAX_POINTS_PER_DECK};
use crate::hash;
use crate::ngspice::{error_lines, Oracle, RunDirectory};
use crate::request::{fingerprint_pdk, Request, TERMINALS};
use crate::table::{Point, ReferenceTable, N, SCHEMA_VERSION};
use crate::validate::{copy_spread, Validation, QS_C_FLOOR, QS_G_FLOOR};
use crate::wrdata::{parse_wrdata, without_scale};

/// Environment variables for the PDK root and the cache directory.
pub const PDK_ROOT_ENV: &str = "CAPSAICIN_PDK_ROOT";
pub const CACHE_DIR_ENV: &str = "CAPSAICIN_ORACLE_CACHE";

/// The oracle, an installed PDK root and a cache directory.
pub struct Harness {
    pub oracle: Oracle,
    pub pdk_root: PathBuf,
    pub cache_dir: PathBuf,
}

/// A table the harness produced or found in the cache.
#[derive(Debug)]
pub struct Generated {
    pub table: ReferenceTable,
    pub path: PathBuf,
    pub from_cache: bool,
}

/// Where the PDK root comes from: an explicit path, `CAPSAICIN_PDK_ROOT`,
/// the `PDK_ROOT` that `2AMLogic/pdks` exports, or `~/pdks`.
pub fn default_pdk_root(explicit: Option<&str>) -> PathBuf {
    if let Some(path) = explicit {
        return PathBuf::from(path);
    }
    for name in [PDK_ROOT_ENV, "PDK_ROOT"] {
        if let Some(path) = std::env::var_os(name) {
            return PathBuf::from(path);
        }
    }
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("pdks"))
        .unwrap_or_else(|| PathBuf::from("pdks"))
}

/// Where tables are cached: an explicit path, `CAPSAICIN_ORACLE_CACHE`,
/// `$XDG_CACHE_HOME/capsaicin/device-oracle` or `~/.cache/capsaicin/device-oracle`.
pub fn default_cache_dir(explicit: Option<&str>) -> PathBuf {
    if let Some(path) = explicit {
        return PathBuf::from(path);
    }
    if let Some(path) = std::env::var_os(CACHE_DIR_ENV) {
        return PathBuf::from(path);
    }
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(|| PathBuf::from(".cache"));
    base.join("capsaicin").join("device-oracle")
}

impl Harness {
    pub fn new(oracle: Oracle, pdk_root: PathBuf, cache_dir: PathBuf) -> Self {
        Harness {
            oracle,
            pdk_root,
            cache_dir,
        }
    }

    /// Produce the table for `request`, from the cache unless `refresh`.
    pub fn generate(&self, request: &Request, refresh: bool) -> Result<Generated, String> {
        let pdk = request.pdk.catalog();
        let library = pdk.library_path(&self.pdk_root);
        if !library.is_file() {
            return Err(format!(
                "{} does not exist; point --pdk-root at a PDK root installed by 2AMLogic/pdks (bootstrap.sh --prefix)",
                library.display()
            ));
        }
        let fingerprint = fingerprint_pdk(pdk, &self.pdk_root)?;
        let stamp =
            std::fs::read_to_string(self.pdk_root.join(pdk.id.as_str()).join(".bootstrap-stamp"))
                .ok()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
        let key = cache_key(&self.oracle, &fingerprint, request);
        let path = self.cache_dir.join(format!("{}.csv", &key[..16]));
        if !refresh && path.is_file() {
            match cached_table(&path, request, &key) {
                Ok(table) => {
                    return Ok(Generated {
                        table,
                        path,
                        from_cache: true,
                    })
                }
                Err(e) => eprintln!("ignoring the cached table {}: {e}", path.display()),
            }
        }
        let table = self.run(request, &library, &fingerprint, &stamp, &key)?;
        table.write_file(&path)?;
        Ok(Generated {
            table,
            path,
            from_cache: false,
        })
    }

    fn run(
        &self,
        request: &Request,
        library: &Path,
        fingerprint: &str,
        stamp: &str,
        key: &str,
    ) -> Result<ReferenceTable, String> {
        let pdk = request.pdk.catalog();
        let includes: Vec<String> = pdk
            .includes
            .split_whitespace()
            .map(|rel| self.pdk_root.join(rel).to_string_lossy().into_owned())
            .collect();
        let library_text = library.to_string_lossy().into_owned();
        let biases: Vec<[f64; 3]> = request
            .grid
            .points()
            .iter()
            .map(|bias| [bias.vgs, bias.vds, bias.vbs])
            .collect();
        let mut points = Vec::with_capacity(biases.len());
        let mut chunks = Vec::new();
        for (index, chunk) in biases.chunks(MAX_POINTS_PER_DECK).enumerate() {
            let deck = build(request, &library_text, &includes, chunk);
            let run = self.oracle.run(&deck, pdk.spiceinit).map_err(|e| {
                format!(
                    "ngspice run {} of {} failed: {e}",
                    index + 1,
                    chunks_len(&biases)
                )
            })?;
            let extracted = extract(&run, &deck, request, chunk.len());
            let (mut chunk_points, chunk_validation) =
                extracted.map_err(|e| format!("ngspice run {}: {e}", index + 1))?;
            attach_bias(&mut chunk_points, chunk)?;
            points.append(&mut chunk_points);
            chunks.push(chunk_validation);
        }
        let mut validation = Validation::from_points(&points)?;
        for chunk in &chunks {
            validation.absorb(chunk);
        }
        validation.check()?;
        let grid = &request.grid;
        let meta = vec![
            ("schema".to_string(), SCHEMA_VERSION.to_string()),
            (
                "generator".to_string(),
                format!("capsaicin-device-oracle {}", env!("CARGO_PKG_VERSION")),
            ),
            ("key".to_string(), key.to_string()),
            ("ngspice".to_string(), self.oracle.banner.clone()),
            ("pdk".to_string(), request.pdk.as_str().to_string()),
            ("pdk_root".to_string(), self.pdk_root.display().to_string()),
            ("pdk_fingerprint".to_string(), fingerprint.to_string()),
            ("pdk_stamp".to_string(), stamp.to_string()),
            ("library".to_string(), pdk.library.to_string()),
            ("library_upstream".to_string(), pdk.upstream.to_string()),
            ("device".to_string(), request.device.clone()),
            ("device_kind".to_string(), request.kind.as_str().to_string()),
            (
                "polarity".to_string(),
                request.polarity.as_str().to_string(),
            ),
            (
                "params".to_string(),
                request
                    .params
                    .iter()
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            ("w_um".to_string(), request.w_um.to_string()),
            ("l_um".to_string(), request.l_um.to_string()),
            ("corner".to_string(), request.corner.clone()),
            ("temp_c".to_string(), request.temp_c.to_string()),
            (
                "vgs_axis".to_string(),
                axis_text(&grid.vgs.start, &grid.vgs.stop, &grid.vgs.step),
            ),
            (
                "vds_axis".to_string(),
                axis_text(&grid.vds.start, &grid.vds.stop, &grid.vds.step),
            ),
            (
                "vbs_axis".to_string(),
                axis_text(&grid.vbs.start, &grid.vbs.stop, &grid.vbs.step),
            ),
            ("freq_lo_hz".to_string(), request.freq_lo_hz.to_string()),
            (
                "freq_probe_hz".to_string(),
                request.freq_probe_hz().to_string(),
            ),
            (
                "terminals".to_string(),
                TERMINALS
                    .iter()
                    .map(|c| format!("{c}"))
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            ("current_sign".to_string(), "into the device".to_string()),
            (
                "row_order".to_string(),
                "vbs outermost, then vds, then vgs".to_string(),
            ),
        ];
        let mut meta = meta;
        meta.extend(validation.meta());
        Ok(ReferenceTable { meta, points })
    }
}

fn chunks_len(biases: &[[f64; 3]]) -> usize {
    biases.len().div_ceil(MAX_POINTS_PER_DECK)
}

fn axis_text(start: &f64, stop: &f64, step: &f64) -> String {
    format!("{start}:{stop}:{step}")
}

/// The cache key: everything that can change a number in the table.
pub fn cache_key(oracle: &Oracle, fingerprint: &str, request: &Request) -> String {
    hash::hex_digest(
        format!(
            "{SCHEMA_VERSION}\n{}\n{}\n{fingerprint}\n{}\n",
            crate::VERSION,
            oracle.banner,
            request.describe()
        )
        .as_bytes(),
    )
}

/// Read one deck's output back into points and the chunk's residuals.
fn extract(
    run: &RunDirectory,
    deck: &Deck,
    request: &Request,
    npoints: usize,
) -> Result<(Vec<Point>, Validation), String> {
    let dc_text = read_output(run.dc_file(), run, "dc.txt")?;
    let ac_text = read_output(run.ac_file(), run, "ac.txt")?;
    let dc_rows = parse_wrdata(&dc_text).map_err(|e| format!("dc.txt: {e}"))?;
    let ac_rows = parse_wrdata(&ac_text).map_err(|e| format!("ac.txt: {e}"))?;
    if dc_rows.len() != 1 {
        return Err(format!(
            "dc.txt has {} rows, expected one operating point",
            dc_rows.len()
        ));
    }
    let expected = request.probe_frequencies();
    if ac_rows.len() != expected.len() {
        return Err(format!(
            "ac.txt has {} rows, expected the frequencies {}",
            ac_rows.len(),
            expected
                .iter()
                .map(f64::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    for (row, frequency) in ac_rows.iter().zip(expected) {
        if (row[0] - frequency).abs() > 1e-6 * frequency {
            return Err(format!(
                "ac.txt is at {} Hz, expected {frequency} Hz",
                row[0]
            ));
        }
    }
    let dc = without_scale(&dc_rows, deck.dc_vectors.len()).map_err(|e| format!("dc.txt: {e}"))?;
    let mut ac = Vec::new();
    for row in &ac_rows {
        ac.push(
            without_scale(std::slice::from_ref(row), deck.ac_vectors.len() * 2)
                .map_err(|e| format!("ac.txt: {e}"))?,
        );
    }
    let omega: Vec<f64> = ac_rows
        .iter()
        .map(|row| 2.0 * std::f64::consts::PI * row[0])
        .collect();
    let mut points = Vec::with_capacity(npoints);
    let mut validation = Validation::default();
    for k in 0..npoints {
        let mut copies = [[0.0; N]; N];
        for (e, copy) in copies.iter_mut().enumerate() {
            for (t, slot) in copy.iter_mut().enumerate() {
                *slot = -dc[k * 16 + e * 4 + t];
            }
        }
        validation.copies_max_rel = validation.copies_max_rel.max(copy_spread(&copies));
        let mut conductance = [[0.0; N]; N];
        let mut capacitance = [[0.0; N]; N];
        for i in 0..N {
            for j in 0..N {
                let column = (k * 16 + j * 4 + i) * 2;
                conductance[i][j] = -ac[0][column];
                capacitance[i][j] = -ac[0][column + 1] / omega[0];
                for row in 1..ac.len() {
                    let g = -ac[row][column];
                    let c = -ac[row][column + 1] / omega[row];
                    let g_max = g.abs().max(conductance[i][j].abs());
                    if g_max > QS_G_FLOOR {
                        validation.qs_max_dev_g = validation
                            .qs_max_dev_g
                            .max((g - conductance[i][j]).abs() / g_max);
                    }
                    let c_max = c.abs().max(capacitance[i][j].abs());
                    if c_max > QS_C_FLOOR {
                        validation.qs_max_dev_c = validation
                            .qs_max_dev_c
                            .max((c - capacitance[i][j]).abs() / c_max);
                    }
                }
            }
        }
        points.push(Point {
            vgs: 0.0,
            vds: 0.0,
            vbs: 0.0,
            current: copies[0],
            conductance,
            capacitance,
        });
    }
    Ok((points, validation))
}

fn read_output(path: PathBuf, run: &RunDirectory, name: &str) -> Result<String, String> {
    std::fs::read_to_string(&path)
        .map_err(|e| format!("ngspice wrote no {name} ({e}):\n{}", error_lines(&run.log)))
}

/// Fill in each point's bias from the chunk of the grid it was extracted from.
pub fn attach_bias(points: &mut [Point], biases: &[[f64; 3]]) -> Result<(), String> {
    if points.len() != biases.len() {
        return Err(format!(
            "{} points extracted, the chunk has {}",
            points.len(),
            biases.len()
        ));
    }
    for (point, &[vgs, vds, vbs]) in points.iter_mut().zip(biases) {
        point.vgs = vgs;
        point.vds = vds;
        point.vbs = vbs;
    }
    Ok(())
}

/// Read a cached table, checking that it is the one `key` names and that
/// its points are the request's grid.
fn cached_table(path: &Path, request: &Request, key: &str) -> Result<ReferenceTable, String> {
    let table = ReferenceTable::read_file(path)?;
    if table.get("key") != Some(key) {
        return Err(format!(
            "its key header is {:?}, not the computed key",
            table.get("key")
        ));
    }
    matches_request(&table, request)?;
    Ok(table)
}

/// Check that a table's points are the request's grid, in order.
pub fn matches_request(table: &ReferenceTable, request: &Request) -> Result<(), String> {
    let grid = request.grid.points();
    if table.points.len() != grid.len() {
        return Err(format!(
            "the table has {} points, the request {}",
            table.points.len(),
            grid.len()
        ));
    }
    for (point, bias) in table.points.iter().zip(&grid) {
        let differences = [
            point.vgs - bias.vgs,
            point.vds - bias.vds,
            point.vbs - bias.vbs,
        ];
        if differences
            .iter()
            .any(|difference| !difference.is_finite() || difference.abs() > BIAS_MATCH_V)
        {
            return Err(format!(
                "table point vgs={} vds={} vbs={} is not on the requested grid",
                point.vgs, point.vds, point.vbs
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::{Axis, PdkId, RequestSpec};

    fn request() -> Request {
        let mut spec = RequestSpec::new(PdkId::Gf180mcu, "nfet_03v3");
        spec.vgs = Some(Axis::parse("0:1:0.5").unwrap());
        spec.vds = Some(Axis::parse("0.5").unwrap());
        spec.vbs = Some(Axis::parse("0").unwrap());
        Request::resolve(&spec).unwrap()
    }

    fn oracle() -> Oracle {
        Oracle {
            path: PathBuf::from("ngspice"),
            banner: "ngspice-47 : Circuit level simulation program".to_string(),
        }
    }

    #[test]
    fn the_cache_key_follows_every_input() {
        let base = cache_key(&oracle(), "fp", &request());
        assert_eq!(base, cache_key(&oracle(), "fp", &request()));
        assert_eq!(base.len(), 64);
        assert_ne!(base, cache_key(&oracle(), "fp2", &request()));
        let other = Oracle {
            banner: "ngspice-46".to_string(),
            ..oracle()
        };
        assert_ne!(base, cache_key(&other, "fp", &request()));
        let mut changed = request();
        changed.temp_c = 125.0;
        assert_ne!(base, cache_key(&oracle(), "fp", &changed));
        changed = request();
        changed.freq_lo_hz = 1e4;
        assert_ne!(base, cache_key(&oracle(), "fp", &changed));
    }

    /// Synthetic oracle output for one point: vectors in deck order, each
    /// holding the negated current (the sources have their + node at the
    /// device), and for AC the negated `G` and `omega * C`.
    fn synthetic_output(
        g: &[[f64; N]; N],
        c: &[[f64; N]; N],
        current: [f64; N],
    ) -> (String, String) {
        let dc: Vec<String> = std::iter::once(0.0.to_string())
            .chain((0..4).flat_map(|_| current.iter().map(|v| (-v).to_string())))
            .collect();
        let mut ac = String::new();
        for f in [1000.0, 5500.0, 10000.0] {
            let omega = 2.0 * std::f64::consts::PI * f;
            let row: Vec<String> = std::iter::once(f.to_string())
                .chain(
                    (0..N)
                        .flat_map(|j| (0..N).map(move |i| j * 4 + i))
                        .flat_map(|idx| {
                            let (i, j) = (idx % N, idx / N);
                            [(-g[i][j]).to_string(), (-(omega * c[i][j])).to_string()]
                        }),
                )
                .collect();
            ac.push_str(&row.join(" "));
            ac.push('\n');
        }
        (dc.join(" ") + "\n", ac)
    }

    #[test]
    fn extraction_signs_and_shapes() {
        let request = request();
        let deck = build(&request, "/pdk/sm141064.spice", &[], &[[0.5, 1.0, 0.0]]);
        let mut g = [[0.0; N]; N];
        let mut c = [[0.0; N]; N];
        g[0][1] = 1e-4;
        g[2][0] = 3e-5;
        c[0][1] = 2e-15;
        c[1][1] = 1e-14;
        let current = [1e-3, 2e-13, -1e-3, 0.0];
        let (dc, ac) = synthetic_output(&g, &c, current);
        let dir = std::env::temp_dir().join(format!(
            "capsaicin-device-oracle-test-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("dc.txt"), dc).unwrap();
        std::fs::write(dir.join("ac.txt"), ac).unwrap();
        let run = RunDirectory {
            path: dir.clone(),
            log: String::new(),
        };
        let (mut points, validation) = extract(&run, &deck, &request, 1).unwrap();
        let biases = [[0.5, 1.0, 0.0]];
        attach_bias(&mut points, &biases).unwrap();
        let point = &points[0];
        assert_eq!(point.bias(), [0.5, 1.0, 0.0]);
        assert_eq!(point.current, current, "current flows into the device");
        assert_eq!(point.conductance, g, "g_ij = dI_i/dV_j");
        for (got, want) in point.capacitance.iter().flatten().zip(c.iter().flatten()) {
            assert!(
                (got - want).abs() <= want.abs() * 1e-12 + 1e-30,
                "c_ij = Im Y_ij / w"
            );
        }
        assert_eq!(validation.copies_max_rel, 0.0);
        assert!(validation.qs_max_dev_g < 1e-12);
        assert!(validation.qs_max_dev_c < 1e-12);
    }

    #[test]
    fn extraction_rejects_the_wrong_number_of_frequencies() {
        let request = request();
        let deck = build(&request, "/pdk/sm141064.spice", &[], &[[0.5, 1.0, 0.0]]);
        let dir = std::env::temp_dir().join(format!(
            "capsaicin-device-oracle-test2-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("dc.txt"), "0\n").unwrap();
        std::fs::write(dir.join("ac.txt"), "1000\n").unwrap();
        let run = RunDirectory {
            path: dir.clone(),
            log: "Error: no such device".to_string(),
        };
        let err = extract(&run, &deck, &request, 1).unwrap_err();
        assert!(err.contains("expected the frequencies"), "{err}");
    }

    #[test]
    fn matching_a_table_to_its_request() {
        let request = request();
        let mut points = vec![
            Point {
                vgs: 0.0,
                vds: 0.0,
                vbs: 0.0,
                current: [0.0; N],
                conductance: [[0.0; N]; N],
                capacitance: [[0.0; N]; N],
            };
            3
        ];
        attach_bias(
            &mut points,
            &[[0.0, 0.5, 0.0], [0.5, 0.5, 0.0], [1.0, 0.5, 0.0]],
        )
        .unwrap();
        let table = ReferenceTable {
            meta: vec![],
            points,
        };
        assert!(matches_request(&table, &request).is_ok());
        let mut short = table.clone();
        short.points.pop();
        assert!(matches_request(&short, &request).is_err());
    }

    /// A gf180mcu root with an empty library file and nothing else: enough
    /// for `generate` to find the library and fingerprint the PDK without an
    /// install.
    fn fake_pdk_root() -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "capsaicin-device-oracle-pdk-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(root.join("gf180mcu/gf180mcu_fd_pr/models/ngspice")).unwrap();
        std::fs::write(root.join(PdkId::Gf180mcu.catalog().library), "").unwrap();
        root
    }

    /// A well-formed table for `request` whose key header is `key`.
    fn table_for(request: &Request, key: &str) -> ReferenceTable {
        let zero = || Point {
            vgs: 0.0,
            vds: 0.0,
            vbs: 0.0,
            current: [0.0; N],
            conductance: [[0.0; N]; N],
            capacitance: [[0.0; N]; N],
        };
        let mut points: Vec<Point> = (0..request.grid.len()).map(|_| zero()).collect();
        let biases: Vec<[f64; 3]> = request
            .grid
            .points()
            .iter()
            .map(|b| [b.vgs, b.vds, b.vbs])
            .collect();
        attach_bias(&mut points, &biases).unwrap();
        ReferenceTable {
            meta: vec![("key".to_string(), key.to_string())],
            points,
        }
    }

    #[test]
    fn a_cached_table_is_served_only_under_its_key_and_grid() {
        let root = fake_pdk_root();
        let oracle = Oracle {
            path: root.join("no-such-ngspice"),
            banner: "ngspice-47".to_string(),
        };
        let cache = root.join("cache");
        let harness = Harness::new(oracle.clone(), root.clone(), cache.clone());
        let request = request();
        let key = cache_key(
            &oracle,
            &fingerprint_pdk(request.pdk.catalog(), &root).unwrap(),
            &request,
        );
        let path = cache.join(format!("{}.csv", &key[..16]));
        let store = |table: &ReferenceTable| table.write_file(&path).unwrap();

        store(&table_for(&request, &key));
        let served = harness.generate(&request, false).unwrap();
        assert!(served.from_cache);
        assert_eq!(served.path, path);

        store(&table_for(&request, &"0".repeat(64)));
        let error = harness.generate(&request, false).unwrap_err();
        assert!(
            error.contains("no-such-ngspice"),
            "a table under another key was served or read: {error}"
        );

        let mut truncated = table_for(&request, &key);
        truncated.points.pop();
        store(&truncated);
        let error = harness.generate(&request, false).unwrap_err();
        assert!(
            error.contains("no-such-ngspice"),
            "a truncated table was served or read: {error}"
        );

        let mut non_finite = table_for(&request, &key);
        for (axis, [vgs, vds, vbs]) in [
            ("vgs", [f64::NAN, 0.5, 0.0]),
            ("vds", [1.0, f64::NAN, 0.0]),
            ("vbs", [1.0, 0.5, f64::NAN]),
        ] {
            let point = non_finite.points.last_mut().unwrap();
            point.vgs = vgs;
            point.vds = vds;
            point.vbs = vbs;
            store(&non_finite);
            let error = harness
                .generate(&request, false)
                .expect_err("a table with a NaN bias must be regenerated");
            assert!(
                error.contains("no-such-ngspice"),
                "a table with NaN in {axis} did not reach the oracle: {error}"
            );
        }
    }
}
