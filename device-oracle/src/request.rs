//! What a reference table is requested for: PDK, device, geometry, corner,
//! temperature and the bias grid, plus the built-in catalogue of the two PDKs.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::hash;

/// The two PDKs the harness knows, as installed by `2AMLogic/pdks`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PdkId {
    #[default]
    Sky130,
    Gf180mcu,
}

impl PdkId {
    pub const ALL: [PdkId; 2] = [PdkId::Sky130, PdkId::Gf180mcu];

    pub fn as_str(self) -> &'static str {
        match self {
            PdkId::Sky130 => "sky130",
            PdkId::Gf180mcu => "gf180mcu",
        }
    }

    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "sky130" => Ok(PdkId::Sky130),
            "gf180mcu" => Ok(PdkId::Gf180mcu),
            other => Err(format!(
                "unknown PDK {other:?} (expected sky130 or gf180mcu)"
            )),
        }
    }

    pub fn catalog(self) -> &'static Pdk {
        match self {
            PdkId::Sky130 => &catalog::SKY130,
            PdkId::Gf180mcu => &catalog::GF180MCU,
        }
    }
}

impl fmt::Display for PdkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How the PDK's instance lines express a length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthStyle {
    /// A bare number of microns (the library sets `.option scale=1u`).
    Micron,
    /// A number of metres with an SI suffix, as in `w=1u l=0.28u`.
    Metre,
}

/// Whether the device is instantiated with an `M` card (a `.model`) or an
/// `X` card (a `.subckt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    Mosfet,
    Subcircuit,
}

impl DeviceKind {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "m" | "mosfet" => Ok(DeviceKind::Mosfet),
            "x" | "subcircuit" | "subckt" => Ok(DeviceKind::Subcircuit),
            other => Err(format!("unknown device kind {other:?} (expected m or x)")),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            DeviceKind::Mosfet => "mosfet",
            DeviceKind::Subcircuit => "subcircuit",
        }
    }

    pub(crate) fn card(self) -> char {
        match self {
            DeviceKind::Mosfet => 'M',
            DeviceKind::Subcircuit => 'X',
        }
    }
}

/// n-channel or p-channel, which decides the sign of the default bias grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    N,
    P,
}

impl Polarity {
    /// +1.0 for an n-channel device, -1.0 for a p-channel one: the factor
    /// that turns an "on-state" magnitude into a terminal voltage.
    pub fn sign(self) -> f64 {
        match self {
            Polarity::N => 1.0,
            Polarity::P => -1.0,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Polarity::N => "n",
            Polarity::P => "p",
        }
    }
}

/// A static description of one PDK install: where the library is, how a
/// corner is selected, and the devices the harness knows by name.
pub struct Pdk {
    pub id: PdkId,
    /// The library file, relative to the PDK root, that a deck `.lib`s.
    pub library: &'static str,
    /// Extra files to `.include` before the `.lib` line, relative to the root.
    pub includes: &'static str,
    /// The `.lib` sections that select a MOS corner.
    pub corners: &'static str,
    /// Lines for a `.spiceinit` in the run directory, if the library needs any.
    pub spiceinit: &'static str,
    pub default_temp_c: f64,
    pub length_style: LengthStyle,
    /// Directories (relative to the root) hashed into the PDK fingerprint.
    pub fingerprint_dirs: &'static [&'static str],
    /// The upstream the pinned files come from, for the table header.
    pub upstream: &'static str,
    pub devices: &'static [CatalogDevice],
}

impl Pdk {
    pub fn library_path(&self, root: &Path) -> PathBuf {
        root.join(self.library)
    }

    pub fn device(&self, name: &str) -> Option<&'static CatalogDevice> {
        self.devices.iter().find(|device| device.name == name)
    }
}

/// A device the catalogue knows: enough to instantiate it and to choose a
/// sensible default geometry and bias range.
pub struct CatalogDevice {
    pub name: &'static str,
    pub kind: DeviceKind,
    pub polarity: Polarity,
    /// Nominal supply in volts; sets the default grid's extent.
    pub vdd: f64,
    /// Default width and length in micrometres.
    pub default_w: f64,
    pub default_l: f64,
}

