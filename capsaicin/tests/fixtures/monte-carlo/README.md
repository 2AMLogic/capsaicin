# Monte Carlo oracle decks

The ngspice side of the Monte Carlo acceptance test in
[`docs/monte-carlo.md`](../../../../docs/monte-carlo.md), section 4. Each deck
runs one circuit `N` times with `reset` from a fixed seed and prints one
`SAMPLE` line per run holding the figure of merit of that run.

| Deck | Circuit | Statistical configuration | Figure of merit |
|---|---|---|---|
| `distribution-functions.cir` | four 10 kOhm resistors under 1 V | `agauss`, `aunif`, `gauss`, `unif`, each 10 % | the four currents |
| `gf180mcu-process.cir` | `nfet_03v3`, W = 10 µm, L = 0.5 µm, Vgs = 1.2 V, Vds = 1.8 V | section `statistical`, `sw_stat_global=1` | drain current |
| `gf180mcu-mismatch.cir` | the same device and bias | section `typical`, `sw_stat_mismatch=1` | drain current |
| `sky130-mismatch.cir` | `sky130_fd_pr__nfet_01v8`, W = 0.9 µm, L = 0.15 µm, Vgs = 1.0 V, Vds = 0.1 V | section `tt_mm` | drain current |
| `sky130-process.cir` | `sky130_fd_pr__nfet_01v8`, W = 1 µm, L = 1 µm, Vgs = 0.8 V, Vds = 0.1 V | section `mc` | drain current |

All run at 27 °C. The sky130 devices sit strictly inside one model card
each, because the `mc` cards exist only at the characterisation
geometries and W = 1 µm lies on the edge of two `tt` cards.

## Running

```sh
N=10000 GF180_MODELS=/path/to/models/ngspice capsaicin/tests/fixtures/monte-carlo/run.sh gf180mcu-process out/
N=10000 SKY130_A=/path/to/sky130A capsaicin/tests/fixtures/monte-carlo/run.sh sky130-mismatch out/
```

`run.sh` renders the `@N@`, `@GF180_MODELS@` and `@SKY130_A@` placeholders,
runs `ngspice -b -n` in the output directory and writes `samples.txt`
there next to the rendered `deck.cir` and ngspice's log. `NGSPICE` selects
the binary. Seed 1 is fixed in the decks, so a rerun with the same ngspice
reproduces the same samples.

## Reading the samples

Each line is `SAMPLE` followed by one number per figure of merit, in deck
order. ngspice reports the current through an independent voltage source
as negative when it leaves its positive terminal, so compare current
magnitudes with capsaicin, or make capsaicin use the same convention.
Compare the two samples of a figure of merit with
`capsaicin::monte_carlo::acceptance::compare`; never line by line.

The reference values measured with ngspice-47 are in
`docs/monte-carlo.md`, section 4.4, with what a run costs: the sky130
decks re-parse the library for every sample and belong on the batch
fleet.
