//! The syntax tree the parser builds from the token stream.
//!
//! The tree follows the grammar of the Verilog-AMS language reference manual,
//! version 2.4.0 ([`docs/sources.md`]), Annex A, for the subset
//! [`docs/verilog-a.md`] describes. It records what was written and where,
//! and decides nothing about what it means: whether a call is a signal
//! access function or a user-defined function, which operators are legal on
//! real operands and whether a range is empty are questions for the stages
//! after the parser.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md
//! [`docs/verilog-a.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/verilog-a.md

use std::fmt::{self, Write};
use std::sync::Arc;

use crate::lexer::Base;
use crate::preprocess::Invocation;
use crate::source::{Location, SourceMap, Span};

/// Where one construct of the tree was written: its first token, its last
/// token, and the macro expansion the first token came from.
///
/// The two ends can be in different files when an `` `include `` falls
/// inside the construct, and can be in a macro definition and its caller
/// when macro expansion does, so a site is two tokens and not one
/// [`Span`]. A token keeps the position it was written at, so the site of a
/// construct that came from a macro body points into that body, and
/// [`SyntaxTree::notes`] names the invocations that brought it to the
/// stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// The first token of the construct.
    pub start: Span,
    /// The last token of the construct: the same as `start` for one token.
    pub end: Span,
    /// The invocation the first token was expanded from, if it came from
    /// macro text.
    pub invocation: Option<Arc<Invocation>>,
}

impl Site {
    /// A site that covers the one token whose span is `span`.
    pub fn at(span: Span) -> Self {
        Self {
            start: span,
            end: span,
            invocation: None,
        }
    }

    /// The smallest range in one file that covers both ends of the site,
    /// or `None` when the ends are in different files.
    pub fn span(&self) -> Option<Span> {
        (self.start.file == self.end.file).then_some(Span {
            file: self.start.file,
            start: self.start.start.min(self.end.start),
            end: self.start.end.max(self.end.end),
        })
    }
}

/// A parsed file: its top-level declarations, in source order, and the
/// files they were written in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyntaxTree {
    pub descriptions: Vec<Description>,
    /// Every file the preprocessor read, in the order it read them.
    pub sources: SourceMap,
}

impl SyntaxTree {
    /// The file, 1-based line and 1-based column of the first token of a
    /// construct written at `site`.
    pub fn location(&self, site: &Site) -> Location {
        self.sources.location(site.start)
    }

    /// The notes a diagnostic at `site` carries: one per macro invocation
    /// that led to its first token, innermost first.
    pub fn notes(&self, site: &Site) -> Vec<String> {
        crate::diagnostic::invocation_notes(site.invocation.as_deref(), &self.sources)
    }

    /// `path:line:column` of the first token of `site`.
    pub fn position(&self, site: &Site) -> String {
        self.location(site).to_string()
    }
}

/// A top-level declaration (LRM Annex A.1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Description {
    Nature(Nature),
    Discipline(Discipline),
    Module(Module),
}

/// An identifier as written, with where it was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    /// Whether the token was an escaped identifier. Its delimiters are
    /// omitted from `text` and restored when the name is printed.
    pub escaped: bool,
    pub site: Site,
}

impl Name {
    /// A name of one token.
    pub(crate) fn new(text: impl Into<String>, site: Site) -> Self {
        Self {
            text: text.into(),
            escaped: false,
            site,
        }
    }
}

/// A module declaration (LRM 6.2, Annex A.1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: Name,
    /// The ports of the header, in the order it lists them.
    pub ports: Vec<Port>,
    /// The items of the body, in source order.
    pub items: Vec<Item>,
    /// The attributes written before `module`.
    pub attributes: Vec<Attribute>,
    /// From `module` to `endmodule`.
    pub site: Site,
}

/// One port of a module header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Port {
    pub name: Name,
    /// The direction the header declares, when the header declares it.
    pub direction: Option<Direction>,
    /// The discipline the header declares, when the header declares it.
    pub discipline: Option<Name>,
    pub site: Site,
}

/// The direction of a port (LRM 6.5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Inout,
    Input,
    Output,
}

impl Direction {
    /// The keyword that declares it.
    pub fn keyword(self) -> &'static str {
        match self {
            Direction::Inout => "inout",
            Direction::Input => "input",
            Direction::Output => "output",
        }
    }
}