/// One axis of the bias grid: `start`, `start + step`, ... while `<= stop`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    pub start: f64,
    pub stop: f64,
    pub step: f64,
}

impl Axis {
    /// Parse `start:stop:step`, or a single value for a one-point axis.
    pub fn parse(text: &str) -> Result<Self, String> {
        let parts: Vec<&str> = text.split(':').collect();
        let value = |s: &str| {
            s.trim()
                .parse::<f64>()
                .map_err(|_| format!("not a number: {s:?}"))
        };
        match parts.as_slice() {
            [single] => {
                let v = value(single)?;
                Ok(Axis {
                    start: v,
                    stop: v,
                    step: 1.0,
                })
            }
            [start, stop, step] => {
                let start = value(start)?;
                let stop = value(stop)?;
                let step = value(step)?;
                if step == 0.0 || !step.is_finite() || !start.is_finite() || !stop.is_finite() {
                    return Err(format!(
                        "bad axis {text:?}: step must be non-zero and finite"
                    ));
                }
                if (stop - start) / step < 0.0 {
                    return Err(format!(
                        "bad axis {text:?}: step {step} does not move from {start} towards {stop}"
                    ));
                }
                Ok(Axis { start, stop, step })
            }
            _ => Err(format!(
                "bad axis {text:?}: expected start:stop:step or a single value"
            )),
        }
    }

    /// The number of points on the axis, counted without building them:
    /// `None` when the count is not finite or does not fit a `usize`.
    pub fn point_count(&self) -> Option<usize> {
        if self.start == self.stop {
            return Some(1);
        }
        let count = ((self.stop - self.start) / self.step + 1e-9).floor();
        (count.is_finite() && count < usize::MAX as f64).then(|| count as usize + 1)
    }

    /// The axis values, rounded to nanovolts so that `0:1.8:0.15` ends at
    /// exactly 1.8 rather than at 1.7999999999999998. An axis whose count
    /// is not finite has no values.
    pub fn values(&self) -> Vec<f64> {
        match self.point_count() {
            Some(len) => (0..len)
                .map(|i| round_nano(self.start + i as f64 * self.step))
                .collect(),
            None => Vec::new(),
        }
    }

    /// A uniform axis of `points` values from `start` to `stop` inclusive.
    pub fn uniform(start: f64, stop: f64, points: usize) -> Axis {
        let points = points.max(2);
        Axis {
            start,
            stop,
            step: (stop - start) / (points - 1) as f64,
        }
    }
}

fn round_nano(v: f64) -> f64 {
    (v * 1e9).round() / 1e9
}

/// The bias grid: V_gs, V_ds and V_bs axes. Every combination is a point.
#[derive(Clone, Debug, PartialEq)]
pub struct BiasGrid {
    pub vgs: Axis,
    pub vds: Axis,
    pub vbs: Axis,
}

impl BiasGrid {
    pub fn defaults(polarity: Polarity, vdd: f64) -> Self {
        let s = polarity.sign();
        BiasGrid {
            vgs: Axis::uniform(0.0, s * vdd, 13),
            vds: Axis::uniform(0.0, s * vdd, 5),
            vbs: Axis::uniform(0.0, -s * vdd, 3),
        }
    }

    /// Points in table order: V_bs outermost, then V_ds, then V_gs.
    pub fn points(&self) -> Vec<Bias> {
        let mut out = Vec::new();
        for &vbs in &self.vbs.values() {
            for &vds in &self.vds.values() {
                for &vgs in &self.vgs.values() {
                    out.push(Bias { vgs, vds, vbs });
                }
            }
        }
        out
    }

    pub fn len(&self) -> usize {
        self.vgs.values().len() * self.vds.values().len() * self.vbs.values().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// One operating point, in device terminals with the source at 0 V.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bias {
    pub vgs: f64,
    pub vds: f64,
    pub vbs: f64,
}

/// Terminal order of every table and deck: drain, gate, source, bulk.
pub const TERMINALS: [char; 4] = ['d', 'g', 's', 'b'];

/// A complete request for one reference table.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub pdk: PdkId,
    /// The model or subcircuit name as the PDK spells it.
    pub device: String,
    pub kind: DeviceKind,
    pub polarity: Polarity,
    /// Width and length in micrometres.
    pub w_um: f64,
    pub l_um: f64,
    /// Extra instance parameters, appended to the instance card verbatim.
    pub params: Vec<(String, String)>,
    pub corner: String,
    pub temp_c: f64,
    pub grid: BiasGrid,
    /// The frequency at which G and C are read.
    pub freq_lo_hz: f64,
}

