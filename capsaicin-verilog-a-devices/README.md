# capsaicin-verilog-a-devices

The device blocks that [`capsaicin-verilog-a`](../capsaicin-verilog-a)
generates from Verilog-A, and the support they call. Each device is Rust
that implements `capsaicin::newton::Block`: a block of instances, one lane
per instance, evaluated in one call by the Newton iteration of
[capsaicin](https://github.com/2AMLogic/capsaicin).

The devices here are the compiler's smoke-test models, a resistor, a
capacitor, a diode, a selector that exercises `case`, and five that
contribute a voltage or read the current of such a branch, written ahead of time from the fixtures under
`capsaicin-verilog-a/tests/fixtures/smoke/` and committed. They are tests of
the compiler, not supported device models. The header of each generated
file records the command that writes it; `tests/generated.rs` regenerates
the files and fails on a difference; `tests/agreement.rs` and
`tests/charge.rs` hold each block to the compiler's own evaluation of its
graph, in its currents and conductances and in its charges and
capacitances; `tests/transient.rs` runs the capacitor over prescribed
waveforms through `capsaicin::transient::ChargeHistory`; `tests/oracle.rs`
and `tests/transient_oracle.rs` run decks built on the blocks against the
pinned ngspice, in the operating point and in time. `tests/potential.rs`
runs the voltage-contributing devices in circuits, against ngspice with the
OpenVAF build of the same source in the operating point and in time, and
against closed forms in AC.

`tools/oracle/psp-device` copies the comparisons in `tests/psp_block/`
beside the block it generates from the pinned PSP source, then compiles and
runs them outside the repository.
`tools/oracle/mom-device` does the same with `tests/mom_block/compare.rs`,
beside the two MoM capacitor blocks.

`docs/verilog-a.md` in the repository describes the emitted interface and
its conventions.
