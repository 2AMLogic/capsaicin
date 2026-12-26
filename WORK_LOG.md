# Work Log

Chronological record of completed work in this repository, maintained by the Guide role.

Entries are grouped by date, newest first. Each entry references the merged PR or closed issue.

<!-- Maintained automatically by the Guide triage agent. Manual edits are fine but may be overwritten. -->

## Archives

## Entries

### 2026-12-26

- **PR #472**: chore(loom): resync installed Loom to v0.20.187
- **Issue #470** (closed): Remove eight write-only fields from Newton test blocks
- **PR #471**: refactor(tests): drop write-only fields from the Newton device blocks
- **Issue #460** (closed): Share the /proc hardware parsers between capsaicin-criterion and capsaicin-profile
- **PR #469**: refactor(profile, criterion): share the /proc hardware parsers
- **Issue #465** (closed): Remove the unused junction_step test helper and share the duplicated scaled-stamp helper
- **PR #468**: refactor(tests): drop dead junction_step helper, share the scaled-stamp reference
- **PR #464**: feat(bsim4): handle oxide defaults, DIBL and negative resistance
- **Issue #435** (closed): Add transient analysis of linear circuits: trapezoidal and Gear-2 with error-controlled steps and breakpoints
- **PR #461**: feat(transient): integrate linear circuits with trapezoidal and Gear-2 steps
- **PR #463**: feat(bsim4): match ngspice on 4.6 mobility and stress
- **PR #462**: chore(loom): resync installed Loom to v0.20.186
- **Issue #458** (closed): Use one ngspice lookup in model-card tests to avoid duplicate skip diagnostics
- **PR #459**: refactor(modelcard tests): use one ngspice lookup for the oracle skip reason

### 2026-12-25

- **PR #455**: chore(loom): resync installed Loom to v0.20.184
- **Issue #453** (closed): Read the oracle wrapper's --version in capsaicin-criterion through device-oracle's parser
- **PR #454**: refactor(criterion): read the oracle wrapper's --version through device-oracle's parser
- **Issue #80** (closed): [Epic #3] Benchmark harness (criterion) wired to docs/benchmarks.md
- **PR #86**: feat: add the criterion benchmark harness and its CI run
- **PR #450**: feat(ac): AC analysis with a complex-valued sparse LU on the shared pattern
- **Issue #436** (closed): Add AC analysis with a complex-valued sparse LU on the shared pattern
- **PR #447**: test(modelcard): compare overflow.sp and name the decks left out
- **Issue #252** (closed): test(modelcard): overflow.sp is outside the cross-crate expression comparison, and docs/modelcard.md understates it
- **PR #446**: docs(netlist-subset): ngspice refuses 2^--(2), matching the parser
- **PR #444**: refactor(modelcard): move the ngspice show/showmod table parser out of the public API
- **Issue #247** (closed): docs(netlist-subset): ngspice refuses 2^--(2) consistently, not inconsistently
- **Issue #416** (closed): Move the ngspice show/showmod table parser out of capsaicin-modelcard's public API
- **PR #422**: build(solver): make the faer comparison solver an off-by-default cargo feature
- **PR #442**: feat(bsim4): hold a negative a2 on an unchecked card to the oracle
- **PR #441**: refactor(netlist): move the fuzz harness out of the public API
- **PR #440**: refactor(modelcard tests): move the helpers the oracle tests repeat into tests/common
- **PR #160**: refactor: merge the two SPICE expression evaluators into one
- **Issue #412** (closed): Make the faer comparison solver an optional feature so capsaicin's default build drops faier and dyn-stack
- **Issue #407** (closed): Replace capsaicin-wasm's hand-written JSON codec with serde_json
- **Issue #438** (closed): Move the netlist fuzz harness (fuzz_check) out of capsaicin-netlist's public API
- **Issue #433** (closed): refactor(modelcard tests): move the helpers the oracle tests repeat into tests/common
- **Issue #126** (closed): Merge the two SPICE expression evaluators in capsaicin-netlist and capsaicin-modelcard
- **PR #432**: feat(bsim4): hold the temperature models of tempmod 2 and 3 to the oracle

### 2026-12-24