impl Request {
    /// The top of the frequency probe: one decade above `freq_lo_hz`, used
    /// only to check that G and C are frequency independent near it.
    pub fn freq_probe_hz(&self) -> f64 {
        self.freq_lo_hz * 10.0
    }

    /// The three probe frequencies: `freq_lo_hz`, their midpoint, `freq_probe_hz`.
    pub fn probe_frequencies(&self) -> [f64; 3] {
        let hi = self.freq_probe_hz();
        [self.freq_lo_hz, (self.freq_lo_hz + hi) / 2.0, hi]
    }

    /// Resolve a request against the catalogue: known devices take their
    /// kind, polarity and defaults from it; anything else needs `kind` given
    /// explicitly and an explicit grid.
    pub fn resolve(spec: &RequestSpec) -> Result<Self, String> {
        let pdk = spec.pdk.catalog();
        let known = pdk.device(&spec.device);
        let kind = match (spec.kind, known) {
            (Some(kind), _) => kind,
            (None, Some(device)) => device.kind,
            (None, None) => {
                return Err(format!(
                    "{} is not in the {} catalogue; pass --kind m or --kind x (and --w, --l, --vgs, --vds, --vbs)",
                    spec.device, spec.pdk
                ))
            }
        };
        let polarity = spec
            .polarity
            .or_else(|| known.map(|device| device.polarity))
            .ok_or_else(|| {
                format!(
                    "{} is not in the {} catalogue; pass --polarity n or p (and --w, --l)",
                    spec.device, spec.pdk
                )
            })?;
        let w_um = spec
            .w
            .or_else(|| known.map(|device| device.default_w))
            .ok_or_else(|| format!("--w is required for {}", spec.device))?;
        let l_um = spec
            .l
            .or_else(|| known.map(|device| device.default_l))
            .ok_or_else(|| format!("--l is required for {}", spec.device))?;
        if !(w_um.is_finite() && w_um > 0.0 && l_um.is_finite() && l_um > 0.0) {
            return Err(format!("w and l must be positive, got w={w_um} l={l_um}"));
        }
        let vdd = spec.vdd.or_else(|| known.map(|device| device.vdd));
        let grid = match (&spec.vgs, &spec.vds, &spec.vbs) {
            (Some(vgs), Some(vds), Some(vbs)) => BiasGrid {
                vgs: *vgs,
                vds: *vds,
                vbs: *vbs,
            },
            (None, None, None) => BiasGrid::defaults(
                polarity,
                vdd.ok_or_else(|| format!("--vdd is required for {}", spec.device))?,
            ),
            _ => {
                return Err("give either all of --vgs, --vds and --vbs or none of them".to_string())
            }
        };
        for (name, axis) in [("vgs", &grid.vgs), ("vds", &grid.vds), ("vbs", &grid.vbs)] {
            if axis.point_count().is_none_or(|len| len > 512) {
                return Err(format!("--{name} has more than 512 points"));
            }
        }
        if grid.len() > 4096 {
            return Err(format!(
                "the grid has {} points; the limit is 4096",
                grid.len()
            ));
        }
        let corner = spec.corner.clone().unwrap_or_else(|| default_corner(pdk));
        if !pdk.corners.split_whitespace().any(|c| c == corner) {
            return Err(format!(
                "unknown {} corner {corner:?} (corners: {})",
                spec.pdk, pdk.corners
            ));
        }
        if !spec.temp_c.is_finite() || spec.temp_c < -273.15 {
            return Err(format!("bad temperature {} C", spec.temp_c));
        }
        if !(spec.freq_lo_hz.is_finite() && spec.freq_lo_hz > 0.0) {
            return Err("freq-lo must be positive".to_string());
        }
        Ok(Request {
            pdk: spec.pdk,
            device: spec.device.clone(),
            kind,
            polarity,
            w_um,
            l_um,
            params: spec.params.clone(),
            corner,
            temp_c: spec.temp_c,
            grid,
            freq_lo_hz: spec.freq_lo_hz,
        })
    }

