# capsaicin-device-oracle

The single-device oracle harness: for a PDK device, a geometry, a corner
and a temperature, it drives the pinned ngspice to produce a reference
table of terminal currents, conductances and capacitances over a bias
grid, validates the table against its own consistency rules and caches it
outside the tree. `capsaicin-device-oracle compare` applies the metric and
tolerances a model implementation must meet.

The definitions, the extraction method, the consistency rules and the
tolerances are in [`docs/models.md`](../docs/models.md).

```sh
cargo run -p capsaicin-device-oracle -- generate --pdk sky130 --device sky130_fd_pr__nfet_01v8
cargo run -p capsaicin-device-oracle -- compare reference.csv candidate.csv
```

ngspice is found through `--ngspice`, `CAPSAICIN_NGSPICE`, the repository's
`tools/oracle/ngspice` or `PATH`, and identified where `capsaicin-bench` and
`capsaicin-profile` identify it ([`tools/oracle/README.md`](../tools/oracle/README.md)):
a path that is the repository's wrapper is asked for the binary it provides,
and that binary is run, with a banner that must report the wrapper's release.
The PDKs must be installed by `2AMLogic/pdks` (`bootstrap.sh`), found through
`--pdk-root`, `CAPSAICIN_PDK_ROOT`, `PDK_ROOT` or `~/pdks`. No PDK file is
vendored.

The tests in `tests/oracle.rs` need both and run when
`CAPSAICIN_ORACLE_IT=1`; otherwise they are skipped. `tests/ngspice.rs` runs
the lookup and the identification on stand-ins for the binary and the
wrapper, and needs neither.
