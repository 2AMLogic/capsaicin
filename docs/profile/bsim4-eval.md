# Where the time of a BSIM4 evaluation goes

The profile that [`CONTRIBUTING.md`](../../CONTRIBUTING.md) and
[`benchmarks.md`](../benchmarks.md#measure-before-optimizing) require before
SIMD work on the block evaluator of #122. It times capsaicin against itself:
ngspice is not run here, and nothing below compares the two simulators.

## Conditions

| Field | Value |
|---|---|
| Circuit | No deck: one MOSFET per block, at the typical corner and 27 °C. gf180mcu `nfet_03v3`, W = 10 µm, L = 1 µm (`rbodymod = 0`); sky130 `sky130_fd_pr__nfet_01v8`, W = 1 µm, L = 0.15 µm (`rbodymod = 1`). Cards from the trees `corpus/manifest.toml` pins. 64 biases, `f = i/64`: `Vds = Vdd f`, `Vgs = Vdd (1 - 0.7 f)`, `Vbs = -0.3 f`, with `Vdd` 3.3 V and 1.8 V |
| Hardware | Intel Xeon Platinum 8488C, 16 logical CPUs (8 cores), 32 GB, x86_64 Linux 7.0.0-1021-aws, a KVM guest. No clock setting fixed. The host was shared: load average 11 to 12 during the run |
| Threads | 1 |
| Versions | capsaicin `5bcbb6af`; rustc 1.101.0, the `release` profile, no target features beyond the x86-64 baseline. No reference is timed |
| Command | below |
| What is timed | One call of the stage, on a card already read and resolved. Loading the library is outside |
| Repetitions | 9 rounds of at least 100 ms; median, minimum and maximum time per call |
| Date | 2026-12-31 |

```sh
cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
eval "$(cargo run -q -p capsaicin-corpus -- env)"
cargo test --release -p capsaicin --lib bsim4::block::profile -- --ignored --nocapture
```

## Stages

Nanoseconds per call. "Cores" and "diodes" count the evaluations of the
channel equations and of a junction diode's current that one call makes.

### gf180mcu `nfet_03v3`

| Stage | Median | Min | Max | Cores | Diodes |
|---|---|---|---|---|---|
| Card scaling and checks (`for_current`) | 670 | 539 | 964 | 0 | 0 |
| Effective dimensions and doping terms (`size`) | 159 | 148 | 172 | 0 | 0 |
| Junction diode setup (both diodes) | 333 | 324 | 343 | 0 | 0 |
| One junction current | 13 | 13 | 14 | 0 | 1 |
| Intrinsic biases | 12 | 12 | 13 | 0 | 0 |
| One channel core, setup cached | 407 | 397 | 427 | 1 | 0 |
| `Dc::evaluate` | 7358 | 7077 | 8415 | 10 | 2 |
| `Block::evaluate`, one lane | 4472 | 4381 | 5077 | 10 | 2 |

### sky130 `nfet_01v8`

| Stage | Median | Min | Max | Cores | Diodes |
|---|---|---|---|---|---|
| Card scaling and checks (`for_current`) | 595 | 531 | 691 | 0 | 0 |
| Effective dimensions and doping terms (`size`) | 163 | 159 | 167 | 0 | 0 |
| Junction diode setup (both diodes) | 337 | 318 | 344 | 0 | 0 |
| One junction current | 13 | 12 | 14 | 0 | 1 |
| Intrinsic biases (the substrate-network solve) | 6031 | 5717 | 6331 | 3.23 | 170.75 |
| One channel core, setup cached | 416 | 398 | 436 | 1 | 0 |
| `Dc::evaluate` | 14636 | 14087 | 16521 | 13.23 | 172.75 |
| `Block::evaluate`, one lane | 10202 | 9737 | 11061 | 13.23 | 172.75 |

## What it says

- **Setup was repeated on every call.** `Dc::evaluate` scales and checks the
  card, then derives the effective dimensions again inside each channel core.
  The block does this once per instance. On these two devices its median is
  4472 ns against 7358 ns, and 10202 ns against 14636 ns, under the
  conditions above. This changes no arithmetic: the results are the same
  bits.
- **The channel core is the largest cost, because it runs ten times.**
  One run gives the current; `gm` and `gmb` take four more each, as central
  differences at two step widths; `gds` takes one with a derivative. Ten
  cores at the single-core median are 4.1 µs of the 4.5 µs of the gf180mcu
  lane.
- **A substrate network is the larger part where a card sets one.** On the
  sky130 card the solve is 6.0 of the lane's 10.2 µs. The intrinsic body is
  found by iteration: 3.23 channel cores and,
  in the two junction nodes of the network, about 170 junction currents per
  call. Of the lane's 10.2 µs, 13.23 cores at the single-core median are
  about 5.5 µs and 171 junction currents about 2.2 µs. The rest is not
  attributed by this profile.

## What it means for SIMD

The time is in the channel core and, with a substrate network, in the
junction-node iteration. Both are branch-heavy scalar code:

- The core branches on card selectors and on bias, and returns refusals from
  the middle. In lanes, each branch on a bias becomes a selection and each
  refusal a mask, and instances with different cards or sizes need their
  parameters in struct-of-arrays form, not the one `Params` per lane the
  block holds now.
- The junction-node iteration stops after a different number of steps in each
  lane.
- Both call `exp`, `ln` and `pow`. Bit equality with the scalar path needs one
  implementation of each at every width ([`sweeps.md`](../sweeps.md#5-threading-model)),
  so these run lane by lane until the project has its own vector forms. How
  much of the core's time they take is not measured here.

Two changes would cut the work before any of it is vectorized. Neither is
measured, and each needs its own comparison with the oracle:

- Take `gm` and `gmb` from the derivative the core already carries for `gds`,
  in place of eight central-difference cores.
- Give the junction-node iteration a better starting point, so that it takes
  fewer junction currents.
