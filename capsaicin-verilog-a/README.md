# capsaicin-verilog-a

The source-aware lexer, macro preprocessor, parser, name resolution,
lowering, differentiation and Rust emitter of the Verilog-A front end of
[capsaicin](https://github.com/2AMLogic/capsaicin). It turns Verilog-A
source text into a stream of tokens that keep the file, line and column
they were written at, through `` `include ``, `` `define ``, `` `undef ``,
the `` `ifdef `` family and macro expansion; reads that stream into a
syntax tree for the subset the smoke-test models use, with modules, their
ports, branches, parameters and their aliases, analog blocks of
assignments, contributions, `if` statements and `while` loops,
user-defined analog functions with `input` arguments, and expressions
with their calls; and resolves the names of each module
against its natures, disciplines, nets, branches, parameters and
variables, and lowers its analog block to a typed expression graph whose
inputs include branch voltages, parameters, temperature, the instance
multiplier, override flags and simulation parameters. The quasi-static
PSP 103.8.2 parses, resolves and lowers: its `ddx` calls become symbolic
derivatives, its noise sources evaluate to zero outside noise analysis,
and its stress-scaling `while` loop lowers to a loop of the graph.
Every node of the tree and of the graph carries its first and last token, so a
construct that an include or a macro expansion split across files is still
located. It has no dependencies.

```rust
use capsaicin_verilog_a::{Config, MemProvider, Preprocessor};

let mut files = MemProvider::new();
files.add("discipline.h", "`ifndef D\n`else\n`define D\n`endif\n");
let stream = Preprocessor::new(
    Config::default().with_include_path("lib"),
    Box::new(files),
)
.preprocess_str(
    "top.va",
    "`include \"discipline.h\"\n`define TWICE(x) ((x) + (x))\nmodule top; parameter n = `TWICE(1.0); endmodule\n",
)?;
assert_eq!(stream.spelling(), "module top ; parameter n = ( ( 1.0 ) + ( 1.0 ) ) ; endmodule");
# Ok::<(), capsaicin_verilog_a::Diagnostics>(())
```

A token that macro expansion copied out of a definition still points into
that definition, and carries the invocations that brought it to the stream:

```rust
# use capsaicin_verilog_a::{Config, MemProvider, Preprocessor};
# let stream = Preprocessor::new(Config::default(), Box::new(MemProvider::new()))
#     .preprocess_str("t.va", "`define N 4\nparameter n = `N;\n")?;
let token = &stream.tokens()[3];
assert_eq!(stream.location(token).to_string(), "t.va:1:11");
let chain: Vec<String> = token
    .invocation_chain()
    .map(|invocation| format!("`{} at {}", invocation.name, stream.sources().location(invocation.site)))
    .collect();
assert_eq!(chain, ["`N at t.va:2:15"]);
# Ok::<(), capsaicin_verilog_a::Diagnostics>(())
```

Every problem is a diagnostic that names its file, line and column:

```rust
# use capsaicin_verilog_a::{Config, MemProvider, Preprocessor};
let diagnostics = Preprocessor::new(Config::default(), Box::new(MemProvider::new()))
    .preprocess_str("t.va", "`define PAIR(a, b) (a) + (b)\n`PAIR(1)\n")
    .unwrap_err();