    /// A length in micrometres as the PDK's instance card spells it.
    pub fn format_length(&self, micron: f64) -> String {
        let micron = round_nano(micron);
        match self.pdk.catalog().length_style {
            LengthStyle::Micron => format!("{micron}"),
            LengthStyle::Metre => format!("{micron}u"),
        }
    }

    /// A canonical one-line description, the human-readable part of the cache key.
    pub fn describe(&self) -> String {
        let grid = &self.grid;
        format!(
            "pdk={} device={} kind={} w_um={} l_um={} params=[{}] corner={} temp_c={} vgs={}:{}:{} vds={}:{}:{} vbs={}:{}:{} freq_lo_hz={}",
            self.pdk,
            self.device,
            self.kind.as_str(),
            self.w_um,
            self.l_um,
            self.params
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join(","),
            self.corner,
            self.temp_c,
            grid.vgs.start,
            grid.vgs.stop,
            grid.vgs.step,
            grid.vds.start,
            grid.vds.stop,
            grid.vds.step,
            grid.vbs.start,
            grid.vbs.stop,
            grid.vbs.step,
            self.freq_lo_hz,
        )
    }
}

fn default_corner(pdk: &Pdk) -> String {
    pdk.corners
        .split_whitespace()
        .next()
        .unwrap_or("tt")
        .to_string()
}

/// What the caller supplies, before the catalogue fills in the rest.
#[derive(Clone, Debug, Default)]
pub struct RequestSpec {
    pub pdk: PdkId,
    pub device: String,
    pub kind: Option<DeviceKind>,
    pub polarity: Option<Polarity>,
    pub w: Option<f64>,
    pub l: Option<f64>,
    pub params: Vec<(String, String)>,
    pub corner: Option<String>,
    pub temp_c: f64,
    pub vdd: Option<f64>,
    pub vgs: Option<Axis>,
    pub vds: Option<Axis>,
    pub vbs: Option<Axis>,
    pub freq_lo_hz: f64,
}

impl RequestSpec {
    pub fn new(pdk: PdkId, device: &str) -> Self {
        Self {
            pdk,
            device: device.to_string(),
            temp_c: pdk.catalog().default_temp_c,
            freq_lo_hz: DEFAULT_FREQ_LO_HZ,
            ..RequestSpec::default()
        }
    }

    /// Resolve the specification against the catalogue.
    pub fn resolve(&self) -> Result<Request, String> {
        Request::resolve(self)
    }
}

/// Default frequency at which G and C are read; low enough to be the
/// quasi-static limit for any compact model.
pub const DEFAULT_FREQ_LO_HZ: f64 = 1e3;