- **PR #431**: refactor(corpus): hash through capsaicin-device-oracle and drop the second hex encoder
- **PR #429**: refactor(netlist, diff): remove two uncalled public functions
- **PR #427**: refactor(solver): make the dense reference LU a test-only module
- **PR #424**: fix(corpus): remove the inductor from n1 to itself in lc-ladder-ac
- **Issue #430** (closed): refactor(corpus): hash through capsaicin-device-oracle and drop the second hex encoder
- **Issue #428** (closed): Remove two uncalled public functions: printer::write_statements and Data::n_variables
- **Issue #425** (closed): Make capsaicin's solver::dense reference LU a test-only module
- **Issue #420** (closed): lc-ladder-ac has an inductor from a node to itself, which MNA cannot factor
- **PR #423**: Read the .save card in the netlist parser
- **PR #418**: feat(solver): read corpus decks in the benchmark and re-measure the solver comparison
- **Issue #419** (closed): Read the .save card in the netlist parser
- **Issue #15** (closed): [Epic #12] Sparse LU: measured choice, reusable symbolic phase and a batched interface
- **PR #417**: fix(solver): reject mismatched batch lengths and out-of-range triplets
- **PR #415**: test: pin refactor_block's pivot-growth span, and correct the Gilbert citation
- **PR #413**: fix(modelcard): keep temper the circuit temperature under a parameter of that name
- **Issue #83** (closed): solver: solve_batch truncates silently and from_triplets skips validation
- **Issue #104** (closed): test: pin refactor_block's pivot-growth span, and correct the Gilbert citation
- **Issue #411** (closed): model-card reader: a parameter named temper replaces the circuit temperature, unlike ngspice
- **PR #410**: feat(bsim4): hold the litl fix of 4.6.3 on a 4.6 card
- **PR #82**: feat: add the solver trait with in-house and faer sparse LU
- **PR #409**: feat(bsim4): hold a card that omits k1, k2 or vth0
- **PR #408**: feat(bsim4): hold a negative internal source/drain resistance on an unchecked card
- **PR #406**: fix(bsim4): read binunit, tempmod, diomod, geomod, permod and rbodymod as the oracle does
- **PR #405**: feat(bsim4): hold the ud term of mobmod = 3 at tnom
- **Issue #394** (closed): BSIM4: binunit, tempmod, diomod, geomod, permod and rbodymod drop a card fraction that ngspice rounds (and reset out-of-range values)
- **PR #403**: feat(bsim4): hold the high-k mobility of mobmod = 3 at ud = 0
- **PR #402**: chore(loom): resync installed Loom to v0.20.176
- **PR #401**: refactor: move the Verilog-A route-study harness out of the library
- **PR #399**: docs(bsim4): record the oracle's high-k mobility model probes
- **PR #390**: feat(bsim4): hold selector resets and negative external resistance
- **Issue #400** (closed): Move the Verilog-A route-study harness out of the capsaicin library API

### 2026-12-22

- **PR #397**: fix(netlist): preserve grouped left operands when printing binary chains
- **PR #396**: refactor: remove unused BSIM4 SI constants and RdsMod
- **PR #393**: test(bsim4): name each seven-deck pinned family once by its stem
- **PR #392**: refactor(bsim4): write the tempmod temperature law once
- **Issue #272** (closed): Netlist expression round trip exceeds the nesting limit on a long binary-operator chain
- **Issue #395** (closed): Remove the unused SI constants and the unused RdsMod enum from the BSIM4 DC core
- **Issue #386** (closed): List each complete seven-variant BSIM4 deck family once
- **Issue #388** (closed): Write the BSIM4 tempmod temperature law once for resistance, mobility and velocity
- **PR #383**: feat(bsim4): hold velocity overshoot (lambda) to the oracle
- **PR #389**: docs: state the micrometre width unit of BSIM4 series resistances
- **PR #385**: docs: give BSIM4 temperature units for both temperature models
- **PR #382**: test: share the refusal assertion across BSIM4 junction tests
- **PR #381**: docs: give BSIM4 uc1 units for each temperature model
- **PR #379**: docs: correct BSIM4 mobility coefficient units for mobmod 2
- **PR #375**: feat(bsim4): hold the universal mobility model of mobmod 2 to the oracle
- **Issue #387** (closed): Document the micrometre width convention for BSIM4 series-resistance card values
- **Issue #384** (closed): docs: BSIM4 ua1, ub1 and at units and the tempmod documentation do not match the two temperature models
- **Issue #378** (closed): Share the exact-refusal assertion across six BSIM4 junction tests
- **Issue #380** (closed): Document BSIM4 uc1 units for additive and multiplicative temperature scaling
- **Issue #377** (closed): Document exponent-dependent BSIM4 ua and uc units for mobmod 2
- **PR #374**: chore(loom): resync installed Loom to v0.20.165
- **PR #373**: refactor: share the BSIM4 mobility temperature law with the 4.6 guard
- **PR #372**: feat(bsim4): hold the external resistance of a 4.6 card to the oracle
- **PR #369**: feat: hold the BSIM4 body-bias limit to a vbm below the default
- **Issue #371** (closed): Share the BSIM4 mobility temperature adjustment with the 4.6 guard
- **PR #367**: chore(loom): resync installed Loom to v0.20.164
- **PR #325**: Bump Repo Skills 0.29.20 -> 0.29.29
- **PR #365**: fix: run the corpus workflow on device-oracle/** changes
- **Issue #363** (closed): corpus.yml does not filter on device-oracle/**, so a change there skips the workflow that runs capsaicin-corpus
- **PR #362**: test(modelcard): identify the oracle with the shared resolver
- **Issue #360** (closed): Modelcard oracle tests: replace the private ngspice lookup with the shared wrapper-aware resolver