/// A module item: what stands between the header and `endmodule` (LRM
/// Annex A.1.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Ports(PortDeclaration),
    Nets(NetDeclaration),
    Branch(BranchDeclaration),
    Declaration(Declaration),
    Alias(AliasDeclaration),
    Analog(AnalogBlock),
    Function(AnalogFunction),
}

impl Item {
    /// Where the item was written.
    pub fn site(&self) -> &Site {
        match self {
            Item::Ports(ports) => &ports.site,
            Item::Nets(nets) => &nets.site,
            Item::Branch(branch) => &branch.site,
            Item::Declaration(declaration) => declaration.site(),
            Item::Alias(alias) => &alias.site,
            Item::Analog(analog) => &analog.site,
            Item::Function(function) => &function.site,
        }
    }
}

/// `aliasparam name = parameter;`: another name for a parameter, for
/// overriding it (LRM 3.4.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasDeclaration {
    pub attributes: Vec<Attribute>,
    pub name: Name,
    /// What the alias names.
    pub target: AliasTarget,
    /// From the keyword to the semicolon.
    pub site: Site,
}

/// What an alias names: a parameter of the module, or a hierarchical
/// parameter system function such as `$mfactor` (LRM 3.4.7, 9.18).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AliasTarget {
    Parameter(Name),
    /// The function's name with its `$`.
    System(Name),
}

/// A parameter or a variable declaration, which can stand at module level
/// and at the head of a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration {
    Parameter(ParameterDeclaration),
    Variables(VariableDeclaration),
}

impl Declaration {
    pub fn site(&self) -> &Site {
        match self {
            Declaration::Parameter(parameter) => &parameter.site,
            Declaration::Variables(variables) => &variables.site,
        }
    }
}

/// `inout a, b;`: the direction of ports the header lists (LRM Annex
/// A.1.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortDeclaration {
    pub attributes: Vec<Attribute>,
    pub direction: Direction,
    pub discipline: Option<Name>,
    pub names: Vec<Name>,
    pub site: Site,
}

/// `electrical a, b;`: nets of a discipline (LRM 3.6.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetDeclaration {
    pub attributes: Vec<Attribute>,
    pub discipline: Name,
    pub names: Vec<Name>,
    pub site: Site,
}

/// `branch (p, n) res;`: a named branch between two nets, between a net and
/// ground, or across a port (LRM 3.12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchDeclaration {
    pub attributes: Vec<Attribute>,
    /// The endpoints in the order they are written. One endpoint means the
    /// other is ground; a port endpoint means the branch is across that
    /// port. A branch from `p` to `n` and a branch from `n` to `p` are
    /// different branches.
    pub terminals: Vec<Terminal>,
    pub names: Vec<Name>,
    pub site: Site,
}

impl BranchDeclaration {
    /// The net the branch starts at and the net it ends at, which is
    /// `None` when the branch has one terminal and ends at ground. The
    /// direction matters: a branch from `p` to `n` is not the branch from
    /// `n` to `p`.
    pub fn endpoints(&self) -> Option<(&Terminal, Option<&Terminal>)> {
        match self.terminals.as_slice() {
            [only] => Some((only, None)),
            [first, second] => Some((first, Some(second))),
            _ => None,
        }
    }
}

/// One endpoint of a branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Terminal {
    /// A net.
    Net(Name),
    /// A port, written `<p>`: the branch is between the two sides of the
    /// port (LRM 3.12.1).
    Port(Name),
}

impl Terminal {
    pub fn name(&self) -> &Name {
        match self {
            Terminal::Net(name) | Terminal::Port(name) => name,
        }
    }
}

/// `parameter` or `localparam`, with its assignments (LRM 3.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParameterDeclaration {
    pub attributes: Vec<Attribute>,
    pub keyword: ParameterKeyword,
    /// The type written after the keyword, when one is written.
    pub r#type: Option<ParameterType>,
    pub assignments: Vec<ParameterAssignment>,
    /// From the keyword to the semicolon.
    pub site: Site,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterKeyword {
    Parameter,
    Localparam,
}

/// The type of a parameter (LRM Annex A.2.1.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterType {
    Integer,
    Real,
    Realtime,
    Time,
    String,
}

/// One assignment of a parameter declaration: the default value and the
/// ranges that follow it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParameterAssignment {
    pub name: Name,
    /// The default value.
    pub value: Expr,
    /// The `from` and `exclude` ranges, in the order they are written.
    pub ranges: Vec<ValueRange>,
}

