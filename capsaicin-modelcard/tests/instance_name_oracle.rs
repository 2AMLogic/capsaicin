//! The instance names the reader builds against the pinned oracle, on
//! decks that need no PDK (#336).
//!
//! ngspice names a MOSFET below subcircuit calls `m.<top>.<call>...<mos>`:
//! the MOSFET's type letter, the calls, then the MOSFET. A call into a
//! subcircuit defined inside the subcircuit the call is written in is
//! written `m.<call>`: `dev_n_scoped` of the mini fixtures defines `leaf`
//! and calls it as `xcore`, and its MOSFET is `m.x1.m.xcore.m0`, not
//! `m.x1.xcore.m0`. Measured on ngspice-47 on 2026-12-21 with
//! `listing expand`, on every nesting of up to seven calls into
//! subcircuits defined at the top level, inside the caller, beside it,
//! one level further out and two (1,977 decks, each run twice with the
//! same names):
//!
//! - A call takes the letter when it enters a subcircuit defined
//!   directly inside the one it is written in, unless a later call
//!   enters a subcircuit defined in a scope that holds the first one's
//!   subcircuit two or more levels down. All the way down a chain of
//!   them, `m.x1.m.xb.m.xc.m.xd.m0`; after a sibling call,
//!   `m.x1.m.xb.xc.m0`; a call into a subcircuit defined one level
//!   further out takes the letter off the call above it,
//!   `m.x1.m.xm.xc.xb.m0`, and one defined two levels out off the two
//!   above it. Wrapping a nesting in a subcircuit of its own adds a
//!   prefixed call and leaves the rest as it was:
//!   `m.x1.m.xa.m.xm.xc.xb.m0`.
//! - A top-level subcircuit is defined in the library root, which holds
//!   every other one two or more levels down: a call into one takes the
//!   letter off every call above it. Through a local subcircuit whose
//!   body calls a global one, the MOSFET is `m.x1.xb.xg.m0`. A subcircuit
//!   defined inside a top-level one is local all the same: `xg` into the
//!   global `gg`, `xb` into `gg`'s own `lb`, is `m.x1.xg.m.xb.m0`.
//! - The letter is the element's own: a resistor beside the MOSFET is
//!   `r.x1.r.xcore.r1`, a capacitor `c.x1.c.xcore.c1`.
//!
//! Every shape in `STEADY` is probed through `listing expand`, which
//! prints the expanded MOSFET line under its name, and the wrapped ones
//! also by `print @<name>[w]`. The last eleven were kept from the oracle
//! by #339 on a report that ngspice-47's listing changed from one run of
//! a deck to the next; the report came from the reading of the rule that
//! preceded the sweep above. It did not reproduce: re-measured on
//! 2026-12-21, the day of the sweep and the report, each of the 21 decks
//! 1,398 times on the pinned ngspice-47, 630 times as the test runs it
//! and 768 times with the deck's path, environment and comment line
//! lengthened, with and without `-n` and a `.spiceinit`, and again with
//! address-space randomisation off; every run listed the spelling in
//! `printed` and no other. The shape with the call two levels out cannot
//! be probed by name: `show all` lists its MOSFET as `m.x1.m.xm.xc.xb.m0`,
//! but a lookup by that name, `print @...[w]` or `show`, fails in most
//! decks; its wrapped form resolves.
//!
//! Without the oracle these tests print why and pass; the reader's names
//! are checked on the same decks without it.

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use capsaicin_modelcard::{Instance, Library, ResolvedInstance};
use common::{close, ngspice, run_deck, Oracle};

/// One nesting of subcircuit definitions: the definitions, the calls the
/// reader meets on the way to the MOSFET and which of them ngspice
/// prefixes, and the name ngspice prints for the MOSFET. Each deck
/// instantiates `ga` as `x1`, and its MOSFET is `m0 d g s b n w=1u l=1u`
/// in the last subcircuit on the way.
struct Shape {
    name: &'static str,
    definitions: &'static str,
    calls: &'static [&'static str],
    local: &'static [bool],
    printed: &'static str,
}

/// A local subcircuit with the MOSFET, called by the subcircuit that
/// defines it.
const OWN: &str = ".subckt ga d g s b
.subckt lb d g s b
m0 d g s b n w=1u l=1u
.ends lb
xb d g s b lb
.ends ga
";

