//! capsaicin-verilog-a: the source-aware lexer, the macro preprocessor,
//! the parser and the name resolution and lowering of the Verilog-A front
//! end.
//!
//! The crate turns Verilog-A source text into a flat stream of
//! [`Token`]s, then reads the stream into a [`SyntaxTree`] for the subset
//! of the language the smoke-test models use, then resolves the names of
//! each module and lowers its analog block to a typed expression graph,
//! the input to automatic differentiation. Every token carries the
//! [`Span`] of the text it was written at, so a token that macro expansion
//! copies out of a definition still points into that definition, and a
//! token that came from an expansion also carries the [`Invocation`]s that
//! put it there; every declaration, statement and expression of the tree
//! carries a [`Site`](ast::Site), its first and last token, so a construct
//! that an include or a macro expansion split across files is still
//! located, and every node of the graph carries the site of the construct
//! it lowers.
//!
//! ```
//! use capsaicin_verilog_a::{
//!     ast::{Declaration, Description, ExprKind, Item, StatementKind}, Config, MemProvider,
//!     Parser, Preprocessor,
//! };
//!
//! # fn main() -> Result<(), capsaicin_verilog_a::Diagnostics> {
//! let mut files = MemProvider::new();
//! files.add("disciplines.va", "discipline electrical; potential Voltage; flow Current; enddiscipline\n");
//! let stream = Preprocessor::new(Config::default(), Box::new(files)).preprocess_str(
//!     "resistor.va",
//!     "`include \"disciplines.va\"\nmodule r(p, n); inout p, n; electrical p, n;\n  parameter real r = 1.0k from (0.0:inf);\n  analog V(p, n) <+ r * I(p, n);\nendmodule\n",
//! )?;
//! let tree = Parser::default().parse(stream)?;
//! let [Description::Discipline(_), Description::Module(module)] = tree.descriptions.as_slice() else {
//!     panic!("a discipline and a module")
//! };
//! assert_eq!(module.ports.len(), 2);
//! let [Item::Declaration(declaration), Item::Analog(analog)] = &module.items[2..] else {
//!     panic!("the parameter and the analog block")
//! };
//! let Declaration::Parameter(parameter) = declaration else {
//!     panic!("a parameter")
//! };
//! assert_eq!(parameter.assignments[0].value.to_string(), "1.0k");
//! let StatementKind::Contribution { target, value } = &analog.body.kind else {
//!     panic!("a contribution")
//! };
//! assert!(matches!(target.kind, ExprKind::Call(_)));
//! assert_eq!(value.to_string(), "r * I(p, n)");
//! assert_eq!(tree.position(&analog.site), "resistor.va:4:3");
//! # Ok(())
//! # }
//! ```
//!
//! A run collects a diagnostic for every problem it can recover from, each
//! naming its file, line and column:
//!
//! ```
//! use capsaicin_verilog_a::{Config, MemProvider, Parser, Preprocessor};
//!
//! let mut preprocessor = Preprocessor::new(Config::default(), Box::new(MemProvider::new()));
//! let diagnostics = preprocessor
//!     .preprocess_str("t.va", "`define PAIR(a, b) (a) + (b)\n`PAIR(1)\n")
//!     .unwrap_err();
//! assert_eq!(
//!     diagnostics.to_string(),
//!     "t.va:2:1: error[wrong_argument_count]: macro `PAIR takes 2 arguments, 1 given",
//! );
//!
//! let stream = preprocessor
//!     .preprocess_str("t.va", "module m;\n  analog begin\n    v = ;\n  end\nendmodule\n")?;
//! let diagnostics = Parser::default().parse(stream).unwrap_err();
//! assert_eq!(
//!     diagnostics.to_string(),
//!     "t.va:3:9: error[unexpected_token]: expected an expression, found ';'",
//! );
//! # Ok::<(), capsaicin_verilog_a::Diagnostics>(())
//! ```
//!
//! The third stage resolves the names of a module against its declarations
//! and lowers its analog block to a typed expression graph
//! ([`graph`](graph), [`lower`](lower)):
//!
//! ```
//! use capsaicin_verilog_a::graph::{Inputs, NodeKind, Value};
//! use capsaicin_verilog_a::{Config, Lowerer, MemProvider, Parser, Preprocessor};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let mut files = MemProvider::new();
//! files.add(
//!     "disciplines.va",
//!     "nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\nnature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\ndiscipline electrical; potential Voltage; flow Current; enddiscipline\n",
//! );
//! let stream = Preprocessor::new(Config::default(), Box::new(files)).preprocess_str(
//!     "r.va",
//!     "`include \"disciplines.va\"\nmodule r(p, n);\n  inout p, n;\n  electrical p, n;\n  parameter real r = 1.0k;\n  analog I(p, n) <+ V(p, n) / r;\nendmodule\n",
//! )?;
//! let tree = Parser::default().parse(stream)?;
//! let models = Lowerer::new().lower(&tree)?;
//! let resistor = &models[0];
//! let parameters = resistor.parameter_values(300.0, &[])?;
//! let values = resistor.graph.evaluate(&Inputs::new(&[1.0], &parameters, 300.0))?;
//! let current = resistor.currents[resistor.net("p").unwrap()].unwrap();
//! assert_eq!(values[current.index()], Value::Real(0.001));
//! assert!(matches!(resistor.graph.node(current).kind, NodeKind::Input(_)) == false);
//! # Ok(())
//! # }
//! ```
//!
//! A `while` loop becomes a loop of the graph that runs at the operating
//! point. The simulator supplies the instance multiplier `$mfactor`, which
//! scales every flow contribution (LRM 6.3.6), the override flags for
//! `$param_given`, the connection flags for `$port_connected`, and named
//! values for `$simparam`. A reached `$finish`, `$fatal` or `$stop` ends
//! the evaluation with [`EvalError::Control`] (LRM 9.7). A noise source is
//! zero outside a small-signal noise analysis. A `ddx` lowers to the
//! symbolic derivative of its expression with respect to the potential of a
//! net, as ordinary nodes of the graph ([`derivative`](derivative)), which
//! the derivative stage differentiates again. The quasi-static PSP 103.8.2
//! parses with no diagnostic, every name of its module resolves, and
//! `tests/pinned_models.rs` holds the diagnostics its lowering leaves to a
//! committed list.
//!
//! The fourth stage differentiates a lowered model
//! ([`diff`]): each branch flow and each net current is split into a
//! resistive part and a charge, `g + ddt(q)`, and [`Model::jacobian`] takes
//! the derivative of both with respect to every voltage input, and so with
//! respect to the potential of each net:
//!
//! ```
//! use capsaicin_verilog_a::graph::{Inputs, Value};
//! use capsaicin_verilog_a::{Config, Lowerer, MemProvider, Parser, Preprocessor};
//! use capsaicin_verilog_a::diff::JacobianError;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let mut files = MemProvider::new();
//! # files.add(
//! #     "disciplines.va",
//! #     "nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\nnature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\ndiscipline electrical; potential Voltage; flow Current; enddiscipline\n",
//! # );
//! let stream = Preprocessor::new(Config::default(), Box::new(files)).preprocess_str(
//!     "c.va",
//!     "`include \"disciplines.va\"\nmodule c(p, n);\n  inout p, n;\n  electrical p, n;\n  parameter real c = 1.0p, leak = 1.0m;\n  analog begin\n    I(p, n) <+ ddt(c * V(p, n));\n    I(p, n) <+ leak * V(p, n);\n  end\nendmodule\n",
//! )?;
//! let mut models = Lowerer::new().lower(&Parser::default().parse(stream)?)?;
//! let capacitor = &mut models[0];
//! let parameters = capacitor.parameter_values(300.0, &[])?;
//! let (p, n) = (capacitor.net("p").unwrap(), capacitor.net("n").unwrap());
//! let jacobian = capacitor.jacobian(&Inputs::new(&[1.0], &parameters, 300.0))?;
//! // The conductance is the leak, the capacitance the charge per volt, and each
//! // column sums to zero over the nets.
//! assert_eq!(jacobian.conductance[p], [1.0e-3, -1.0e-3]);
//! assert_eq!(jacobian.capacitance[p], [1.0e-12, -1.0e-12]);
//! assert_eq!(jacobian.point.flows[0], Some(Value::Real(1.0e-3)));
//! // A flow that uses ddt as a factor has no resistive part and charge.
//! # let stream = {
//! #     let mut files = MemProvider::new();
//! #     files.add("disciplines.va", "nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature\nnature Current; units = \"A\"; access = I; abstol = 1e-12; endnature\ndiscipline electrical; potential Voltage; flow Current; enddiscipline\n");
//! #     Preprocessor::new(Config::default(), Box::new(files)).preprocess_str(
//! #         "bad.va",
//! #         "`include \"disciplines.va\"\nmodule bad(p, n);\n  inout p, n;\n  electrical p, n;\n  analog I(p, n) <+ V(p, n) * ddt(V(p, n));\nendmodule\n",
//! #     )?
//! # };
//! let mut models = Lowerer::new().lower(&Parser::default().parse(stream)?)?;
//! let error = models[0].jacobian(&Inputs::new(&[1.0], &[], 300.0)).unwrap_err();
//! assert!(matches!(error, JacobianError::Split(_)), "{error}");
//! # Ok(())
//! # }
//! ```
//!
//! The token stream, the syntax tree, the diagnostics, the graph, its
//! derivatives and the diagnostics of each are documented in
//! `docs/verilog-a.md`.

