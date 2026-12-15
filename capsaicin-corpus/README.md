# capsaicin-corpus

The tool behind the deck corpus in [`corpus/`](../corpus/README.md): it
validates `corpus/manifest.toml` and the pins and policy the manifest
declares, materializes the PDK sources at their pinned commits into a
directory outside the tree and verifies them again offline, runs decks under
the ngspice oracle with the environment each PDK needs, and recounts a deck's
devices and nodes from the oracle's expanded listing.

```
cargo run -p capsaicin-corpus -- validate
cargo run -p capsaicin-corpus -- fetch
cargo run -p capsaicin-corpus -- run --ci
cargo run -p capsaicin-corpus -- size --check --only sky130-inverter-vtc-dc
cargo run -p capsaicin-corpus -- list
```

The manifest's fields, the pinning rules, the size and runtime classes, how
to add a deck and what each PDK covers are in [`corpus/README.md`](../corpus/README.md).