/// The same, the MOSFET three local subcircuits down, each defined
/// inside the one that calls it.
const OWN_BELOW_OWN: &str = ".subckt ga d g s b
.subckt lb d g s b
.subckt lc d g s b
.subckt ld d g s b
m0 d g s b n w=1u l=1u
.ends ld
xd d g s b ld
.ends lc
xc d g s b lc
.ends lb
xb d g s b lb
.ends ga
";

/// A local subcircuit calling a sibling of it, defined in the scope
/// further out.
const SIBLING: &str = ".subckt ga d g s b
.subckt lc d g s b
m0 d g s b n w=1u l=1u
.ends lc
.subckt lb d g s b
xc d g s b lc
.ends lb
xb d g s b lb
.ends ga
";

/// Two calls, each into a sibling of the subcircuit it is written in.
const SIBLINGS_CHAIN: &str = ".subckt ga d g s b
.subckt ld d g s b
m0 d g s b n w=1u l=1u
.ends ld
.subckt lc d g s b
xd d g s b ld
.ends lc
.subckt lb d g s b
xc d g s b lc
.ends lb
xb d g s b lb
.ends ga
";

/// A local subcircuit whose body calls a global one holding the MOSFET.
const GLOBAL_BELOW_LOCAL: &str = ".subckt gg d g s b
m0 d g s b n w=1u l=1u
.ends gg
.subckt ga d g s b
.subckt lb d g s b
xg d g s b gg
.ends lb
xb d g s b lb
.ends ga
";

/// A local call, a sibling call, then a global one holding the MOSFET.
const GLOBAL_TWO_BELOW_LOCAL: &str = ".subckt gg d g s b
m0 d g s b n w=1u l=1u
.ends gg
.subckt ga d g s b
.subckt lc d g s b
xg d g s b gg
.ends lc
.subckt lb d g s b
xc d g s b lc
.ends lb
xb d g s b lb
.ends ga
";

/// A global subcircuit calling a local one defined inside it.
const LOCAL_IN_GLOBAL: &str = ".subckt gg d g s b
.subckt lb d g s b
m0 d g s b n w=1u l=1u
.ends lb
xb d g s b lb
.ends gg
.subckt ga d g s b
xg d g s b gg
.ends ga
";

/// A local subcircuit defined two levels out, called below two local
/// ones.
const TWO_LEVELS_OUT: &str = ".subckt ga d g s b
.subckt lb d g s b
m0 d g s b n w=1u l=1u
.ends lb
.subckt lc d g s b
.subckt ld d g s b
xb d g s b lb
.ends ld
xc d g s b ld
.ends lc
xm d g s b lc
.ends ga
";

/// `TWO_LEVELS_OUT` inside a subcircuit of its own, called by the one the
/// deck instantiates: the call into the wrapper takes the letter, and so
/// does the one below it.
const WRAPPED_TWO_LEVELS_OUT: &str = ".subckt ga d g s b
.subckt gi d g s b
.subckt lb d g s b
m0 d g s b n w=1u l=1u
.ends lb
.subckt lc d g s b
.subckt ld d g s b
xb d g s b lb
.ends ld
xc d g s b ld
.ends lc
xm d g s b lc
.ends gi
xa d g s b gi
.ends ga
";

/// `SIBLINGS_CHAIN` inside a subcircuit of its own.
const WRAPPED_SIBLINGS_CHAIN: &str = ".subckt ga d g s b
.subckt gi d g s b
.subckt ld d g s b
m0 d g s b n w=1u l=1u
.ends ld
.subckt lc d g s b
xd d g s b ld
.ends lc
.subckt lb d g s b
xc d g s b lc
.ends lb
xb d g s b lb
.ends gi
xa d g s b gi
.ends ga
";

