# capsaicin-criterion

The criterion harness behind [`docs/benchmarks.md`](../docs/benchmarks.md).
A benchmark that runs through it prints the record the protocol requires of a
published number before criterion prints a number, and the median, minimum
and maximum of each benchmark's samples after it.

```sh
cargo bench -p capsaicin-criterion --bench placeholder
```

The placeholder is a dot product of two fixed vectors, there to run the
harness while there is no simulator to measure. How to read its record, how
CI runs it and how a new benchmark joins it are in
[`docs/benchmarks.md`](../docs/benchmarks.md#the-harness).