/// Hash of every file under the PDK's fingerprint directories: the identity
/// of the model files the deck actually reads.
pub fn fingerprint_pdk(pdk: &Pdk, root: &Path) -> Result<String, String> {
    let mut hash = hash::Sha256::new();
    let mut paths = Vec::new();
    for dir in pdk.fingerprint_dirs {
        collect_files(&root.join(dir), &mut paths)?;
    }
    paths.sort();
    for path in paths {
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        hash.update(relative.as_bytes());
        hash.update(&[0]);
        let bytes =
            std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        hash.update(&(bytes.len() as u64).to_le_bytes());
        hash.update(&[0]);
        hash.update(&bytes);
    }
    Ok(hash::to_hex(&hash.finish()))
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            return Err(format!(
                "cannot read PDK directory {}: {e} (is --pdk-root an installed PDK root?)",
                dir.display()
            ))
        }
    };
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|e| format!("cannot stat {}: {e}", path.display()))?;
        if kind.is_dir() {
            collect_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

mod catalog {
    use super::*;

    macro_rules! mos {
        ($name:literal, $kind:expr, $pol:expr, $vdd:expr, $w:expr, $l:expr) => {
            CatalogDevice {
                name: $name,
                kind: $kind,
                polarity: $pol,
                vdd: $vdd,
                default_w: $w,
                default_l: $l,
            }
        };
    }

    pub(super) static SKY130_DEVICES: [CatalogDevice; 17] = [
        mos!(
            "sky130_fd_pr__nfet_01v8",
            DeviceKind::Subcircuit,
            Polarity::N,
            1.8,
            1.0,
            0.15
        ),
        mos!(
            "sky130_fd_pr__pfet_01v8",
            DeviceKind::Subcircuit,
            Polarity::P,
            1.8,
            1.0,
            0.15
        ),
        mos!(
            "sky130_fd_pr__nfet_01v8_lvt",
            DeviceKind::Subcircuit,
            Polarity::N,
            1.8,
            1.0,
            0.15
        ),
        mos!(
            "sky130_fd_pr__pfet_01v8_lvt",
            DeviceKind::Subcircuit,
            Polarity::P,
            1.8,
            1.0,
            0.35
        ),
        mos!(
            "sky130_fd_pr__pfet_01v8_hvt",
            DeviceKind::Subcircuit,
            Polarity::P,
            1.8,
            1.0,
            0.15
        ),
        mos!(
            "sky130_fd_pr__esd_nfet_01v8",
            DeviceKind::Subcircuit,
            Polarity::N,
            1.8,
            5.4,
            0.18
        ),
        mos!(
            "sky130_fd_pr__nfet_03v3_nvt",
            DeviceKind::Subcircuit,
            Polarity::N,
            3.3,
            1.0,
            0.5
        ),
        mos!(
            "sky130_fd_pr__nfet_05v0_nvt",
            DeviceKind::Subcircuit,
            Polarity::N,
            5.0,
            1.0,
            2.0
        ),
        mos!(
            "sky130_fd_pr__nfet_g5v0d10v5",
            DeviceKind::Subcircuit,
            Polarity::N,
            5.0,
            1.0,
            1.0
        ),
        mos!(
            "sky130_fd_pr__pfet_g5v0d10v5",
            DeviceKind::Subcircuit,
            Polarity::P,
            5.0,
            1.0,
            1.0
        ),
        mos!(
            "sky130_fd_pr__esd_nfet_g5v0d10v5",
            DeviceKind::Subcircuit,
            Polarity::N,
            5.0,
            17.5,
            0.55
        ),
        mos!(
            "sky130_fd_pr__esd_pfet_g5v0d10v5",
            DeviceKind::Subcircuit,
            Polarity::P,
            5.0,
            14.5,
            0.55
        ),
        mos!(
            "sky130_fd_pr__nfet_g5v0d16v0",
            DeviceKind::Subcircuit,
            Polarity::N,
            5.0,
            5.0,
            0.7
        ),
        mos!(
            "sky130_fd_pr__pfet_g5v0d16v0",
            DeviceKind::Subcircuit,
            Polarity::P,
            5.0,
            5.0,
            0.66
        ),
        mos!(
            "sky130_fd_pr__nfet_20v0",
            DeviceKind::Subcircuit,
            Polarity::N,
            20.0,
            60.0,
            2.0
        ),
        mos!(
            "sky130_fd_pr__pfet_20v0",
            DeviceKind::Subcircuit,
            Polarity::P,
            20.0,
            25.0,
            0.5
        ),
        mos!(
            "sky130_fd_pr__nfet_20v0_nvt",
            DeviceKind::Subcircuit,
            Polarity::N,
            20.0,
            60.0,
            2.0
        ),
    ];

    pub(super) static SKY130_FINGERPRINT: [&str; 2] = [
        "sky130/sky130A/libs.tech/ngspice",
        "sky130/sky130A/libs.ref/sky130_fd_pr/spice",
    ];

    pub(super) static GF180MCU_DEVICES: [CatalogDevice; 11] = [
        mos!("nfet_03v3", DeviceKind::Mosfet, Polarity::N, 3.3, 1.0, 0.28),
        mos!("pfet_03v3", DeviceKind::Mosfet, Polarity::P, 3.3, 1.0, 0.28),
        mos!("nfet_06v0", DeviceKind::Mosfet, Polarity::N, 6.0, 10.0, 1.0),
        mos!("pfet_06v0", DeviceKind::Mosfet, Polarity::P, 6.0, 10.0, 1.0),
        mos!(
            "nfet_06v0_nvt",
            DeviceKind::Mosfet,
            Polarity::N,
            6.0,
            10.0,
            1.8
        ),
        mos!(
            "nfet_05v0",
            DeviceKind::Subcircuit,
            Polarity::N,
            5.0,
            1.0,
            0.6
        ),
        mos!(
            "pfet_05v0",
            DeviceKind::Subcircuit,
            Polarity::P,
            5.0,
            10.0,
            0.5
        ),
        mos!(
            "nfet_03v3_dss",
            DeviceKind::Subcircuit,
            Polarity::N,
            3.3,
            10.0,
            0.28
        ),
        mos!(
            "pfet_03v3_dss",
            DeviceKind::Subcircuit,
            Polarity::P,
            3.3,
            10.0,
            0.28
        ),
        mos!(
            "nfet_06v0_dss",
            DeviceKind::Subcircuit,
            Polarity::N,
            6.0,
            10.0,
            0.6
        ),
        mos!(
            "pfet_06v0_dss",
            DeviceKind::Subcircuit,
            Polarity::P,
            6.0,
            10.0,
            0.5
        ),
    ];

    pub(super) static GF180MCU_FINGERPRINT: [&str; 1] = ["gf180mcu/gf180mcu_fd_pr/models/ngspice"];

    pub(super) static SKY130: Pdk = Pdk {
        id: PdkId::Sky130,
        library: "sky130/sky130A/libs.tech/ngspice/sky130.lib.spice",
        includes: "",
        corners: "tt ff ss sf fs",
        spiceinit: "set ngbehavior=hsa\nset ng_nomodcheck\n",
        default_temp_c: 27.0,
        length_style: LengthStyle::Micron,
        fingerprint_dirs: &SKY130_FINGERPRINT,
        upstream: "open_pdks sky130A (SkyWater sky130_fd_pr models, Apache-2.0)",
        devices: &SKY130_DEVICES,
    };

    pub(super) static GF180MCU: Pdk = Pdk {
        id: PdkId::Gf180mcu,
        library: "gf180mcu/gf180mcu_fd_pr/models/ngspice/sm141064.spice",
        includes: "gf180mcu/gf180mcu_fd_pr/models/ngspice/design.spice",
        corners: "typical ff ss fs sf",
        spiceinit: "",
        default_temp_c: 25.0,
        length_style: LengthStyle::Metre,
        fingerprint_dirs: &GF180MCU_FINGERPRINT,
        upstream: "gf180mcu_fd_pr (GlobalFoundries GF180MCU models, Apache-2.0)",
        devices: &GF180MCU_DEVICES,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_values_end_where_they_should() {
        assert_eq!(Axis::parse("0:1.8:0.15").unwrap().values().len(), 13);
        assert_eq!(
            Axis::parse("0:1.8:0.15").unwrap().values().last(),
            Some(&1.8)
        );
        assert_eq!(Axis::parse("0:-1.8:-0.15").unwrap().values().len(), 13);
        assert_eq!(
            Axis::parse("0:-1.8:-0.15").unwrap().values().last(),
            Some(&-1.8)
        );
        assert_eq!(Axis::parse("0").unwrap().values(), vec![0.0]);
    }

    #[test]
    fn axis_point_count_counts_without_building() {
        let axis = Axis::parse("0:1.8:0.15").unwrap();
        assert_eq!(axis.point_count(), Some(13));
        assert_eq!(axis.point_count(), Some(axis.values().len()));
        assert_eq!(Axis::parse("0").unwrap().point_count(), Some(1));
    }

    #[test]
    fn axis_rejects_bad_input() {
        assert!(Axis::parse("0:1:0").is_err());
        assert!(Axis::parse("0:1:-0.1").is_err());
        assert!(Axis::parse("0:1").is_err());
        assert!(Axis::parse("a:b:c").is_err());
    }

    #[test]
    fn resolve_rejects_an_axis_with_too_many_points_before_building_it() {
        for text in ["0:1:0.001", "0:1:1e-12", "0:1e300:1e-300"] {
            let mut spec = RequestSpec::new(PdkId::Gf180mcu, "nfet_03v3");
            spec.vgs = Some(Axis::parse(text).unwrap());
            spec.vds = Some(Axis::parse("0").unwrap());
            spec.vbs = Some(Axis::parse("0").unwrap());
            let error = Request::resolve(&spec).unwrap_err();
            assert_eq!(error, "--vgs has more than 512 points", "{text}");
        }
    }

    #[test]
    fn default_grid_follows_polarity() {
        let n = BiasGrid::defaults(Polarity::N, 1.8);
        assert_eq!(n.vgs.values().last(), Some(&1.8));
        assert_eq!(n.vbs.values(), vec![0.0, -0.9, -1.8]);
        assert_eq!(n.len(), 13 * 5 * 3);
        let p = BiasGrid::defaults(Polarity::P, 3.3);
        assert_eq!(p.vds.values().last(), Some(&-3.3));
        assert_eq!(p.vbs.values(), vec![0.0, 1.65, 3.3]);
    }

    #[test]
    fn points_run_gate_fastest() {
        let grid = BiasGrid {
            vgs: Axis::parse("0:1:1").unwrap(),
            vds: Axis::parse("0:2:1").unwrap(),
            vbs: Axis::parse("0:-1:-1").unwrap(),
        };
        let points = grid.points();
        assert_eq!(points.len(), 2 * 3 * 2);
        assert_eq!(
            points[0],
            Bias {
                vgs: 0.0,
                vds: 0.0,
                vbs: 0.0
            }
        );
        assert_eq!(
            points[1],
            Bias {
                vgs: 1.0,
                vds: 0.0,
                vbs: 0.0
            }
        );
        assert_eq!(
            points[6],
            Bias {
                vgs: 0.0,
                vds: 0.0,
                vbs: -1.0
            }
        );
    }

    #[test]
    fn catalogue_devices_have_unique_names() {
        for pdk in PdkId::ALL {
            let names: Vec<&str> = pdk.catalog().devices.iter().map(|d| d.name).collect();
            let mut sorted = names.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), names.len(), "{} catalogue", pdk);
        }
    }

    #[test]
    fn resolve_fills_catalogue_defaults() {
        let mut spec = RequestSpec::new(PdkId::Sky130, "sky130_fd_pr__pfet_01v8");
        let request = Request::resolve(&spec).unwrap();
        assert_eq!(request.kind, DeviceKind::Subcircuit);
        assert_eq!(request.polarity, Polarity::P);
        assert_eq!(request.corner, "tt");
        assert_eq!(request.format_length(request.l_um), "0.15");
        assert_eq!(request.grid.vgs.values().last(), Some(&-1.8));

        spec.device = "sky130_fd_pr__mystery".to_string();
        assert!(Request::resolve(&spec.clone()).is_err());
        spec.kind = Some(DeviceKind::Subcircuit);
        spec.polarity = Some(Polarity::N);
        spec.w = Some(2.0);
        spec.l = Some(1.0);
        assert!(
            Request::resolve(&spec.clone()).is_err(),
            "needs a grid or vdd"
        );
        spec.vdd = Some(5.0);
        let request = Request::resolve(&spec).unwrap();
        assert_eq!(request.grid.vgs.values().last(), Some(&5.0));

        let gf = Request::resolve(&RequestSpec::new(PdkId::Gf180mcu, "nfet_03v3")).unwrap();
        assert_eq!(gf.kind, DeviceKind::Mosfet);
        assert_eq!(gf.format_length(gf.w_um), "1u");
        assert_eq!(gf.format_length(gf.l_um), "0.28u");
        assert_eq!(gf.corner, "typical");
    }

    #[test]
    fn resolve_rejects_unknown_corner() {
        let mut spec = RequestSpec::new(PdkId::Gf180mcu, "nfet_03v3");
        spec.corner = Some("tt".to_string());
        assert!(Request::resolve(&spec).is_err());
    }
}