/// The shapes ngspice names the same in every deck. The last eleven keep
/// their definitions where they are used.
const STEADY: [Shape; 21] = [
    Shape {
        name: "own",
        definitions: OWN,
        calls: &["xb"],
        local: &[true],
        printed: "m.x1.m.xb.m0",
    },
    Shape {
        name: "own-below-own",
        definitions: OWN_BELOW_OWN,
        calls: &["xb", "xc", "xd"],
        local: &[true, true, true],
        printed: "m.x1.m.xb.m.xc.m.xd.m0",
    },
    Shape {
        name: "sibling",
        definitions: SIBLING,
        calls: &["xb", "xc"],
        local: &[true, false],
        printed: "m.x1.m.xb.xc.m0",
    },
    Shape {
        name: "siblings-chain",
        definitions: SIBLINGS_CHAIN,
        calls: &["xb", "xc", "xd"],
        local: &[true, false, false],
        printed: "m.x1.m.xb.xc.xd.m0",
    },
    Shape {
        name: "global-below-local",
        definitions: GLOBAL_BELOW_LOCAL,
        calls: &["xb", "xg"],
        local: &[false, false],
        printed: "m.x1.xb.xg.m0",
    },
    Shape {
        name: "global-two-below-local",
        definitions: GLOBAL_TWO_BELOW_LOCAL,
        calls: &["xb", "xc", "xg"],
        local: &[false, false, false],
        printed: "m.x1.xb.xc.xg.m0",
    },
    Shape {
        name: "local-in-global",
        definitions: LOCAL_IN_GLOBAL,
        calls: &["xg", "xb"],
        local: &[false, true],
        printed: "m.x1.xg.m.xb.m0",
    },
    Shape {
        name: "two-levels-out",
        definitions: TWO_LEVELS_OUT,
        calls: &["xm", "xc", "xb"],
        local: &[true, false, false],
        printed: "m.x1.m.xm.xc.xb.m0",
    },
    Shape {
        name: "wrapped-two-levels-out",
        definitions: WRAPPED_TWO_LEVELS_OUT,
        calls: &["xa", "xm", "xc", "xb"],
        local: &[true, true, false, false],
        printed: "m.x1.m.xa.m.xm.xc.xb.m0",
    },
    Shape {
        name: "wrapped-siblings-chain",
        definitions: WRAPPED_SIBLINGS_CHAIN,
        calls: &["xa", "xb", "xc", "xd"],
        local: &[true, true, false, false],
        printed: "m.x1.m.xa.m.xb.xc.xd.m0",
    },
    Shape {
        name: "own-own-sibling",
        definitions: ".subckt ga d g s b
.subckt lc d g s b
.subckt ld d g s b
xb d g s b le
.ends ld
.subckt le d g s b
m0 d g s b n w=1u l=1u
.ends le
xc d g s b ld
.ends lc
xm d g s b lc
.ends ga
",
        calls: &["xm", "xc", "xb"],
        local: &[true, true, false],
        printed: "m.x1.m.xm.m.xc.xb.m0",
    },
    Shape {
        name: "own-own-sibling-sibling",
        definitions: ".subckt ga d g s b
.subckt lb d g s b
.subckt lc d g s b
xd d g s b ld
.ends lc
xc d g s b lc
.ends lb
xb d g s b lb
.subckt ld d g s b
xe d g s b le
.ends ld
.subckt le d g s b
m0 d g s b n w=1u l=1u
.ends le
.ends ga
",
        calls: &["xb", "xc", "xd", "xe"],
        local: &[true, false, false, false],
        printed: "m.x1.m.xb.xc.xd.xe.m0",
    },
    Shape {
        name: "own-own-sibling-own",
        definitions: ".subckt ga d g s b
.subckt lc d g s b
.subckt ld d g s b
xb d g s b le
.ends ld
.subckt le d g s b
.subckt lf d g s b
m0 d g s b n w=1u l=1u
.ends lf
xf d g s b lf
.ends le
xc d g s b ld
.ends lc
xm d g s b lc
.ends ga
",
        calls: &["xm", "xc", "xb", "xf"],
        local: &[true, true, false, true],
        printed: "m.x1.m.xm.m.xc.xb.m.xf.m0",
    },
    Shape {
        name: "own-own-sibling-own-sibling",
        definitions: ".subckt ga d g s b
.subckt lc d g s b
.subckt ld d g s b
xb d g s b le
.ends ld
.subckt le d g s b
.subckt lf d g s b
xg d g s b lg
.ends lf
.subckt lg d g s b
m0 d g s b n w=1u l=1u
.ends lg
xf d g s b lf
.ends le
xc d g s b ld
.ends lc
xm d g s b lc
.ends ga
",
        calls: &["xm", "xc", "xb", "xf", "xg"],
        local: &[true, true, false, true, false],
        printed: "m.x1.m.xm.m.xc.xb.m.xf.xg.m0",
    },
    Shape {
        name: "own-own-sibling-own-own",
        definitions: ".subckt ga d g s b
.subckt lc d g s b
.subckt ld d g s b
xb d g s b le
.ends ld
.subckt le d g s b
.subckt lf d g s b
.subckt lg d g s b
m0 d g s b n w=1u l=1u
.ends lg
xg d g s b lg
.ends lf
xf d g s b lf
.ends le
xc d g s b ld
.ends lc
xm d g s b lc
.ends ga
",
        calls: &["xm", "xc", "xb", "xf", "xg"],
        local: &[true, true, false, true, true],
        printed: "m.x1.m.xm.m.xc.xb.m.xf.m.xg.m0",
    },
    Shape {
        name: "own-sibling-own",
        definitions: ".subckt ga d g s b
.subckt lb d g s b
xc d g s b lc
.ends lb
.subckt lc d g s b
.subckt ld d g s b
m0 d g s b n w=1u l=1u
.ends ld
xd d g s b ld
.ends lc
xb d g s b lb
.ends ga
",
        calls: &["xb", "xc", "xd"],
        local: &[true, false, true],
        printed: "m.x1.m.xb.xc.m.xd.m0",
    },
    Shape {
        name: "own-sibling-own-own",
        definitions: ".subckt ga d g s b
.subckt lb d g s b
xc d g s b lc
.ends lb
.subckt lc d g s b
.subckt ld d g s b
.subckt le d g s b
m0 d g s b n w=1u l=1u
.ends le
xe d g s b le
.ends ld
xd d g s b ld
.ends lc
xb d g s b lb
.ends ga
",
        calls: &["xb", "xc", "xd", "xe"],
        local: &[true, false, true, true],
        printed: "m.x1.m.xb.xc.m.xd.m.xe.m0",
    },
    Shape {
        name: "own-sibling-sibling-own",
        definitions: ".subckt ga d g s b
.subckt lb d g s b
xc d g s b lc
.ends lb
.subckt lc d g s b
xd d g s b ld
.ends lc
.subckt ld d g s b
.subckt le d g s b
m0 d g s b n w=1u l=1u
.ends le
xe d g s b le
.ends ld
xb d g s b lb
.ends ga
",
        calls: &["xb", "xc", "xd", "xe"],
        local: &[true, false, false, true],
        printed: "m.x1.m.xb.xc.xd.m.xe.m0",
    },
    Shape {
        name: "own-sibling-sibling-own-own",
        definitions: ".subckt ga d g s b
.subckt lb d g s b
xc d g s b lc
.ends lb
.subckt lc d g s b
xd d g s b ld
.ends lc
.subckt ld d g s b
.subckt le d g s b
.subckt lf d g s b
m0 d g s b n w=1u l=1u
.ends lf
xf d g s b lf
.ends le
xe d g s b le
.ends ld
xb d g s b lb
.ends ga
",
        calls: &["xb", "xc", "xd", "xe", "xf"],
        local: &[true, false, false, true, true],
        printed: "m.x1.m.xb.xc.xd.m.xe.m.xf.m0",
    },
    Shape {
        name: "own-two-out-own",
        definitions: ".subckt ga d g s b
.subckt lc d g s b
.subckt ld d g s b
xb d g s b le
.ends ld
xc d g s b ld
.ends lc
.subckt le d g s b
.subckt lf d g s b
m0 d g s b n w=1u l=1u
.ends lf
xf d g s b lf
.ends le
xm d g s b lc
.ends ga
",
        calls: &["xm", "xc", "xb", "xf"],
        local: &[true, false, false, true],
        printed: "m.x1.m.xm.xc.xb.m.xf.m0",
    },
    Shape {
        name: "own-own-sibling-own-sibling-own",
        definitions: ".subckt ga d g s b
.subckt lc d g s b
.subckt ld d g s b
xb d g s b le
.ends ld
.subckt le d g s b
.subckt lh d g s b
.subckt li d g s b
m0 d g s b n w=1u l=1u
.ends li
xi d g s b li
.ends lh
.subckt lf d g s b
xh d g s b lh
.ends lf
xf d g s b lf
.ends le
xc d g s b ld
.ends lc
xm d g s b lc
.ends ga
",
        calls: &["xm", "xc", "xb", "xf", "xh", "xi"],
        local: &[true, true, false, true, false, true],
        printed: "m.x1.m.xm.m.xc.xb.m.xf.xh.m.xi.m0",
    },
];

