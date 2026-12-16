# Fuzz targets

Run under nightly with cargo-fuzz, bounded in time:

```sh
cargo +nightly fuzz run lexer      -- -max_total_time=60
cargo +nightly fuzz run parser     -- -max_total_time=60
cargo +nightly fuzz run expression -- -max_total_time=60
```

Each target calls the invariant checks in
`capsaicin-netlist/src/fuzz_check.rs`; the same checks run on stable in
`capsaicin-netlist/tests/fuzz_smoke.rs`, so a finding reproduces without
cargo-fuzz. The checks resolve `.include` and `.lib` against a fixed
in-memory tree, never the file system, so it also reproduces on any
machine.