assert_eq!(
    diagnostics.to_string(),
    "t.va:2:1: error[wrong_argument_count]: macro `PAIR takes 2 arguments, 1 given",
);
```

The parser reads the stream into a tree. A call to `V` or `I` is a call
whose callee and arguments the tree keeps in order; whether a callee is an
access function follows from the natures the disciplines bind, which the
lowering resolves:

```rust
# use capsaicin_verilog_a::{ast::*, Config, MemProvider, Parser, Preprocessor};
# fn main() -> Result<(), capsaicin_verilog_a::Diagnostics> {
# let mut preprocessor = Preprocessor::new(Config::default(), Box::new(MemProvider::new()));
let stream = preprocessor.preprocess_str(
    "c.va",
    "module c(p, n); inout p, n; electrical p, n; parameter real c = 1.0p;\n  analog I(p, n) <+ ddt(c * V(p, n));\nendmodule\n",
)?;
let tree = Parser::default().parse(stream)?;
let [Description::Module(module)] = tree.descriptions.as_slice() else {
    panic!("one module")
};
let ports: Vec<&str> = module.ports.iter().map(|port| port.name.text.as_str()).collect();
assert_eq!(ports, ["p", "n"]);
let [Item::Analog(analog)] = &module.items[3..] else {
    panic!("the analog block")
};
let StatementKind::Contribution { target, value } = &analog.body.kind else {
    panic!("a contribution")
};
assert_eq!(target.to_string(), "I(p, n)");
assert_eq!(value.to_string(), "ddt(c * V(p, n))");
assert_eq!(tree.position(&analog.site), "c.va:2:3");
# Ok(())
# }
```

Every other construct of the language is a diagnostic that says what was
found, and nothing the preprocessor produced is dropped without one:

```rust
# use capsaicin_verilog_a::{Config, MemProvider, Parser, Preprocessor};
# fn main() -> Result<(), capsaicin_verilog_a::Diagnostics> {
# let mut preprocessor = Preprocessor::new(Config::default(), Box::new(MemProvider::new()));
let stream = preprocessor.preprocess_str("t.va", "module m; real a[0:3]; endmodule\n")?;
let diagnostics = Parser::default().parse(stream).unwrap_err();
assert_eq!(
    diagnostics.to_string(),
    "t.va:1:17: error[unsupported_construct]: arrays are not supported",
);
# Ok(())
# }
```

The lowering resolves the names of a module and lowers its analog block
to a typed expression graph, the input to automatic differentiation. The
access functions come from the `access` attribute of the natures a
discipline binds, never from the spelling; integer and real arithmetic
stay apart; each assignment binds a new node, so a contribution has the
value current at its statement. A `ddt` is an explicit node, and the
inputs are explicit. At an operating point the model evaluates the executed
statements in source order. Reads that need a variable's value from a
previous evaluation receive a diagnostic. A `while` loop runs its body while
its condition is true, at most `MAX_LOOP_ITERATIONS` times, and carries the
variables the body assigns from one iteration to the next.

```rust
# use capsaicin_verilog_a::graph::{Inputs, NodeKind, Value};
# use capsaicin_verilog_a::{Config, Lowerer, MemProvider, Parser, Preprocessor};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
# let mut files = MemProvider::new();
# files.add("d.va", r#"nature Voltage; units = "V"; access = V; abstol = 1e-6; endnature
# nature Current; units = "A"; access = I; abstol = 1e-12; endnature
# discipline electrical; potential Voltage; flow Current; enddiscipline
# "#);
# let stream = Preprocessor::new(Config::default(), Box::new(files)).preprocess_str(
#     "r.va",
#     r#"`include "d.va"
# module r(p, n);
#   inout p, n;
#   electrical p, n;
#   parameter real r = 1.0k;
#   analog I(p, n) <+ V(p, n) / r;
# endmodule
# "#,
# )?;
let models = Lowerer::new().lower(&Parser::default().parse(stream)?)?;
let resistor = &models[0];
let parameters = resistor.parameter_values(300.0, &[])?;
let point = resistor.operating_point(&Inputs::new(&[1.0], &parameters, 300.0))?;
assert_eq!(point.currents[resistor.net("p").unwrap()], Some(Value::Real(0.001)));
assert!(matches!(resistor.graph.node(resistor.contributions[0].value).kind, NodeKind::Binary(_, _, _)));
# Ok(())
# }
```

A flow read uses the branch equation for the current evaluation before
instance scaling. The final source type determines whether a zero
potential contribution shorts its two nodes in a given instance. A branch
with any other potential contribution, or a short whose flow is read, has
its flow as an unknown of the circuit, which the block states.
Flow reads that depend on an implicit equation and topology that can
change during simulation produce positioned diagnostics.

The model is then differentiated. Each branch flow and each net current is
split into a resistive part and a charge, `g + ddt(q)`, and the Jacobian
takes the derivative of both with respect to every voltage input and so
with respect to the potential of each net. `ddt` may be reached through
addition, a sign change, a constant scale and a constant choice. A varying
choice can select the resistive part when both arms carry the same charge.
An unsplittable flow gives an error that names the node:

```rust
# use capsaicin_verilog_a::graph::{Inputs, Value};
# use capsaicin_verilog_a::{Config, Lowerer, MemProvider, Parser, Preprocessor};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
# let mut files = MemProvider::new();
# files.add("d.va", r#"nature Voltage; units = "V"; access = V; abstol = 1e-6; endnature
# nature Current; units = "A"; access = I; abstol = 1e-12; endnature
# discipline electrical; potential Voltage; flow Current; enddiscipline
# "#);
let stream = Preprocessor::new(Config::default(), Box::new(files)).preprocess_str(
    "c.va",
    r#"`include "d.va"
module c(p, n);
  inout p, n;
  electrical p, n;
  parameter real c = 1.0p, leak = 1.0m;
  analog begin
    I(p, n) <+ ddt(c * V(p, n));
    I(p, n) <+ leak * V(p, n);
  end
endmodule
"#,
)?;
let mut models = Lowerer::new().lower(&Parser::default().parse(stream)?)?;
let capacitor = &mut models[0];
let parameters = capacitor.parameter_values(300.0, &[])?;
let jacobian = capacitor.jacobian(&Inputs::new(&[1.0], &parameters, 300.0))?;
let (p, n) = (capacitor.net("p").unwrap(), capacitor.net("n").unwrap());
assert_eq!(jacobian.conductance[p], [1.0e-3, -1.0e-3]);
assert_eq!(jacobian.capacitance[p], [1.0e-12, -1.0e-12]);
assert_eq!(jacobian.point.flows[0], Some(Value::Real(1.0e-3)));
assert_eq!(jacobian.flows[0].as_ref().unwrap().charge_value, 1.0e-12);
# Ok(())
# }
```

A model is then emitted as Rust: a device block that implements
`capsaicin::newton::Block`, with its parameters and temperature bound per
instance. A flow that carries a charge, `ddt(q)`, is written apart from the
resistive current: the block's `evaluate` is the operating point, and its
`evaluate_charge` the charge into each terminal and its derivatives, which
`capsaicin::transient::ChargeHistory` turns into a current in time. The
emitter walks the graph once, when it runs, and writes one `let` per node
and per derivative, and a Rust `loop` for a `while` loop; nothing walks it
at evaluation time. A construct it
does not support, or a `ddt` the split cannot take apart, is an error that
names the construct and where it stands:

```rust
# use capsaicin_verilog_a::graph::Inputs;
# use capsaicin_verilog_a::{Config, EmitError, Lowerer, MemProvider, Parser, Preprocessor};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
# let mut files = MemProvider::new();
# files.add("d.va", r#"nature Voltage; units = "V"; access = V; abstol = 1e-6; endnature
# nature Current; units = "A"; access = I; abstol = 1e-12; endnature
# discipline electrical; potential Voltage; flow Current; enddiscipline
# "#);
let mut preprocessor = Preprocessor::new(Config::default(), Box::new(files));
let mut emit = |source: &str, text: &str| -> Result<String, EmitError> {
    let stream = preprocessor.preprocess_str(source, text).unwrap();
    let tree = Parser::default().parse(stream).unwrap();
    let mut model = Lowerer::new().lower(&tree).unwrap().remove(0);
    capsaicin_verilog_a::emit(&mut model, source)
};
let resistor = emit(
    "r.va",
    r#"`include "d.va"
module smoke_resistor(p, n);
  inout p, n;
  electrical p, n;
  parameter real r = 1.0k from (0.0:inf);
  analog I(p, n) <+ V(p, n) / r;
endmodule
"#,
)?;
assert!(resistor.contains("impl Block for SmokeResistor {"));
assert!(resistor.contains("support::BindError::out_of_range(module, \"r\""));
let capacitor = emit(
    "c.va",
    r#"`include "d.va"
module c(p, n);
  inout p, n;
  electrical p, n;
  analog I(p, n) <+ ddt(1.0p * V(p, n));
endmodule
"#,
)?;
assert!(capacitor.contains("impl Block for C {"));
assert!(capacitor.contains("fn evaluate_charge(&self, v: &[f64], out: &mut capsaicin::newton::Charges) {"));
assert!(matches!(
    emit("c.va", r#"`include "d.va"
module c(p, n);
  inout p, n;
  electrical p, n;
  analog I(p, n) <+ V(p, n) * ddt(V(p, n));
endmodule
"#)
    .unwrap_err(),
    EmitError::Split(_)
));
# Ok(())
# }
```

The smoke resistor, the smoke capacitor and the smoke diode are emitted
into the crate [`capsaicin-verilog-a-devices`](../capsaicin-verilog-a-devices),
whose tests regenerate them, hold them to `Model::operating_point` and
`Model::jacobian` in their currents and in their charges, run the capacitor
in time through `ChargeHistory`, and run decks built on them against the
pinned ngspice.
`cargo run -p capsaicin-verilog-a --example emit -- FILE` emits a file's
module from the command line. A model whose source is pinned outside the
repository, and whose Rust is therefore never committed here, names where it
comes from: `--repository OWNER/NAME --revision SHA --command COMMAND`
together make the header carry the three and the notice block each source
file opens with, in place of the regeneration instruction of a committed
device ([`emit_pinned`](https://docs.rs/capsaicin-verilog-a/latest/capsaicin_verilog_a/emit/fn.emit_pinned.html)).
`tools/oracle/psp-device` in the repository generates the PSP block that
way. A long `evaluate` or `evaluate_charge` is written as several methods, so
that rustc can build a large model's block optimized and with debug
information.

The token stream, the syntax tree, the graph and its derivatives, the
generated devices, the configuration and every diagnostic are documented in
[`docs/verilog-a.md`](../docs/verilog-a.md), which also says which rules
come from the Verilog-AMS language reference manual, version 2.4.0, and
which are this crate's own.

Development: `cargo test -p capsaicin-verilog-a` runs the unit tests and the
integration tests. No test reads a file from disk outside `tests/fixtures/`,
and every file under `tests/fixtures/` was written for this repository; the
smoke-test models are `tests/fixtures/smoke/`.