### 2026-12-21

- **PR #361**: feat(bsim4): hold a negative dvt0 and the zero-dvt1 floor to the oracle
- **PR #357**: refactor(bsim4): derive the polarity defaults from the parameter table
- **PR #359**: feat(bsim4): hold the stress factor references to the oracle
- **Issue #354** (closed): Initialize BSIM4 polarity from the shared parameter defaults
- **PR #356**: feat(bsim4): hold the tempmod = 1 temperature model to the oracle
- **PR #352**: test(bsim4): hold the default grid at every corner and temperature
- **PR #355**: test(corpus): guard curl and shell spawns during fixture writes
- **PR #351**: test(bsim4): build the five bias-family deck names by the naming rule
- **PR #347**: docs: write the roadmap
- **PR #346**: test(bsim4): hold the width exponent wr of the source/drain resistance to the oracle
- **PR #345**: test: give each run_deck call a scratch directory of its own
- **Issue #353** (closed): test flake: capsaicin-corpus a_launcher_reports_the_release_of_its_banner fails on cargo test (ubuntu-24.04) with ETXTBSY
- **Issue #350** (closed): Express five required BSIM4 bias families with the existing deck naming rule
- **Issue #208** (closed): Replace BSIM4 deck name inventories with fixture pair checks
- **Issue #344** (closed): Parallel instance-name oracle probes can delete each other’s deck files
- **PR #343**: test(modelcard): hold every instance-name nesting to the oracle
- **PR #342**: fix(bsim4): take the 20 V devices to the full body bias
- **Issue #340** (closed): Re-measure the UNSTEADY instance-name shapes and reconcile the repeatability wording
- **PR #339**: fix(modelcard): name calls into local subcircuits as ngspice does
- **PR #338**: feat(bsim4): hold the catalogued devices on the default grid
- **PR #335**: feat(bsim4): hold the gf180mcu 5 V wrappers and _dss FETs
- **PR #333**: refactor: share the per-variant commands of the sweep benchmark decks
- **PR #332**: test: hold ngspice_model_name's spelling to the ngspice oracle
- **PR #327**: fix(bsim4): bracket the body solve and hold the reverse-iso device
- **PR #329**: fix(bsim4): gate the checked a2 limits on the confirmed geometry
- **Issue #336** (closed): Resolve the ngspice MOSFET instance name inside a locally defined subcircuit
- **Issue #330** (closed): Share per-variant control commands between the sweep benchmark runners
- **Issue #331** (closed): Hold ngspice_model_name's expanded name to the oracle, not only to its own distinctness
- **Issue #322** (closed): bsim4: the paramchk clamp of a2 is not gated on the checked geometry, as prwg now is
- **PR #324**: refactor(bsim4): reuse the prepared card and solved body bias
- **PR #323**: refactor(bsim4): reuse narrow current samples in conductance checks
- **PR #319**: feat(bsim4): hold the isolated 20 V devices and zero a checked prwg
- **PR #317**: docs(specs): specify the mixed-signal co-simulation contract
- **Issue #263** (closed): bsim4: hold that the core refuses the bins the _bins_fingers decks leave out
- **Issue #318** (closed): Reuse the prepared BSIM4 card when solving intrinsic biases
- **Issue #321** (closed): Share samples between the central and one-sided conductance checks
- **Issue #310** (closed): Spec: mixed-signal co-simulation bridge between capsaicin and iapyx
- **PR #315**: fix(corpus): resolve --manifest/--home from the invocation directory
- **PR #313**: fix(corpus): ask a plain oracle for its version only once
- **Issue #312** (closed): capsaicin-corpus run fails with relative --manifest or --home, and size fails with relative --home
- **Issue #309** (closed): Probe a plain corpus oracle only once for its version

### 2026-12-20

