# capsaicin-profile

Runs one SPICE deck under the ngspice oracle with its accounting enabled and
prints, as JSON, where the wall time went: netlist and model-library
parsing, circuit setup, device model evaluation (matrix load), matrix
factorization and solve, output, plus iteration and timepoint counts.

```
cargo run -p capsaicin-profile -- path/to/deck.sp
```

`corpus` runs every deck of [`corpus/manifest.toml`](../corpus/README.md)
several times under the pinned oracle, with the PDK libraries the corpus
tool materializes, and writes one file of reports per deck and a
`summary.json` under `--output` (default `docs/profile/corpus`); `summarize`
derives that summary and the tables of the profile document again from the
files, without the oracle. `--output` must not already hold reports from an
earlier run (`--replace` removes them first), so that two selections are never
pooled into one summary.

```
cargo run -p capsaicin-corpus -- fetch
cargo run --release -p capsaicin-profile -- corpus --runs 5 --output docs/profile/corpus
cargo run --release -p capsaicin-profile -- summarize docs/profile/corpus
```

The method, what each number means, how the split was checked, where it
stops being reliable, and the corpus-wide profile itself are in
[`docs/profile.md`](../docs/profile.md).