/// A range of permissible values (LRM 3.4.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueRange {
    pub keyword: RangeKeyword,
    pub bound: RangeBound,
    pub site: Site,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeKeyword {
    From,
    Exclude,
}

/// What a `from` or an `exclude` names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RangeBound {
    /// `lo : hi` between a `(` or a `[` and a `)` or a `]`: a parenthesis
    /// excludes its endpoint from the range and a bracket includes it.
    Interval(Interval),
    /// `exclude` followed by one value.
    Single(Expr),
}

/// A range of values between two bounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interval {
    pub low: Bound,
    pub high: Bound,
    pub low_included: bool,
    pub high_included: bool,
}

/// One end of an [`Interval`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bound {
    Expr(Expr),
    /// `-inf`
    NegInf,
    /// `inf`
    Inf,
}

impl fmt::Display for ValueRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}",
            match self.keyword {
                RangeKeyword::From => "from",
                RangeKeyword::Exclude => "exclude",
            },
            self.bound
        )
    }
}

impl fmt::Display for RangeBound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RangeBound::Interval(interval) => {
                f.write_str(if interval.low_included { "[" } else { "(" })?;
                write!(f, "{}:{}", interval.low, interval.high)?;
                f.write_str(if interval.high_included { "]" } else { ")" })
            }
            RangeBound::Single(value) => write!(f, "{value}"),
        }
    }
}

impl fmt::Display for Bound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Bound::Expr(expr) => write!(f, "{expr}"),
            Bound::NegInf => f.write_str("-inf"),
            Bound::Inf => f.write_str("inf"),
        }
    }
}

/// `real` or `integer`, with its variables (LRM 3.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariableDeclaration {
    pub attributes: Vec<Attribute>,
    pub r#type: VariableType,
    pub variables: Vec<Variable>,
    /// From the keyword to the semicolon.
    pub site: Site,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariableType {
    Integer,
    Real,
}

/// One declared variable and its initialiser, when it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variable {
    pub name: Name,
    pub initial: Option<Expr>,
}

/// `analog function ... endfunction`: a user-defined analog function (LRM
/// 4.7.1). Only `input` arguments are in the subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalogFunction {
    pub attributes: Vec<Attribute>,
    /// The type written before the name; a function with none returns a
    /// `real` (LRM 4.7.1).
    pub r#type: Option<VariableType>,
    pub name: Name,
    /// The names the `input` declarations list, in the order the arguments
    /// of a call are assigned to them (LRM 4.7.3).
    pub inputs: Vec<Name>,
    /// The attributes written before the `input` declarations.
    pub input_attributes: Vec<Attribute>,
    /// The parameter and variable declarations, which give the arguments
    /// their types and declare the locals.
    pub declarations: Vec<Declaration>,
    /// The one statement of the function.
    pub body: Statement,
    /// From `analog` to `endfunction`.
    pub site: Site,
}

/// `analog`, with the statement that follows it (LRM 5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalogBlock {
    pub attributes: Vec<Attribute>,
    pub body: Statement,
    /// From `analog` to the end of the statement.
    pub site: Site,
}

/// One analog statement (LRM Annex A.6.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    pub kind: StatementKind,
    /// The attributes written before the statement.
    pub attributes: Vec<Attribute>,
    /// From the first token of the statement itself; each attribute has its
    /// own site.
    pub site: Site,
}