- **PR #311**: test(bsim4): carry the RF cells' junction areas in pinned decks
- **PR #304**: feat(bsim4): bound the junction current behind a terminal resistance
- **PR #139**: docs(sources): Xyce provenance for the six spec-route specs
- **PR #133**: docs(specs): Xyce DC operating-point continuation (spec route)
- **PR #308**: fix(corpus): validate a wrapper's binary against its declared release
- **PR #306**: refactor(bsim4): generate presence flags from one declaration
- **Issue #127** (closed): Spec: Xyce DC operating-point continuation (gmin, source and pseudo-transient stepping, arc length)
- **Issue #287** (closed): Unify capsaicin-corpus's ngspice lookup with the shared identification
- **Issue #305** (closed): Generate BSIM4 model-card presence flags from one declaration
- **PR #273**: fix(device-oracle): resolve the pinned wrapper to its binary
- **PR #303**: feat(bsim4): hold eight refused geometry terms to the oracle
- **PR #299**: feat(bsim4): hold the sky130 20 V n-channel devices to the oracle
- **Issue #269** (closed): Share the wrapper-aware oracle resolver with the device harness

### 2026-12-19

- **PR #302**: fix(netlist): stop at an include candidate that is a directory
- **Issue #288** (closed): capsaicin-netlist passes over an include candidate that is a directory; ngspice 47 stops at it
- **PR #292**: chore: drop unused direct libc dependency from capsaicin-bench
- **PR #174**: fix(modelcard): search for library references the way ngspice does
- **PR #298**: test(bsim4): drop the dead near-zero stress-factor guard references
- **PR #296**: test(bsim4): drop the stale wkvth0 refusal of a solved oracle probe
- **PR #290**: feat(bsim4): hold the stress shifts of k2 and eta0 to the oracle
- **PR #289**: test(bsim4): hold the parameter refusing each omitted two-finger bin
- **PR #286**: fix(modelcard): answer a resistor's v(a, b) by position, not name
- **Issue #176** (closed): IncludeSearch swallows a leading .. in the working-directory candidate; ngspice 47 looks in the parent
- **Issue #291** (closed): Drop the unused direct libc dependency from capsaicin-bench
- **Issue #171** (closed): capsaicin-modelcard resolves a relative library reference only against the carrying file
- **Issue #297** (closed): test(bsim4): drop the dead near-zero stress-factor guard references left by #120
- **Issue #293** (closed): main is red: fingers_core_guards_can_refuse_a_solved_oracle_probe asserts a wkvth0 guard #290 removed
- **Issue #267** (closed): modelcard: a resistor's v(a, b) is matched by name, so a cell that swaps the wrapper's drain and source port names inverts it
- **Issue #207** (closed): Reuse the netlist number parser in the BSIM4 oracle harness
- **Issue #248** (closed): [Epic #24] Phase 2: Pin a PSP and BSIM-CMG capable ngspice oracle
- **Issue #262** (closed): Make MNA slot assignment exhaustive over resolved elements
- **Issue #271** (closed): Share the allocation counter for the MNA and Newton integration tests
- **Issue #52** (closed): Two green pull requests can land a red main: the licence gate is not checked against the merge tree
- **PR #254**: refactor(tests): reuse the netlist number parser in the BSIM4 harness
- **PR #259**: feat: pin PSP and BSIM-CMG models for the ngspice oracle
- **PR #260**: test(bsim4): hold every pinned bin at a forward body bias, in reverse operation and at mid overdrive
- **PR #261**: test(bsim4): hold the pinned bins in three more regions and on fingers
- **PR #264**: refactor(mna): exhaustively match resolved elements for slots
- **PR #265**: fix(bsim4): refuse a negative drout and add the three fingers decks
- **PR #266**: feat(bsim4): hold the gf180mcu 10 V pair behind its drift resistors
- **PR #268**: feat(bsim4): hold the instance delvto, mulu0 and dtemp to the oracle
- **PR #270**: feat(bsim4): hold the scalable substrate-resistance network to the oracle
- **PR #274**: test: share one counting allocator between the no-allocation tests
- **PR #275**: feat(bsim4): hold the stress temperature coefficient tku0 to the oracle
- **PR #59**: chore: gate merges on the notice scan of the merge tree

### 2026-12-18

