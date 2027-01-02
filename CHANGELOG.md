# Changelog

The changes a release carries, written for the reader of that release: what
changed, and why it matters. The format is set out in
[`CONTRIBUTING.md`](CONTRIBUTING.md#releases-and-the-changelog).

## Unreleased

### Added

- The `bsim4_block` benchmark compares per-instance DC evaluation on the
  scalar and block paths and checks every output bit. Before running
  `cargo bench`, [fetch and select the pinned sky130 and gf180mcu
  libraries](docs/benchmarks.md#in-ci) (#700).
- `capsaicin-modelcard`'s `Library::resolve_diodes` returns the diodes a
  wrapper subcircuit connects, with their nodes, cards and geometry. With it,
  the sky130 cells with internal nodes and the 20 V wrappers whose diodes
  conduct are solved from their ports and match ngspice-47 (#607).
- `capsaicin::bsim4::MosfetBlock` carries the intrinsic, overlap and
  junction charges of BSIM4, so AC and transient analyses run on circuits
  with MOSFETs. An inverter, a ring oscillator and a two-stage op-amp on
  sky130 and gf180mcu match ngspice-47 on committed decks in operating point,
  DC transfer and transient (#124).
- `MosfetBlock` includes the three substrate nodes for `rbodymod` 1 and 2,
  so the junction charges and currents see the five body resistances in
  AC and transient as well as DC. Use `MosfetBlock::connections` to wire
  the extra terminals in a block that contains such a device (#124).
- `capsaicin::newton::Block::capacitance_crossing` lets a block signal a
  capacitance step between two sets of terminal voltages. Transient step
  control can restart at that crossing, including when the step shows in a
  controlled voltage, and still checks the currents of independent branches
  (#124).
- The BSIM-CMG oracle check now solves an ASAP7 FinFET inverter with the
  generated block and the real TT cards, and compares its DC transfer curve
  and switching transient with ngspice (#686).
- `TransientAnalysis::with_blocks_and_nodeset` starts the startup operating
  point of a circuit with blocks from given node voltages, as `.nodeset`
  (#686).
- SG13G2's non-quasi-static PSP path: `Library::resolve_psp` now binds the
  `pspnqs103va` cards that `rfmode=1` selects, and `tools/oracle/sg13-nqs`
  compares the four MOSFET wrappers and both ESD clamps with ngspice-47 in DC
  port currents and port admittances from 1 MHz to 100 GHz (#662).
- `tools/oracle/sg13-hbt` checks the nominal SG13G2 HBT's forward storage
  and charge derivatives, and compares its current gain, fT and switching
  waveform with both ngspice VBIC references at 27 and 75 °C (#685).
- `tools/oracle/sg13-psp` compares SG13G2's quasi-static PSP library devices
  (the four MOSFETs, both ESD clamps and both MOS capacitors) with ngspice-47
  in terminal currents, conductances and capacitances, and an LV inverter in
  DC and transient. `PspDevice::complete_arguments` refuses a card parameter
  the model does not declare (#661).
- `capsaicin_modelcard::Library::resolve_psp` binds IHP SG13G2's nominal LV
  and HV MOSFET wrappers to the inputs of a PSP device, checked against
  ngspice-47 by `tools/oracle/sg13-mos`. The reader now evaluates `.if`
  blocks inside subcircuits (#660).
- The BSIM-CMG oracle check now compares terminal currents, DC conductances
  and AC admittances with ngspice across 864 operating points on all 24
  ASAP7 card/corner pairs. It checks charge conservation and all 36 charge
  derivatives at each point (#681).
- `capsaicin_modelcard::Asap7Corner` reads the 24 ASAP7 r1p7 FinFET
  cards. The BSIM-CMG oracle check binds each card and compares the four
  signed terminal currents of both TT RVT devices with ngspice (#675).
- `capsaicin_modelcard::Library::resolve_wrapper` reads a subcircuit that
  wraps one compiled (Verilog-A) device, and
  `tools/oracle/sg13-wrappers` checks the five SG13G2 passive wrappers
  resolved that way against ngspice in binding, DC, AC and transient
  (#674).
- `capsaicin::bsim4::MosfetBlock` solves DC operating points of circuits
  with BSIM4 devices, with internal nodes for the drain and source
  resistances, and matches ngspice-47 on committed circuit decks (#123).
- `capsaicin::newton::Limiter::PolarJunction` limits the bulk junctions of
  p-channel devices as those of n-channel ones. It is a new variant of a
  public enum (#123).
- `capsaicin::bsim4::Block` evaluates many BSIM4 instances from and to
  struct-of-arrays buffers, doing each instance's bias-independent setup
  once. On x86-64 with SSE2 and AArch64 with NEON, pairs of devices now
  evaluate their body-bias and depletion equations with SIMD. Callers can
  also select `Block::evaluate_scalar`. Both paths match the single-device
  results bit for bit (#649, #650).
- The Gummel-Poon bipolar transistor supports forward excess phase in AC
  and transient. The two SKY130 5.5 V NPN cards and the 11 V NPN card now
  load and match ngspice-47 in DC and AC (#618).
- `tools/oracle/bsimcmg-device --check` now compares generated BSIM-CMG
  four-port AC admittances and a switching waveform with ngspice. It also
  checks all six terminals for charge conservation and correct charge
  derivatives (#619).
- `capsaicin::bsim4::Dc::junction_charges` gives the depletion charge and
  capacitance of the BSIM4 source and drain junctions, with the capacitance
  checked against ngspice-47 on self-authored cards and on sky130 and
  gf180mcu cards (#121).
- `capsaicin::bsim4::Dc::terminal_charges` and `Dc::overlap_charges` give
  the intrinsic (`capmod = 2`), gate overlap and outer fringing charges and
  capacitances of BSIM4, compared with ngspice-47. Overlap cards that the
  oracle answers differently from deck to deck are refused;
  `docs/bsim4.md` lists them and what is not covered (#121).
- `Dc::charges_at_intrinsic_bias` evaluates BSIM4 charge at known internal
  terminal voltages. The four charges and all 16 capacitances are checked
  against ngspice-47 across the sky130 and gf180mcu catalogue grid (#627).
- The four-port BSIM4 capacitance matrix is checked against ngspice-47 at
  67,275 catalogue bias points across all 11 gf180mcu devices and 12 sky130
  devices. `Dc::substrate_conductances` supplies the impact-ionisation
  slopes used by the small-signal wrapper comparison (#629).
- The same four-port comparison covers sky130's `nfet_20v0`,
  `nfet_20v0_nvt` and `pfet_20v0`, with their bias-dependent drift resistor
  and parasitic diodes, at every catalogue corner, temperature and bias
  including the zero-bias tuples of `nfet_20v0`, which sit on a C-V jump
  (#121).
- Callers can stamp BSIM4 source and drain contacts using
  `Dc::series_resistances` and evaluate the device at the internal nodes
  with `Dc::with_resistances_outside`. The four-port capacitance comparison
  uses both methods for sky130's 16 V nFET and pFET (#640).
- The BSIM4 DC core gives the conductances of an off device whose current
  rounds by more than its narrow difference steps allow, as of
  `nfet_20v0_nvt` at 125 °C and a −20 V body, where it refused the point
  (#121).
- `Dc::gate_network` evaluates the gate electrode and channel-reflected
  resistances of `rgatemod = 3`, and the sky130 RF FETs' four-port admittance
  is compared with ngspice-47 (#121).
- The port admittance comparison with ngspice-47 covers all 30 single-MOSFET
  sky130 RF cores and the 171 RF cells that wire FET wrappers directly to
  their ports. Of the 22 RF cells with internal nodes, ngspice refuses three;
  the intrinsic charges and capacitances of the other nineteen are compared,
  and their port comparison is deferred (#607, #121).
- The BSIM4 intrinsic and four-port capacitances are compared with ngspice-47
  on conducting sky130 and gf180mcu wrappers at further widths, lengths and
  finger counts, forward and reverse (#121).
- The BSIM4 DC core's drain current and conductances are compared with
  ngspice-47 on the sky130 and gf180mcu model cards across bias, geometry,
  bin, corner and temperature. `docs/bsim4.md` records the reproducing
  command and what the comparison does not cover (#120).
- `tools/oracle/bsimcmg-device --check` compares all four terminal currents
  and the DC conductance matrix of generated n- and p-channel BSIM-CMG
  devices with pinned ngspice. The generated constructors reject cards that
  request a topology the block cannot simulate (#602).
- The Verilog-A compiler lowers `@(initial_step)` initializers whose values
  can be reconstructed on every evaluation, including literal-name
  `$simparam` reads with explicitly supplied initial values.
  `-D__VAMS_COMPACT_MODELING__` selects compact-model source variants
  such as VBIC 1.3 (#601).
- `capsaicin-modelcard` binds all six SG13G2 NPN HBT wrappers for DC.
  `tools/oracle/sg13-hbt` checks their electrical and thermal behavior
  against both VBIC 1.3 and the PDK's native level-9 wrappers (#678).
- `tools/oracle/sg13-hbt` generates the pinned SG13G2 VBIC 1.3 block and
  compares its npn and pnp DC terminal currents with ngspice running the
  OpenVAF build of the same source (#601).
- The SPICE junction diode, `level = 1` and `level = 3`, as
  `capsaicin::diode`: the first device model that runs as a block in the
  operating point, AC and transient analyses, checked against ngspice. It
  comes with `Limiter::Breakdown`, which limits a junction into reverse
  breakdown ([`docs/diode.md`](docs/diode.md), #585).
- The built-in Gummel-Poon bipolar transistor (`level = 1` `npn` and `pnp`),
  `capsaicin::bjt`, checked against ngspice in DC, AC and transient. Bandgap
  and temperature-sensor circuits on the sky130 `pnp`, gf180mcu and SG13G2
  `pnpMPA` cards can now be solved (#599).
- The Verilog-A time integral `idt`, in all its forms: an initial condition,
  a reset, and an absolute tolerance or a nature. Generated blocks solve it at
  the operating point, linearize it for AC and integrate it in a transient.
  SG13G2's non-quasi-static PSP needs it (#578). For code that implements or
  matches these types: `Block` gains `evaluate_dynamic`, `Charges` carries
  `IntegralState`, the graph's `Input` gains `Dynamic` and `Model` gains
  `integrals`.
- The IHP SG13G2 MoM capacitors, `cap_cmomi` and `cap_cmomf`, are compiled for
  the ngspice oracle, and `tools/oracle/mom-device` generates their Rust blocks
  from the pinned PDK sources and checks them against ngspice in DC, AC and
  transient (#568).
- `tools/oracle/sg13-passives` checks the generated SG13G2 resistor and
  MOS varactor blocks against pinned ngspice, including resistor
  self-heating, varactor admittance and ramp current (#588).
- `tools/oracle/sg13-passives` compares the complete SG13G2 varactor with
  ngspice, including its terminal wiring, leakage, gate admittance and loaded
  ramp response (#677).
- `tools/oracle/psp-matrix` records terminal currents, conductances and
  capacitances at 480 PSP operating points. `tools/oracle/psp-device`
  compares the generated block with those measurements (#576).
- The pinned gf180mcu 3.3 V and 6 V standard devices (`nfet_03v3`, `pfet_03v3`,
  `nfet_06v0`, `pfet_06v0` and `nfet_06v0_nvt`) are compared with ngspice at a
  forward body bias of 0.5 V, junction currents included, at the corners and
  temperatures of their decks. The instances of the cards' own decks, and the
  6 V and native devices, had no forward body bias before (#120).
- The 16 V instance of the sky130 `nfet_g5v0d16v0` decks at the `ff` and `sf`
  corners and at -40 °C, where the lifted body's junction carries up to
  18.6 mA, is compared with ngspice; it was left out before (#120).
- The BSIM4 DC core reports the source and drain junction currents and
  conductances (`ibs`, `ibd`, `gbs`, `gbd`) for `diomod` 0, 1 and 2,
  including trap-assisted tunnelling, and solves them with the terminal
  resistances and the substrate network. Forward-biased and breakdown
  points that were refused are now evaluated and checked against ngspice
  (#577).
- The pinned gf180mcu 10 V asymmetric devices are compared with ngspice in
  reverse operation down to a drain bias of -10 V, where the drain junction
  conducts behind the wrapper's resistors. The comparison stopped at -0.5 V
  before (#120).
- The BSIM4 substrate-resistance networks, classic and scalable, are compared
  with ngspice while the body junctions conduct, at a forward body bias and in
  reverse operation of 0.5 V, at 27, 125 and -40 °C. The synthetic decks
  stopped at 0.35 V and held no junction current (#120).
- Sixteen cold and hot sky130 decks that had reduced a forward body or reversed
  drain bias to 0.35 V are compared with ngspice at 0.5 V, junction currents and
  conductances included, and the 16 V n-channel FET is compared at a drain bias
  of 15 V at the `ff` and `sf` corners and at -40 °C (#120).
- Every bin of the seven binned sky130 devices is compared with ngspice at
  a forward body bias of 0.5 V, with the junction currents and conductances,
  at five corners and at -40 and 125 °C. The comparison stopped at 0.35 V
  before (#120).
- The pinned gf180mcu 5 V and `_dss` FETs are compared with ngspice at a
  forward body bias of 0.5 V, junction currents included, across five
  corners and three temperatures. The comparison stopped at 0.3 V before
  (#120).
- Verilog-A branches with a contributed voltage, `V(a, b) <+ x`, and reads
  of the current through such a branch, a short included. The generated
  block states the currents the circuit solves for (`Block::flows`). This is
  what the SG13G2 varactor and resistor models needed (#563).
- A Verilog-A variable that accumulates from one evaluation to the next,
  but whose retained value nothing observes, now lowers. BSIM-CMG 107.0.0
  no longer gives any diagnostic from the front end (#567).
- Verilog-A variables assigned and read under related conditions now lower.
  This covers cases over a declared integer parameter's range and reads
  guarded by complementary comparisons. Reads that can see a value from
  an earlier evaluation still produce a diagnostic (#566).
- Verilog-A parameter defaults may read `$simparam`, resolved when the model
  is bound, as the R3_CMC resistor model needs (#564).
- Verilog-A user-defined analog functions with `input` arguments, which
  compact models such as BSIM-CMG call throughout (#548).
- The Verilog-A front end reads and lowers `case` statements, with the
  values, derivatives and refusals of the equivalent `if` chain. BSIM-CMG
  uses them to select on `GEOMOD` (#547).
- `TransientAnalysis::with_blocks` integrates nonlinear device currents and
  charges alongside linear elements, starting from the time-zero operating
  point or caller-supplied initial conditions (#546).
- The `capsaicin` crate and the Cargo workspace it sits in (#2).
- `capsaicin-diff`, which reads ngspice's raw files and compares waveforms
  against tolerances; the tests against ngspice are made with it (#41).
- `capsaicin-profile`, which runs a deck under the pinned ngspice oracle and
  reports where the wall time went (#58).
- The pinned ngspice oracle under `tools/oracle`, built from its pin file: the
  same build in CI and on every machine (#43).
- CI on every pull request: `cargo fmt`, `cargo clippy` and `cargo test` on
  x86-64 and arm64 (#34).
- The licence gate on every pull request: the cargo-deny allowlist, the
  copyleft-notice scan and the generated third-party licence list (#40).
- The spec route for learning from copyleft sources, with the CI gate that
  keeps its pull requests inside `docs/specs/` (#29, #32).
- The project rules in `AGENTS.md`, held equal to the copy in `CLAUDE.md` by a
  CI check (#45).
- The architecture note, the benchmark rules and the sources register (#33),
  the sweep job model (#37), the Verilog-A route study (#35) and the OSDI
  interface's licence status (#38).
- A release workflow: a version tag runs every CI gate and the licence gate
  before `cargo publish`, which waits on the `release` environment (#85).
- `tools/oracle/psp-device`, which generates the PSP block from the pinned
  PSP source with `capsaicin-verilog-a`, outside the repository, compiles it
  and holds it to the oracle's deck and to itself in CI. The `emit` example
  takes `--repository`, `--revision` and `--command` for a model whose source
  is pinned outside the repository, and writes a header that names where the
  block comes from and carries the source's notices, with `--notice` for a
  statement that stands outside the files it reads (#526).

### Changed

- A generated Verilog-A block no longer carries the circuit's `gmin` across its
  branches in an operating point, AC or transient solution, as the oracle adds
  none to a compiled model. It is still raised across them during gmin
  stepping. An operating point with a floating capacitive node reports a
  singular circuit. Transient startup can initialize the node from its
  charge balance. `Block` has a new method, `gmin_only_while_stepping`, false
  by default (#594).

### Removed

- The Verilog-A model API dropped its name lookup for instance multiplier
  aliases. Callers can check the names in `Model::mfactor_aliases` (#664).

### Fixed

- `capsaicin-netlist` resolves a subcircuit call as ngspice 47 does when its
  explicit values, formal defaults and body `.param` cards share names. An
  explicit value now wins over a body assignment, and an explicit expression
  can read the callee's parameters. A default or body assignment that reads
  `temper` is evaluated last and wins even over an explicit value. Such decks
  expanded to other values before (#712).
- Nested subcircuits in `capsaicin-netlist` now find parameters in the
  nearest enclosing instance that defines them. Previously expansion
  could use a global value or report an undefined parameter (#709).
- Verilog-A `pow(0, 0)` returns 1, with zero slope for a fixed exponent.
  Generated BSIM-CMG blocks now solve the pinned ASAP7 TT RVT cards at zero
  drain-source bias (#691).
- `AcAnalysis::refined` adds one step of iterative refinement to each AC
  solve, off by default. With the non-quasi-static PSP model, small parts of a
  solution, such as the real part of a gate admittance, lose digits without
  it (#662).
- `tools/oracle/test-osdi.sh --record` preserves the expected files if the
  oracle returns incomplete, duplicate or nonfinite samples (#583).
- The block of a large Verilog-A module, such as PSP's, builds with debug
  information and optimized: the emitter writes a long `evaluate` and
  `evaluate_charge` as several methods, where rustc overflowed its stack or
  ran out of memory on one (#550).
- The licence gate runs on pull requests and on pushes to `main` only, so a
  branch with a pull request no longer runs it twice (#57).
- The OSDI licence page no longer fails the copyleft-notice scan: it records
  another project's licence, as a register entry does (#49).
- The sources register names the licence read from each source's own licence
  file at a pinned revision, in place of a group licence (#53).
- A block with a very large conductance, such as the node that carries the
  long charge delay of the SG13G2 MOS varactor, no longer fails a transient
  with `NonConvergence` when only the rounding of a voltage moves its
  current. The ascending varactor ramp now runs (#592).