impl Statement {
    /// The statements of a block, or the statement itself for any other
    /// kind: a flat walk in source order.
    pub fn flatten(&self) -> Vec<&Statement> {
        match &self.kind {
            StatementKind::Block(block) => block
                .statements
                .iter()
                .flat_map(Statement::flatten)
                .collect(),
            _ => vec![self],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatementKind {
    /// `x = v;`
    Assignment { target: Expr, value: Expr },
    /// `V(a, b) <+ v;`
    Contribution { target: Expr, value: Expr },
    /// `begin ... end`
    Block(Block),
    /// `if (c) s`, the `else if` arms that follow it and the `else`.
    If(IfStatement),
    /// `case (e) ... endcase` (LRM 5.8.3).
    Case(CaseStatement),
    /// `while (c) s` (LRM 5.9.1).
    While {
        condition: Expr,
        body: Box<Statement>,
    },
    /// `$strobe("...", x);`
    SystemTask {
        /// The name, with its `$`.
        name: Name,
        arguments: Vec<Expr>,
    },
    /// `@(initial_step) s` (LRM 5.10.2), with no list of analyses.
    InitialStep(Box<Statement>),
    /// A semicolon that stands for no statement.
    Empty,
}

/// A sequential block (LRM 5.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The name after `begin :`, when the block has one.
    pub name: Option<Name>,
    /// The declarations at the head of the block.
    pub declarations: Vec<Declaration>,
    pub statements: Vec<Statement>,
}

/// An `if` statement: each `else if` is one more arm (LRM 5.8.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IfStatement {
    /// The condition of each arm and its statement, starting with the `if`.
    pub arms: Vec<(Expr, Box<Statement>)>,
    /// The statement of the `else`, when there is one.
    pub otherwise: Option<Box<Statement>>,
}

/// A `case` statement (LRM 5.8.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseStatement {
    pub selector: Expr,
    /// The items other than `default`, in source order.
    pub items: Vec<CaseItem>,
    /// The statement of the `default` item, when there is one. It runs when
    /// no item matches, so where it was written is not kept.
    pub default: Option<Box<Statement>>,
}

/// One `e {, e}: s` of a `case` statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseItem {
    /// The expressions compared with the selector; at least one.
    pub values: Vec<Expr>,
    pub body: Box<Statement>,
}

/// One `name = value` of an attribute instance (LRM 2.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub name: Name,
    /// The value, when the attribute has one; an attribute without a value
    /// has the value 1 (LRM 2.9).
    pub value: Option<Expr>,
    pub site: Site,
}

/// A nature declaration (LRM 3.6.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nature {
    pub name: Name,
    /// The nature this one is derived from, when it is written after `:`.
    pub parent: Option<Parent>,
    /// The attributes written in the body, in order: `units = "V";`.
    pub attributes: Vec<Attribute>,
    /// From `nature` to `endnature`.
    pub site: Site,
}

/// What a derived nature derives from (LRM 3.6.1.1, 3.6.2.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parent {
    Nature(Name),
    /// `discipline.potential` or `discipline.flow`.
    Discipline {
        discipline: Name,
        aspect: Aspect,
    },
}

/// The two natures a discipline binds (LRM Annex A.1.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aspect {
    Potential,
    Flow,
}

impl Aspect {
    /// The keyword that names it.
    pub fn keyword(self) -> &'static str {
        match self {
            Aspect::Potential => "potential",
            Aspect::Flow => "flow",
        }
    }
}

/// A discipline declaration (LRM 3.6.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discipline {
    pub name: Name,
    pub items: Vec<DisciplineItem>,
    /// From `discipline` to `enddiscipline`.
    pub site: Site,
}

impl Discipline {
    /// The nature bound to the potential or to the flow, when one is.
    pub fn nature(&self, aspect: Aspect) -> Option<&Name> {
        self.items.iter().find_map(|item| match item {
            DisciplineItem::Binding {
                aspect: bound,
                nature,
                ..
            } if *bound == aspect => Some(nature),
            _ => None,
        })
    }
}

/// One item of a discipline body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisciplineItem {
    /// `potential Voltage;` or `flow Current;`
    Binding {
        aspect: Aspect,
        nature: Name,
        site: Site,
    },
    /// `domain continuous;` or `domain discrete;`
    Domain { discrete: bool, site: Site },
    /// An attribute of a bound nature, overridden: `flow.abstol = 10u;`
    /// (LRM 3.6.2.5).
    Override {
        aspect: Aspect,
        attribute: Name,
        value: Expr,
        site: Site,
    },
}

/// An expression (LRM clause 4), with where it was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub site: Site,
}

impl Expr {
    /// How tightly the expression binds, on the scale of
    /// [`BinaryOp::precedence`]; a primary binds tightest.
    pub fn precedence(&self) -> u8 {
        match &self.kind {
            ExprKind::Paren(_) => u8::MAX,
            ExprKind::Unary(_, _) => UNARY_PRECEDENCE,
            ExprKind::Binary(op, _, _) => op.precedence(),
            ExprKind::Conditional(_, _, _) => CONDITIONAL_PRECEDENCE,
            _ => u8::MAX,
        }
    }

