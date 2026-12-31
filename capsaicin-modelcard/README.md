# capsaicin-modelcard

A SPICE model-card and library reader for open-PDK MOSFETs: the `.model`
cards of a binned BSIM4 family, the `.lib` sections that hold a corner,
the parameters they carry, and the subcircuit wrappers a PDK puts around
each device, read from an install of [2AMLogic/pdks] and resolved to one
instance's bin and parameter set. Written from scratch; nothing of a PDK
is vendored.

[2AMLogic/pdks]: https://github.com/2AMLogic/pdks

```rust
use capsaicin_modelcard::{Instance, Pdk, Pdks};

let pdks = Pdks::from_env()?;                       // PDK_ROOT, set by pdks/env.sh
let sky = pdks.library(Pdk::Sky130, "tt")?;
let fet = sky.resolve(&Instance::subckt("sky130_fd_pr__nfet_01v8").w(1.0).l(0.15))?;
assert_eq!(fet.bin, "sky130_fd_pr__nfet_01v8__model.62");
```

Sizes go in as the PDK's own decks write them, micrometres for sky130
and metres for gf180mcu, and come out in metres. Bin selection follows
the two ways ngspice picks a bin, measured against ngspice-47 on both
PDKs; the reader is checked against it value by value in the tests that
need the installed PDKs, and on a hand-written library otherwise. Its
expressions are parsed and evaluated by `capsaicin-netlist`'s expression
evaluator, the workspace's one.

For SG13G2 bipolar devices, load a deterministic section of `cornerHBT.lib`
with `Library::load_section` and call `Library::resolve_sg13_hbt` with the
wrapper instance and the circuit temperature in °C. The result holds the
VBIC 1.3 arguments and substrate and thermal connections. The HBT binder
accepts direct temperature expressions in the model card and diagnoses
scalar corner or wrapper definitions that read `temper`.
[SG13G2 HBT binding and DC checks](../docs/verilog-a.md#sg13g2-hbt-wrappers-in-dc).

The guide, the measured rules and the timings are in
[`docs/modelcard.md`](../docs/modelcard.md).

Licence: MIT, as the workspace.