/// Numbers the scratch directories, so tests that run in parallel do not
/// share one.
static NEXT: AtomicUsize = AtomicUsize::new(0);

impl Shape {
    /// The deck: the definitions, the model, the instance, and a control
    /// block that lists the expanded circuit.
    fn deck(&self) -> String {
        format!(
            "* {}\n{}\n.model n nmos level=1\nvd d 0 1\nvg g 0 1\nx1 d g 0 0 ga\n.op\n.control\nrun\nlisting expand\nquit\n.endc\n.end\n",
            self.name, self.definitions
        )
    }

    /// The MOSFET's line as `listing expand` prints it.
    fn line(&self) -> String {
        format!("{} d g 0 0 n w=1u l=1u", self.printed)
    }
}

/// What the reader needs from a deck: its model and subcircuits, which
/// are everything before the control block.
fn definitions(deck: &str) -> String {
    format!("{}\n.end\n", deck.split(".control").next().unwrap())
}

/// The pinned oracle, or `None` with the reason printed.
fn oracle() -> Option<Oracle> {
    let oracle = ngspice();
    if oracle.is_none() {
        eprintln!("skipping: no ngspice oracle; see CAPSAICIN_NGSPICE");
    }
    oracle
}

/// A value ngspice printed for a MOSFET parameter, `@<name>[<param>]`.
fn printed(out: &str, name: &str, param: &str) -> Option<f64> {
    let prefix = format!("@{name}[{param}] =");
    out.lines()
        .find_map(|line| line.strip_prefix(&prefix))?
        .trim()
        .parse()
        .ok()
}

