# capsaicin-profile

Runs one SPICE deck under the ngspice oracle with its accounting enabled and
prints, as JSON, where the wall time went: netlist and model-library
parsing, circuit setup, device model evaluation (matrix load), matrix
factorization and solve, output, plus iteration and timepoint counts.

```
cargo run -p capsaicin-profile -- path/to/deck.sp
```

The method, what each number means, how it was validated and where it stops
being reliable are in [`docs/profile.md`](../docs/profile.md).
