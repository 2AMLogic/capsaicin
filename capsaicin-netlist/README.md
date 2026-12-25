# capsaicin-netlist

Netlist lexer, parser and parameter evaluator for the linear SPICE subset
of [capsaicin](https://github.com/2AMLogic/capsaicin): `R L C V I K E F G
H X`, the four source waveforms, `.subckt` with parameters, `.param`
expressions, `.include`/`.lib`, the `.op`/`.dc`/`.ac`/`.tran` cards and
the `.save` card.
It has no dependencies. Its parameter-expression evaluator is the
workspace's one: `capsaicin-modelcard` reads a library's expressions with
it.

```rust
use capsaicin_netlist::{Parser, expand};

let deck = Parser::new().parse_str(
    "Divider\n.param r={10k}\nV1 in 0 5\nX1 in out 0 half\nR2 out 0 {r}\n.subckt half a b 0\nR1 a b {r}\n.ends half\n.op\n",
)?;
let flat = expand(&deck)?;
assert_eq!(flat.elements.len(), 3);
assert_eq!(deck.to_string(), "Divider\n.param r={10000.0}\nv1 in 0 dc {5.0}\nx1 in out 0 half\nr2 out 0 {r}\n.subckt half a b 0\nr1 a b {r}\n.ends half\n.op\n");
# Ok::<(), capsaicin_netlist::Error>(())
```

Errors carry the file, line and column:

```
deck.sp:2:1: error[unsupported_element]: unsupported element 'm1': element type 'm' is outside the linear subset (r l c v i k e f g h x)
```

The subset, the ngspice behaviours it was measured against, and the
differences are documented in [`docs/netlist-subset.md`](../docs/netlist-subset.md).

Development: `cargo test -p capsaicin-netlist` runs the unit tests, the
round-trip corpus in `tests/decks`, the ngspice value probes in
`tests/probes` (expected values committed; set `CAPSAICIN_NGSPICE` to
`tools/oracle/ngspice`, the pinned oracle, to also re-derive them live) and
the fuzz smoke test. The libFuzzer targets in `fuzz/` run with
`cargo +nightly fuzz run <target>`.