/// Whether `listing expand` wrote `line`.
fn listed(out: &str, line: &str) -> bool {
    out.lines()
        .filter_map(|text| text.split_once(" : "))
        .any(|(_, text)| text == line)
}

/// The reader on `definitions`, written to a file of their own.
fn reader(definitions: &str) -> Library {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-modelcard-names-{}-{n}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("names.spice");
    std::fs::write(&file, definitions).unwrap();
    let lib = Library::load(&file).unwrap_or_else(|e| panic!("loading the deck: {e}"));
    let _ = std::fs::remove_dir_all(&dir);
    lib
}

fn resolve(lib: &Library, instance: &Instance) -> ResolvedInstance {
    lib.resolve(instance)
        .unwrap_or_else(|e| panic!("resolving {}: {e}", instance.name))
}

/// The mini fixtures, as a deck includes them.
fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/mini")
        .join(path)
}

/// The `series` section of the mini fixtures, as a deck loads it: the
/// corner's scale, the nMOS wrappers and the cards inside them.
fn series_deck(instances: &[&str], prints: &[&str]) -> String {
    let mut text =
        String::from("* capsaicin-modelcard oracle deck: instance names\n.param mc_switch = 0\n");
    for path in ["corners/tt.spice", "devices/nmos.lib", "devices/series.lib"] {
        text.push_str(&format!(".include \"{}\"\n", fixture(path).display()));
    }
    text.push_str("vd d 0 1\nvg g 0 1\n");
    for instance in instances {
        text.push_str(instance);
        text.push('\n');
    }
    text.push_str(".op\n.control\nrun\n");
    for name in prints {
        text.push_str(&format!("print @{name}[w]\n"));
    }
    text.push_str("quit\n.endc\n.end\n");
    text
}

/// The name without the letter, which the reader gave before #336.
const REFUSED: [&str; 1] = ["m.x1.xcore.m0"];