    /// Calls `visit` on this expression and on every expression under it,
    /// in source order.
    pub fn walk<'a>(&'a self, visit: &mut dyn FnMut(&'a Expr)) {
        visit(self);
        match &self.kind {
            ExprKind::Integer(_)
            | ExprKind::Real(_)
            | ExprKind::Based { .. }
            | ExprKind::String(_)
            | ExprKind::Ident(_) => {}
            ExprKind::Paren(inner) | ExprKind::Unary(_, inner) => inner.walk(visit),
            ExprKind::Binary(_, left, right) => {
                left.walk(visit);
                right.walk(visit);
            }
            ExprKind::Conditional(condition, then, otherwise) => {
                condition.walk(visit);
                then.walk(visit);
                otherwise.walk(visit);
            }
            ExprKind::Call(call) => call.arguments.iter().for_each(|arg| arg.walk(visit)),
            ExprKind::PortProbe(_) => {}
        }
    }
}

/// Binding strength of every unary operator (LRM Table 4-3, highest).
pub const UNARY_PRECEDENCE: u8 = 14;

/// Binding strength of the conditional operator (LRM Table 4-3, above the
/// concatenations, which the parser does not accept).
pub const CONDITIONAL_PRECEDENCE: u8 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    /// A decimal integer as written, such as `659` or `27_195_000`.
    Integer(String),
    /// A real number as written, scale factor included, such as `1.2`,
    /// `39e8` or `24.7K`.
    Real(String),
    /// A based constant: its optional size, its base and its digits as
    /// written, such as `4'sb1010` or `'h 837FF`.
    Based {
        size: Option<String>,
        base: Base,
        signed: bool,
        digits: String,
    },
    /// A string literal without its quotes.
    String(String),
    /// A named value: a parameter, a variable, a nature or a function
    /// name used as a value.
    Ident(Name),
    /// `(expression)`: the parentheses are kept.
    Paren(Box<Expr>),
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    /// `condition ? then : otherwise`
    Conditional(Box<Expr>, Box<Expr>, Box<Expr>),
    Call(Box<Call>),
    /// `I(<p>)` or `flow(<p>)`: the flow through a port (LRM 5.4.3).
    PortProbe(Box<PortProbe>),
}

/// A call and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub callee: Callee,
    /// The arguments in the order they are written; empty for a call with
    /// no argument list, such as `$temperature`, and for `f()`.
    pub arguments: Vec<Expr>,
}

/// What a call names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Callee {
    /// A reserved word names the function: an analog operator such as
    /// `ddt`, a mathematical function such as `exp`, a noise function such
    /// as `white_noise`, or the generic access function `potential` or
    /// `flow`.
    Keyword(&'static str),
    /// A `$` name with its `$`, such as `$temperature` or `$vt`.
    System(String),
    /// An identifier: an access function such as `V` or `I`, or a
    /// user-defined analog function. Which one it is follows from the
    /// declarations in scope, which the parser does not resolve.
    Identifier(Name),
}

impl Callee {
    /// The name as written.
    pub fn name(&self) -> &str {
        match self {
            Callee::Keyword(word) => word,
            Callee::System(name) => name,
            Callee::Identifier(name) => &name.text,
        }
    }
}

/// A port probe (LRM 5.4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortProbe {
    /// The flow access function, `I` for the `electrical` discipline, or
    /// the generic `flow`.
    pub function: Callee,
    pub port: Name,
}

/// Declares an operator enum from the one place its spellings are written:
/// each variant with the spelling it prints and any the language also
/// accepts, as `Variant = "canonical" | "alias"`. The enum, the public
/// `symbol` and the parsing lookup are generated together, so a printed
/// operator always parses back.
macro_rules! operators {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $($variant:ident = $canonical:literal $(| $alias:literal)*),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($variant,)*
        }

        impl $name {
            /// The operator as it is written.
            pub fn symbol(self) -> &'static str {
                match self {
                    $($name::$variant => $canonical,)*
                }
            }

            /// The operator a punctuation spells, if it spells one (LRM Annex
            /// A.8.6).
            pub(crate) fn from_spelling(spelling: &str) -> Option<Self> {
                match spelling {
                    $($canonical $(| $alias)* => Some($name::$variant),)*
                    _ => return None,
                }
            }
        }
    };
}

