# capsaicin-verilog-a

The source-aware lexer and macro preprocessor of the Verilog-A front end of
[capsaicin](https://github.com/2AMLogic/capsaicin). It turns Verilog-A source
text into a stream of tokens that keep the file, line and column they were
written at, through `` `include ``, `` `define ``, `` `undef ``, the
`` `ifdef `` family and macro expansion. It parses nothing, and it has no
dependencies.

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

The token stream, the configuration and every diagnostic are documented in
[`docs/verilog-a.md`](../docs/verilog-a.md), which also says which rules come
from the Verilog-AMS language reference manual, version 2.4.0, and which are
this crate's own.

Development: `cargo test -p capsaicin-verilog-a` runs the unit tests and the
integration tests. No test reads a file from disk outside `tests/fixtures/`,
and every file under `tests/fixtures/` was written for this repository.