mod activity;
pub mod ast;
pub mod config;
pub mod derivative;
pub mod diagnostic;
pub mod diff;
pub mod emit;
pub mod files;
pub mod graph;
pub mod keywords;
pub mod lexer;
pub mod lower;
pub mod parser;
pub mod preprocess;
mod retention;
pub mod source;

pub use ast::{
    Attribute, BinaryOp, Block, Call, Callee, Declaration, Description, Direction, Expr, ExprKind,
    IfStatement, Item, Module, Name, Nature, Port, Site, Statement, StatementKind, SyntaxTree,
    UnaryOp,
};
pub use config::{Config, Define, Limits};
pub use diagnostic::{Diagnostic, DiagnosticKind, Diagnostics};
pub use diff::{FlowJacobian, FlowParts, FlowSplitError, Jacobian, JacobianError, Tangents};
pub use emit::{emit, emit_pinned, EmitError, Provenance};
pub use files::{FileProvider, FsProvider, MemProvider};
pub use graph::{
    Carried, Constants, Control, ControlTask, EvalError, Function, Graph, Input, Inputs, Loop,
    Node, NodeId, NodeKind, StatementCheck, Type, Value, MAX_LOOP_ITERATIONS,
};
pub use lexer::{real_value, Base, RawToken, TokenKind};
pub use lower::{
    Contribution, Lowerer, Model, OperatingPoint, Parameter, ParameterAlias, ParameterError, Range,
};
pub use parser::Parser;
pub use preprocess::{
    directive_policy, DirectivePolicy, Invocation, Preprocessor, Token, TokenStream,
};
pub use source::{FileId, Location, SourceMap, Span};