- **Issue #128** (closed): Spec: Xyce nonlinear solver (damping, line search, convergence tests, device limiting)
- **Issue #131** (closed): Spec: Xyce sweeps, sampling and sensitivities (.STEP, Monte Carlo, LHS, PCE, direct and adjoint)
- **Issue #140** (closed): The notice scan rejects the licence header that docs/specs/README.md requires, so no spec-route spec can merge
- **Issue #154** (closed): Reader forwards a call's m through a nested call where ngspice drops it
- **Issue #199** (closed): Reuse the corpus SHA-256 file reader in the profiler and benchmark
- **Issue #244** (closed): Share one markdown-table reader across the three docs tests
- **Issue #246** (closed): test: pin the shared docs-table grammar with cases of its own
- **Issue #256** (closed): ci flake: the "Install the PDKs" step fails on Reference tables from the pinned ngspice (retry-less pdks clone)
- **PR #134**: docs(specs): Xyce nonlinear solver (spec route)
- **PR #137**: docs(specs): Xyce sweeps, sampling and sensitivities (spec route)
- **PR #145**: fix: let the notice scan pass a specification's header Licence line
- **PR #200**: refactor: reuse the corpus SHA-256 file reader in the profiler
- **PR #240**: test(bsim4): hold the sky130 aF cells and lvt RF cores to the oracle
- **PR #241**: feat(modelcard): resolve every MOSFET of a call; hold back-to-back cells
- **PR #242**: test(bsim4): hold the sky130 cM cores and mcM04 cell to the oracle
- **PR #243**: fix(bsim4): judge a drain junction by njs and hold the lvt RF cells
- **PR #245**: test: move the docs tests' markdown-table reader into one module
- **PR #253**: test: hold the shared docs-table reader to its stated grammar
- **PR #255**: fix(modelcard): drop a call's m at a nested call without one
- **PR #258**: ci: retry the device-oracle pdks clone and checkout with backoff
- **PR #238**: docs(bsim4): record that every bin of the pfet_01v8 card is held
- **PR #236**: test(bsim4): hold each bin of the standard devices at two more biases
- **PR #235**: test(bsim4): hold every bin of the standard devices to the oracle
- **PR #234**: test(bsim4): hold the sky130 mvt and pass-gate wrappers to the oracle
- **PR #233**: test(bsim4): hold the sky130 native and ESD FETs to the oracle
- **PR #232**: refactor(bsim4): set the external resistances by the generated setter
- **PR #231**: feat(bsim4): add the pocket-implant DITS shift and pin nfet_06v0_nvt
- **PR #228**: refactor(mna): share the DC stamp groups between assembly and Newton
- **PR #223**: feat(bsim4): judge the body junctions at their network nodes
- **PR #225**: refactor(mna): carry the resolved mutual inductance through assembly
- **Issue #237** (closed): docs(bsim4): the pfet_01v8_hvt section still says its bins are not held
- **Issue #230** (closed): Use generated BSIM4 parameter setters for external resistances
- **Issue #227** (closed): Share DC linear stamp groups between assembly and Newton
- **Issue #229** (closed): Share the controlled-source stamp group with stamp_ac
- **Issue #224** (closed): Carry the resolved mutual inductance through MNA assembly
- **PR #222**: docs: pin the sky130 record to the corpus manifest revision
- **PR #219**: feat(bsim4): scale the series resistances by prt away from tnom
- **PR #218**: test(bsim4): hold pinned devices at five corners, three temperatures
- **Issue #220** (closed): docs: reconcile the two recorded sky130 pins (docs/bsim4.md against corpus/manifest.toml)

### 2026-12-17

- **PR #217**: feat(bsim4): model the substrate-resistance network
- **PR #216**: refactor(newton): group limiters alike in registration and iteration
- **PR #215**: test(bsim4): hold the sky130 p-channel and 5 V RF FETs to the oracle
- **PR #213**: refactor(mna): reuse the node and branch maps built during assembly
- **PR #212**: test(bsim4): pin the lvt and hvt 1.8 V devices, the 16 V pair and the RF FETs
- **PR #209**: feat(bsim4): model gate-dependent non-saturation
- **PR #206**: feat(bsim4): hold the swing factor below 0.5 to the oracle
- **PR #205**: feat(bsim4): hold the mobmod = 1 mobility to the oracle
- **PR #204**: feat(bsim4): hold the diffusion source/drain resistance to the oracle
- **PR #203**: refactor: share the corpus manifest and home resolvers
- **PR #201**: feat(bsim4): hold the external source/drain resistance to the oracle
- **PR #198**: feat(bsim4): hold the 4.6 cards to the oracle and the pinned gf180mcu pfet_06v0 card
- **PR #197**: feat(bsim4): hold the DITS output conductance to the oracle
- **PR #196**: refactor: share host metadata readers between benchmark and profiler
- **PR #189**: Bump Repo Skills 0.29.15 -> 0.29.20
- **PR #194**: test(bsim4): hold the pinned gf180mcu 3.3 V cards at more corners and the pfet_g5v0d10v5 card
- **PR #193**: feat(bsim4): hold fprout, tvoff and SCBE to the oracle, pin three cards
- **Issue #214** (closed): Share Newton limiter grouping between registration and iteration
- **Issue #210** (closed): Reuse the node and branch lookup maps built during MNA assembly
- **Issue #202** (closed): Share the corpus manifest and home resolvers between capsaicin-corpus and capsaicin-profile
- **Issue #195** (closed): Share host metadata readers between the sweep benchmark and corpus profiler