operators! {
    /// A unary operator (LRM Annex A.8.6).
    pub enum UnaryOp {
        Plus = "+",
        Minus = "-",
        LogicalNot = "!",
        BitwiseNot = "~",
        ReductionAnd = "&",
        ReductionNand = "~&",
        ReductionOr = "|",
        ReductionNor = "~|",
        ReductionXor = "^",
        ReductionXnor = "~^" | "^~",
    }
}

operators! {
    /// A binary operator (LRM Annex A.8.6).
    pub enum BinaryOp {
        Power = "**",
        Multiply = "*",
        Divide = "/",
        Modulo = "%",
        Add = "+",
        Subtract = "-",
        ShiftLeft = "<<",
        ShiftRight = ">>",
        ArithmeticShiftLeft = "<<<",
        ArithmeticShiftRight = ">>>",
        Less = "<",
        LessEqual = "<=",
        Greater = ">",
        GreaterEqual = ">=",
        Equal = "==",
        NotEqual = "!=",
        CaseEqual = "===",
        CaseNotEqual = "!==",
        BitwiseAnd = "&",
        BitwiseXor = "^",
        BitwiseXnor = "^~" | "~^",
        BitwiseOr = "|",
        LogicalAnd = "&&",
        LogicalOr = "||",
    }
}

impl BinaryOp {
    /// Binding strength: a larger value binds tighter (LRM Table 4-3).
    pub fn precedence(self) -> u8 {
        match self {
            BinaryOp::Power => 13,
            BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Modulo => 12,
            BinaryOp::Add | BinaryOp::Subtract => 11,
            BinaryOp::ShiftLeft
            | BinaryOp::ShiftRight
            | BinaryOp::ArithmeticShiftLeft
            | BinaryOp::ArithmeticShiftRight => 10,
            BinaryOp::Less | BinaryOp::LessEqual | BinaryOp::Greater | BinaryOp::GreaterEqual => 9,
            BinaryOp::Equal | BinaryOp::NotEqual | BinaryOp::CaseEqual | BinaryOp::CaseNotEqual => {
                8
            }
            BinaryOp::BitwiseAnd => 7,
            BinaryOp::BitwiseXor | BinaryOp::BitwiseXnor => 6,
            BinaryOp::BitwiseOr => 5,
            BinaryOp::LogicalAnd => 4,
            BinaryOp::LogicalOr => 3,
        }
    }
}

impl fmt::Display for Expr {
    /// The expression as it prints with the parentheses its binding needs.
    /// A [`Paren`](ExprKind::Paren) node always prints its parentheses.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_expr(self, f, 0)
    }
}

fn write_expr(expr: &Expr, f: &mut fmt::Formatter<'_>, min: u8) -> fmt::Result {
    if expr.precedence() < min {
        return write!(f, "({expr})");
    }
    match &expr.kind {
        ExprKind::Integer(text) | ExprKind::Real(text) => f.write_str(text),
        ExprKind::Based {
            size,
            base,
            signed,
            digits,
        } => {
            if let Some(size) = size {
                write!(f, "{size}")?;
            }
            write!(
                f,
                "'{}{}{}",
                if *signed { "s" } else { "" },
                base.name().chars().next().unwrap_or_default(),
                digits
            )
        }
        ExprKind::String(value) => {
            f.write_char('"')?;
            for ch in value.chars() {
                match ch {
                    '"' => f.write_str("\\\"")?,
                    '\\' => f.write_str("\\\\")?,
                    '\n' => f.write_str("\\n")?,
                    '\t' => f.write_str("\\t")?,
                    c if c.is_control() => write!(f, "\\{:03o}", u32::from(c))?,
                    c => f.write_char(c)?,
                }
            }
            f.write_char('"')
        }
        ExprKind::Ident(name) => write!(f, "{name}"),
        ExprKind::Paren(inner) => write!(f, "({inner})"),
        ExprKind::Unary(op, operand) => {
            f.write_str(op.symbol())?;
            if matches!(operand.kind, ExprKind::Unary(..)) {
                f.write_char(' ')?;
            }
            write_expr(operand, f, UNARY_PRECEDENCE)
        }
        ExprKind::Binary(op, left, right) => {
            write_expr(left, f, op.precedence())?;
            write!(f, " {} ", op.symbol())?;
            write_expr(right, f, op.precedence() + 1)
        }
        ExprKind::Conditional(condition, then, otherwise) => {
            write_expr(condition, f, CONDITIONAL_PRECEDENCE + 1)?;
            write!(f, " ? {then} : {otherwise}")
        }
        ExprKind::Call(call) => write!(f, "{call}"),
        ExprKind::PortProbe(probe) => {
            write!(f, "{}(<{}>)", probe.function, probe.port)
        }
    }
}