/// The names the reader gives for `dev_n_scoped`, whose MOSFET sits in a
/// subcircuit it defines itself, and for a wrapper over a top-level one,
/// resolve in ngspice to a MOSFET of the width the reader resolved; the
/// name without the letter is refused.
#[test]
fn the_fixture_names_resolve_in_ngspice() {
    let Some(oracle) = oracle() else {
        return;
    };
    eprintln!(
        "oracle: {} ({})",
        oracle.identified.version(),
        oracle.source
    );
    let lib = Library::load_section(fixture("root.spice"), "series")
        .unwrap_or_else(|e| panic!("loading the series section: {e}"));
    let probes = [
        (
            "x1",
            "x1 d g 0 0 dev_n_scoped",
            Instance::subckt("dev_n_scoped"),
        ),
        (
            "x2",
            "x2 d g 0 0 dev_n_wide w = 0.5 l = 0.15",
            Instance::subckt("dev_n_wide").w(0.5).l(0.15),
        ),
    ];
    let fets: Vec<ResolvedInstance> = probes.iter().map(|(_, _, i)| resolve(&lib, i)).collect();
    let names: Vec<String> = fets
        .iter()
        .zip(&probes)
        .map(|(fet, (top, _, _))| fet.ngspice_name(top))
        .collect();
    let prints: Vec<&str> = names.iter().map(String::as_str).chain(REFUSED).collect();
    let out = run_deck(
        "instance-names-fixture",
        &series_deck(&probes.each_ref().map(|probe| probe.1), &prints),
        "",
        &oracle,
    )
    .expect("ngspice run");
    for (fet, name) in fets.iter().zip(&names) {
        let reference = printed(&out, name, "w")
            .unwrap_or_else(|| panic!("ngspice does not resolve `{name}`:\n{out}"));
        assert!(
            close(1e-6, reference) && close(fet.w, reference),
            "{name}: mine {}, ngspice {reference}",
            fet.w
        );
    }
    for name in REFUSED {
        assert!(
            out.lines()
                .any(|line| line == format!("Error: no such device or model name {name}")),
            "`{name}` is a device in ngspice:\n{out}"
        );
        assert_eq!(printed(&out, name, "w"), None, "`{name}` printed a value");
    }
}

/// The reader on `shape`'s deck: the calls it meets, the ones ngspice
/// prefixes, and the spelling.
fn resolved_as_printed(shape: &Shape) {
    let deck = shape.deck();
    let fet = resolve(&reader(&definitions(&deck)), &Instance::subckt("ga"));
    assert_eq!(fet.calls, shape.calls, "{}", shape.name);
    assert_eq!(fet.local_calls, shape.local, "{}", shape.name);
    assert_eq!(fet.ngspice_name("x1"), shape.printed, "{}", shape.name);
}

/// The reader's names on the nestings of local subcircuits, each held to
/// the line ngspice lists the MOSFET under.
#[test]
fn nested_calls_are_named_as_ngspice_names_them() {
    for shape in &STEADY {
        resolved_as_printed(shape);
    }
    let Some(oracle) = oracle() else {
        return;
    };
    eprintln!(
        "oracle: {} ({})",
        oracle.identified.version(),
        oracle.source
    );
    for shape in &STEADY {
        let out = run_deck(shape.name, &shape.deck(), "", &oracle).expect("ngspice run");
        assert!(
            listed(&out, &shape.line()),
            "{}: ngspice does not list `{}`:\n{out}",
            shape.name,
            shape.line()
        );
    }
}

/// A deck that prints the MOSFET's width under the reader's name.
fn probe_deck(shape: &Shape, name: &str) -> String {
    shape
        .deck()
        .replace("listing expand", &format!("print @{name}[w]"))
}

/// The names the reader gives below a local wrapper resolve in ngspice to
/// the MOSFET, by width, not only in `listing expand`.
#[test]
fn wrapped_names_resolve_in_ngspice() {
    let Some(oracle) = oracle() else {
        return;
    };
    eprintln!(
        "oracle: {} ({})",
        oracle.identified.version(),
        oracle.source
    );
    for shape in STEADY.iter().filter(|s| s.name.starts_with("wrapped-")) {
        let fet = resolve(
            &reader(&definitions(&shape.deck())),
            &Instance::subckt("ga"),
        );
        let name = fet.ngspice_name("x1");
        let out =
            run_deck(shape.name, &probe_deck(shape, &name), "", &oracle).expect("ngspice run");
        let reference = printed(&out, &name, "w")
            .unwrap_or_else(|| panic!("{}: ngspice does not resolve `{name}`:\n{out}", shape.name));
        assert!(close(1e-6, reference), "{name}: ngspice {reference}");
    }
}