### 2026-12-16

- **PR #191**: feat(bsim4): add the rdswmin resistance term and more pinned decks
- **PR #190**: refactor: one ngspice oracle identification for bench and profile
- **PR #102**: fix: harden device-oracle axis limit, cache hit check and schema line
- **PR #187**: fix(bsim4): refuse degenerate card values by name
- **PR #188**: feat(bsim4): add the resistance body term and more pinned sky130 decks
- **PR #186**: ci: compare the pinned gf180mcu decks under the verified source
- **PR #185**: feat(bsim4): add the stress effect and hold the pinned sky130 nfet_01v8
- **PR #183**: chore(loom): resync installed Loom to v0.20.144
- **PR #181**: feat(bsim4): scale card parameters by the effective geometry and hold the pinned nfet_06v0
- **PR #180**: feat(bsim4): evaluate poly-gate depletion and the a2 coefficient
- **PR #179**: feat(bsim4): evaluate the p-channel drain current and conductances
- **PR #177**: feat(bsim4): add the drain current and conductances held to the oracle
- **PR #175**: fix(netlist): keep the case of a file name on .include and .lib cards
- **PR #172**: fix: read signs after operators and negative power bases as ngspice
- **PR #146**: test: resolve netlist fuzz includes against an in-memory tree
- **PR #169**: fix(netlist): print a prefixed exponent as the parser reads it
- **PR #168**: fix(netlist): search for include files the way ngspice does
- **Issue #184** (closed): Share one ngspice oracle-identification path across capsaicin-bench and capsaicin-profile
- **Issue #63** (closed): device-oracle: bound the bias-axis point count before allocating, and self-check a cache hit
- **Issue #178** (closed): bsim4: the DC current returns Ok(NaN) for degenerate card values the oracle refuses
- **Issue #182** (closed): CI never runs the committed pinned GF180MCU nfet_06v0 decks
- **Issue #173** (closed): capsaicin-netlist lowercases the file name on .include and .lib cards; ngspice 47 reads a path with capitals
- **Issue #166** (closed): Two power expressions disagree with ngspice-47 on operating-point voltage
- **Issue #114** (closed): capsaicin-netlist fuzz targets are not hermetic: check_parser and check_includes read the real file system
- **Issue #149** (closed): Netlist expression printer can exceed the parser nesting limit on round trip
- **Issue #167** (closed): capsaicin-netlist: a nested relative include resolves only against the including file; ngspice 47 also finds it beside the deck
- **PR #144**: feat: add the BSIM4 DC core, threshold voltage held to the oracle
- **PR #165**: fix(netlist): refuse a one-word .lib inside the section being read
- **Issue #163** (closed): capsaicin-netlist: a sectionless `.lib <file>` inside a library section silently closes the section; ngspice 47 refuses the card
- **Issue #8** (closed): Epic: Reference profile and differential-test harness
- **PR #162**: fix(netlist): refuse a .lib that names no section
- **PR #159**: test: trim only space and tab in the workflow pin guard
- **PR #156**: docs: review the roadmap against the measured profile
- **PR #155**: fix(modelcard): follow ngspice on nested subcircuit multipliers
- **PR #153**: fix(netlist): accept an .endl that names another section
- **PR #152**: test: let the workflow guard accept a commit-pinned checkout
- **PR #150**: fix: derive the netlist probe values from the pinned ngspice oracle
- **PR #143**: fix(modelcard): accept an .endl that names another section
- **PR #142**: fix(modelcard): report a draw bound as a subcircuit parameter
- **PR #141**: feat: limit a FET's bulk junctions together in the Newton iteration
- **PR #138**: docs(specs): Xyce features beyond the roadmap (spec route)
- **PR #136**: docs(specs): Xyce linear solver strategy (spec route)
- **PR #135**: docs(specs): Xyce transient integration (spec route)
- **PR #125**: feat: Newton iteration with device limiting, gmin and source stepping
- **Issue #158** (closed): check_pins trims Unicode white space, so a trailing nonbreaking space hides a drifted runner or checkout pin
- **Issue #157** (closed): capsaicin-netlist reads a sectionless `.lib <file>` as a whole-file include; ngspice 47 contributes nothing from it
- **Issue #151** (closed): notice-scan exempts no Licence line when a spec header has two, though code and docs say each
- **Issue #148** (closed): capsaicin-netlist: a mismatched `.endl <name>` is still an error, unlike ngspice and capsaicin-modelcard
- **Issue #147** (closed): Modelcard disagrees with ngspice on nested constant multipliers
- **Issue #132** (closed): Spec: Xyce features beyond the current roadmap (harmonic balance, multi-time PDE, parallel partitioning)
- **Issue #130** (closed): Spec: Xyce linear solver strategy (direct and iterative, reuse, ordering, large circuits)
- **Issue #129** (closed): Spec: Xyce transient integration (variable-order BDF and trapezoid, error control, breakpoints)
- **Issue #116** (closed): capsaicin-modelcard: a mismatched `.endl <name>` is an error, but ngspice accepts it
- **Issue #111** (closed): [Epic #8] Phase 2: Roadmap review against the measured profile
- **Issue #100** (closed): capsaicin-modelcard: `statistical` misses a draw bound as a subcircuit parameter
- **Issue #90** (closed): netlist.yml's oracle job checks the probe values against an apt ngspice, not the pinned tools/oracle build
- **Issue #88** (closed): Decide whether the workflow pin guard should accept (or require) a commit-SHA pin for actions/checkout, which it currently rejects