impl fmt::Display for Call {
    /// The call as it prints. A system function written without an argument
    /// list, such as `$temperature`, prints without one.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.callee)?;
        if self.arguments.is_empty() && matches!(self.callee, Callee::System(_)) {
            return Ok(());
        }
        f.write_str("(")?;
        for (index, argument) in self.arguments.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{argument}")?;
        }
        f.write_str(")")
    }
}

impl fmt::Display for Callee {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Callee::Identifier(name) => write!(f, "{name}"),
            _ => f.write_str(self.name()),
        }
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.escaped {
            write!(f, "\\{} ", self.text)
        } else {
            f.write_str(&self.text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real(text: &str) -> Expr {
        Expr {
            kind: ExprKind::Real(text.to_string()),
            site: Site::at(Span::new(0, 0, 0)),
        }
    }

    fn binary(op: BinaryOp, left: Expr, right: Expr) -> Expr {
        Expr {
            kind: ExprKind::Binary(op, Box::new(left), Box::new(right)),
            site: Site::at(Span::new(0, 0, 0)),
        }
    }

    fn ident(text: &str) -> Expr {
        Expr {
            kind: ExprKind::Ident(Name::new(text, Site::at(Span::new(0, 0, 0)))),
            site: Site::at(Span::new(0, 0, 0)),
        }
    }

    #[test]
    fn a_site_in_one_file_has_a_span_and_one_across_files_has_none() {
        let same = Site {
            start: Span::new(1, 10, 12),
            end: Span::new(1, 40, 41),
            invocation: None,
        };
        assert_eq!(same.span(), Some(Span::new(1, 10, 41)));
        let other = Site {
            start: Span::new(1, 10, 12),
            end: Span::new(2, 0, 1),
            invocation: None,
        };
        assert_eq!(other.span(), None);
    }

    #[test]
    fn an_expression_prints_with_the_parentheses_its_binding_needs() {
        let a = || ident("a");
        let b = || ident("b");
        let c = || ident("c");
        let sum = binary(BinaryOp::Add, a(), b());
        assert_eq!(sum.to_string(), "a + b");
        assert_eq!(
            binary(BinaryOp::Multiply, sum.clone(), c()).to_string(),
            "(a + b) * c"
        );
        assert_eq!(
            binary(BinaryOp::Multiply, a(), sum.clone()).to_string(),
            "a * (a + b)"
        );
        assert_eq!(
            binary(BinaryOp::Subtract, a(), sum).to_string(),
            "a - (a + b)"
        );
        assert_eq!(
            binary(
                BinaryOp::Subtract,
                binary(BinaryOp::Subtract, a(), b()),
                c()
            )
            .to_string(),
            "a - b - c"
        );
        let power = binary(BinaryOp::Power, a(), b());
        assert_eq!(
            Expr {
                kind: ExprKind::Unary(UnaryOp::Minus, Box::new(power.clone())),
                site: Site::at(Span::new(0, 0, 0)),
            }
            .to_string(),
            "-(a ** b)",
            "a unary operator binds tighter than ** in the LRM"
        );
        assert_eq!(
            binary(BinaryOp::Multiply, real("1.0k"), power).to_string(),
            "1.0k * a ** b"
        );
        assert_eq!(
            Expr {
                kind: ExprKind::Paren(Box::new(a())),
                site: Site::at(Span::new(0, 0, 0)),
            }
            .to_string(),
            "(a)",
            "a parenthesised expression keeps its parentheses"
        );
        let call = |name: &str| Expr {
            kind: ExprKind::Call(Box::new(Call {
                callee: Callee::Identifier(Name::new(name, Site::at(Span::new(0, 0, 0)))),
                arguments: vec![a(), b()],
            })),
            site: Site::at(Span::new(0, 0, 0)),
        };
        assert_eq!(call("V").to_string(), "V(a, b)");
        assert_eq!(
            binary(BinaryOp::Less, call("V"), call("I")).to_string(),
            "V(a, b) < I(a, b)"
        );
    }
}