### 2026-12-15

- **PR #119**: feat: measure the oracle over the deck corpus and publish the profile
- **PR #118**: refactor(corpus): drop the duplicate deck_file resolver
- **PR #117**: chore: drop unused sha2 dependency from capsaicin-bench
- **PR #78**: feat: add capsaicin-modelcard, the PDK model-card and library reader
- **PR #51**: feat: add capsaicin-netlist netlist parser for the linear subset
- **Issue #115** (closed): Dedupe deck_file path resolution in capsaicin-corpus
- **Issue #113** (closed): Remove unused sha2 dependency from capsaicin-bench
- **Issue #110** (closed): [Epic #8] Phase 2: Publish the corpus-wide ngspice profile in docs/profile.md
- **Issue #18** (closed): [Epic #16] Model-card and library reader for sky130 and gf180mcu
- **Issue #13** (closed): [Epic #12] Netlist parser for the linear subset
- **PR #84**: feat: add the sweep benchmark protocol, reference runner and baseline
- **PR #106**: docs: attribute the reference tables to the pinned ngspice oracle
- **PR #109**: docs: sync README.md's document list and tool count with the tree
- **PR #65**: feat: add counter-based Monte Carlo sampling and oracle protocol
- **PR #107**: docs: link pdk-models.md from architecture.md's Related documents
- **PR #101**: test(corpus): name test temp dirs from a counter, not the clock
- **PR #99**: ci: take the device-oracle pdks commit from the oracle pin
- **PR #79**: feat: add MNA circuit assembly with a fixed sparse pattern
- **PR #46**: docs: survey SG13G2 and ASAP7 device models and Verilog-A features
- **PR #96**: docs: make architecture.md's crate and document lists match the tree
- **PR #93**: fix: add a merge_group trigger to the corpus workflow
- **PR #50**: feat: add the single-device oracle harness and reference-table metric
- **Issue #23** (closed): [Epic #20] Sweep benchmark protocol
- **Issue #103** (closed): docs: models.md names pdks' bootstrap.sh as the build the reference tables came from, but the job runs the pinned wrapper
- **Issue #98** (closed): docs: README.md's Documentation list and status paragraph have the same drift architecture.md just had
- **Issue #22** (closed): [Epic #20] Monte Carlo semantics in open PDKs and reproducible sampling
- **Issue #108** (closed): docs: architecture.md does not link pdk-models.md, so every_document_in_docs_is_a_related_document fails on main
- **Issue #105** (closed): main is red: docs/pdk-models.md is not linked from architecture.md's Related documents
- **Issue #97** (closed): test flake: capsaicin-corpus a_failing_listing_run_is_an_error_not_a_partial_count fails on cargo test (ubuntu-24.04)
- **Issue #71** (closed): device-oracle CI pins a second pdks commit, which can drift from tools/oracle/ngspice.lock
- **Issue #14** (closed): [Epic #12] Circuit representation and MNA assembly with a fixed pattern
- **Issue #25** (closed): [Epic #24] Which models the open PDKs need, and in what form they ship
- **Issue #95** (closed): docs: architecture.md 'What exists' and 'Planned' lists have drifted from the tree
- **Issue #91** (closed): main is red: corpus.yml gates pull requests without a merge_group trigger
- **Issue #19** (closed): [Epic #16] Single-device oracle harness
- **PR #77**: test: pin oracle.yml's trigger and cancellation contract
- **PR #74**: test: hold licence.yml to the same trigger as ci.yml
- **PR #75**: fix: read a block-sequence matrix in the workflow pin guard
- **PR #76**: feat: add the pinned deck corpus with its fetch, run and size tool
- **PR #48**: docs: record BSIM4 sources, licences and PDK selectors
- **PR #89**: ci: run every pull-request gate on merge groups too
- **PR #66**: fix: pin the runner and checkout in two workflows the guard rejects
- **PR #70**: docs: mirror widened licence-boundary rule into AGENTS.md
- **PR #72**: test: scope the oracle version-number gate to config, not docs
- **PR #87**: fix: land the three red-main fixes together
- **Issue #62** (closed): Pin oracle.yml's trigger and concurrency contract in a test
- **Issue #61** (closed): Pin licence.yml's trigger in a test, as ci_workflow.rs pins ci.yml's
- **Issue #60** (closed): The workflow pin guard does not read a block-sequence matrix
- **Issue #9** (closed): [Epic #8] Open deck corpus with a pinned manifest
- **Issue #17** (closed): [Epic #16] Sources and licence record for BSIM4
- **Issue #64** (closed): main is red: project-rules-gate.yml runs on ubuntu-latest and checks out @v4, which the workflow pin guard rejects
- **Issue #68** (closed): main is red: the oracle's "version number appears in no doc or config" gate contradicts docs/profile.md, docs/verilog-a.md and the CLAUDE.md measurement rule
- **Issue #69** (closed): Project rules gate fails on every pull request: AGENTS.md does not mirror the widened licence-boundary rule in CLAUDE.md
- **PR #53**: docs: resolve the per-source licences in the sources register
- **PR #35**: feat: add the Verilog-A route study and its measurement harness
- **PR #43**: feat: add the pinned ngspice oracle under tools/oracle
- **PR #58**: feat: add ngspice phase-timing harness capsaicin-profile
- **PR #45**: docs: mirror the repo rules into AGENTS.md with a CI drift check
- **PR #54**: chore: align workflow runner and checkout pins, drop homepage
- **PR #57**: fix: run the licence gate on pull requests and pushes to main only
- **PR #49**: fix: exempt the OSDI licence page from the copyleft notice scan
- **Issue #67** (closed): main is red: oracle.yml checks out with a SHA pin, which the workflow pin guard rejects
- **Issue #36** (closed): Resolve the per-source licence for the seven permissive projects in docs/sources.md
- **Issue #27** (closed): [Epic #24] Route study: load compiled models or compile Verilog-A to batched code
- **Issue #6** (closed): [Epic #3] Pinned ngspice oracle for CI and local runs
- **Issue #10** (closed): [Epic #8] ngspice phase-timing harness
- **Issue #31** (closed): AGENTS.md carries no licence boundary or project rules
- **Issue #39** (closed): Unify the two workflows' runner/checkout pins and settle the redundant_homepage warning
- **Issue #42** (closed): licence.yml runs every job twice per push: bare push: trigger plus pull_request
- **Issue #47** (closed): Licence gate red on main: the copyleft notice scan fails on docs/osdi.md
- **PR #41**: feat: add capsaicin-diff raw-file reader and waveform comparator
- **PR #38**: docs: record the OSDI interface's licence status and routes
- **PR #40**: chore: add the licence gate: cargo-deny, notice scan, licence list
- **PR #32**: chore: add CI gate keeping spec pull requests inside docs/specs
- **Issue #11** (closed): [Epic #8] Raw-file reader and waveform comparator (`capsaicin-diff`)
- **Issue #26** (closed): [Epic #24] The OSDI interface: licence status and a clean declaration route
- **Issue #5** (closed): [Epic #3] Licence gate: cargo-deny allowlist and a copyleft-notice scan
- **PR #34**: chore: add CI for fmt, clippy and tests on x86-64 and arm64
- **PR #37**: docs: add the sweep job model architecture note
- **PR #33**: docs: add architecture note, benchmark rules and sources register
- **PR #29**: Add the spec route for learning from copyleft sources
- **PR #2**: Add the Cargo workspace and the capsaicin crate skeleton
- **PR #1**: chore(loom): Install Loom 0.20.137
- **Issue #4** (closed): [Epic #3] CI workflow: fmt, clippy, tests on Linux x86-64 and arm64
- **Issue #21** (closed): [Epic #20] Architecture note: the sweep job model
- **Issue #7** (closed): [Epic #3] Docs skeleton: architecture, benchmarks protocol and the sources register
- **Issue #30** (closed): [Epic #3] CI gate: a pull request touching docs/specs/ touches nothing else
