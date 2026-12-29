//! Decides whether a read of a variable can see the value of an earlier
//! analog evaluation of the same instance (LRM 3.2, 5.3.2).
//!
//! A variable keeps its value from one evaluation to the next, and the
//! graph has no instance state. A read can see a retained value only if
//! there is an instance, and two evaluations of it, such that in one the
//! read is reached with no assignment before it, and in the other the
//! variable is assigned. Where no such pair exists the graph is right: a
//! path of the instance that never assigns the variable selects its
//! declaration value.
//!
//! The conditions of statements are therefore kept as boolean formulas
//! ([`Formula`], a reduced ordered binary decision diagram) over the
//! conditions the source writes. A condition that is fixed for the
//! instance, one of parameters, `$param_given`, `$port_connected`,
//! `$mfactor` and literals alone, is the same atom in both evaluations.
//! Any other one, of a voltage, `$temperature`, `$vt` (whose constants the
//! simulator supplies at each evaluation), `$simparam`, a loop or a branch
//! flow, is free to differ between them. Two conditions are the same atom
//! when their expressions are the same; every read of one branch flow is one
//! expression, negated when it runs against the branch.
//!
//! Two relations between conditions are kept. A truth value compared with a
//! literal is itself, its negation or a constant, so a selector over both
//! values is exhaustive. An ordered comparison of an expression with a
//! literal implies every weaker bound of the same direction on it. Nothing
//! else is related, and treating conditions as independent can only refuse
//! more.
//!
//! Models chain conditions without limit, so nothing here recurses.

use std::collections::{HashMap, HashSet};

use crate::ast::{BinaryOp, UnaryOp};
use crate::graph::{Function, Graph, Input, Inputs, NodeId, NodeKind, Type, Value};

/// The most decision nodes one module may build. Beyond it a formula is
/// [`Formula::UNKNOWN`], which every query takes as satisfiable.
const MAX_DECISIONS: usize = 1 << 18;

/// A boolean function of the atoms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Formula(u32);

impl Formula {
    pub(crate) const FALSE: Formula = Formula(0);
    pub(crate) const TRUE: Formula = Formula(1);
    const UNKNOWN: Formula = Formula(u32::MAX);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Decision {
    variable: u32,
    low: Formula,
    high: Formula,
}

/// `operand > at` when `lower`, else `operand < at`; `>=` or `<=` when not
/// `strict`.
#[derive(Debug, Clone, Copy)]
struct Bound {
    operand: u32,
    lower: bool,
    at: f64,
    strict: bool,
}

/// The bounds on one operand in one direction and evaluation, each as its
/// strength, its strictness and its variable.
type Chains = HashMap<(u32, bool, u32), Vec<(f64, bool, u32)>>;

/// A condition the diagram decides on.
#[derive(Debug, Clone, Copy)]
struct Atom {
    /// The same in both evaluations.
    fixed: bool,
    bound: Option<Bound>,
}

/// How the truth of a class of equal expressions follows from others.
#[derive(Debug, Clone, Copy)]
enum Shape {
    Atom,
    Same(u32),
    Not(u32),
    And(u32, u32),
    Or(u32, u32),
    Choice(u32, u32, u32),
    Bound(Bound),
}

impl Shape {
    /// The classes whose truth this one's follows from.
    fn operands(self) -> [Option<u32>; 3] {
        match self {
            Shape::Atom | Shape::Bound(_) => [None; 3],
            Shape::Same(a) | Shape::Not(a) => [Some(a), None, None],
            Shape::And(a, b) | Shape::Or(a, b) => [Some(a), Some(b), None],
            Shape::Choice(c, a, b) => [Some(c), Some(a), Some(b)],
        }
    }
}

/// Expressions that have the same value in one evaluation.
#[derive(Debug)]
struct Class {
    shape: Shape,
    /// The value is the same in every evaluation of one instance.
    fixed: bool,
    /// The value, when the expression reads no input.
    literal: Option<Value>,
    /// The value is 0 or 1.
    boolean: bool,
    /// The class this one widens to a real.
    widens: Option<u32>,
    /// The real class this one negates.
    negates: Option<u32>,
    truth: Option<Formula>,
}

impl Class {
    /// A value nothing is known about, free to change between evaluations.
    fn free() -> Class {
        Class {
            shape: Shape::Atom,
            fixed: false,
            literal: None,
            boolean: false,
            widens: None,
            negates: None,
            truth: None,
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Conditions {
    decisions: Vec<Decision>,
    unique: HashMap<Decision, Formula>,
    cache: HashMap<(Formula, Formula, Formula), Formula>,
    primed: HashMap<Formula, Formula>,
    atoms: Vec<Atom>,
    /// The atom of each bound, by operand, direction, value and strictness.
    bounds: HashMap<(u32, bool, u64, bool), Formula>,
    classes: Vec<Class>,
    interned: HashMap<String, u32>,
    /// The class of each graph node seen, by node index.
    of_node: Vec<u32>,
}

impl Conditions {
    // ---- formulas ----

    /// The top variable of a formula; the constants come after every one.
    fn variable(&self, f: Formula) -> u32 {
        match f.0 {
            0 | 1 => u32::MAX,
            n => self.decisions[n as usize - 2].variable,
        }
    }

    fn cofactor(&self, f: Formula, variable: u32, high: bool) -> Formula {
        if self.variable(f) != variable {
            return f;
        }
        let decision = self.decisions[f.0 as usize - 2];
        if high {
            decision.high
        } else {
            decision.low
        }
    }

    fn decide(&mut self, variable: u32, low: Formula, high: Formula) -> Formula {
        if low == Formula::UNKNOWN || high == Formula::UNKNOWN {
            return Formula::UNKNOWN;
        }
        if low == high {
            return low;
        }
        let decision = Decision {
            variable,
            low,
            high,
        };
        if let Some(&found) = self.unique.get(&decision) {
            return found;
        }
        if self.decisions.len() >= MAX_DECISIONS {
            return Formula::UNKNOWN;
        }
        self.decisions.push(decision);
        let formula = Formula(self.decisions.len() as u32 + 1);
        self.unique.insert(decision, formula);
        formula
    }

    /// The result of [`choose`](Self::choose) where no decision is needed.
    fn chosen(&self, f: Formula, g: Formula, h: Formula) -> Option<Formula> {
        // What holds whatever an unknown formula is comes first.
        match (f, g, h) {
            (Formula::TRUE, g, _) => Some(g),
            (Formula::FALSE, _, h) => Some(h),
            (_, g, h) if g == h => Some(g),
            (f, Formula::TRUE, Formula::FALSE) => Some(f),
            _ if [f, g, h].contains(&Formula::UNKNOWN) => Some(Formula::UNKNOWN),
            _ => self.cache.get(&(f, g, h)).copied(),
        }
    }

    /// `if f then g else h`.
    pub(crate) fn choose(&mut self, f: Formula, g: Formula, h: Formula) -> Formula {
        let mut pending = vec![(f, g, h)];
        while let Some(&(f, g, h)) = pending.last() {
            if self.chosen(f, g, h).is_some() {
                pending.pop();
                continue;
            }
            let top = self.variable(f).min(self.variable(g)).min(self.variable(h));
            let [low, high] = [false, true].map(|side| {
                (
                    self.cofactor(f, top, side),
                    self.cofactor(g, top, side),
                    self.cofactor(h, top, side),
                )
            });
            match (
                self.chosen(low.0, low.1, low.2),
                self.chosen(high.0, high.1, high.2),
            ) {
                (Some(below), Some(above)) => {
                    let result = self.decide(top, below, above);
                    self.cache.insert((f, g, h), result);
                    pending.pop();
                }
                (below, above) => {
                    if below.is_none() {
                        pending.push(low);
                    }
                    if above.is_none() {
                        pending.push(high);
                    }
                }
            }
        }
        self.chosen(f, g, h).expect("the last one decided")
    }

    pub(crate) fn not(&mut self, f: Formula) -> Formula {
        self.choose(f, Formula::FALSE, Formula::TRUE)
    }

    pub(crate) fn and(&mut self, f: Formula, g: Formula) -> Formula {
        self.choose(f, g, Formula::FALSE)
    }

    pub(crate) fn or(&mut self, f: Formula, g: Formula) -> Formula {
        self.choose(f, Formula::TRUE, g)
    }

    /// The result of [`elsewhere`](Self::elsewhere), once it is known.
    fn renamed(&self, f: Formula) -> Option<Formula> {
        if matches!(f, Formula::FALSE | Formula::TRUE | Formula::UNKNOWN) {
            return Some(f);
        }
        self.primed.get(&f).copied()
    }

    /// The same formula about another evaluation of the same instance: the
    /// fixed atoms keep their values, every other atom is renamed.
    pub(crate) fn elsewhere(&mut self, f: Formula) -> Formula {
        let mut pending = vec![f];
        while let Some(&next) = pending.last() {
            if self.renamed(next).is_some() {
                pending.pop();
                continue;
            }
            let decision = self.decisions[next.0 as usize - 2];
            match (self.renamed(decision.low), self.renamed(decision.high)) {
                (Some(low), Some(high)) => {
                    // Atom `k` is variable `2k` here and `2k + 1` elsewhere,
                    // so the renaming keeps the order.
                    let atom = self.atoms[(decision.variable / 2) as usize];
                    let variable = decision.variable + u32::from(!atom.fixed);
                    let result = self.decide(variable, low, high);
                    self.primed.insert(next, result);
                    pending.pop();
                }
                (low, high) => {
                    if low.is_none() {
                        pending.push(decision.low);
                    }
                    if high.is_none() {
                        pending.push(decision.high);
                    }
                }
            }
        }
        self.renamed(f).expect("the last one renamed")
    }

    /// Whether `f` can hold, given which bounds imply which.
    pub(crate) fn satisfiable(&mut self, f: Formula) -> bool {
        if f == Formula::FALSE || f == Formula::UNKNOWN {
            return f != Formula::FALSE;
        }
        // The variables of `f` that bound something, by operand, direction
        // and evaluation, each with how strong its bound is.
        let mut chains = Chains::new();
        let mut seen = HashSet::new();
        let mut listed = HashSet::new();
        let mut pending = vec![f];
        while let Some(next) = pending.pop() {
            if matches!(next, Formula::FALSE | Formula::TRUE) || !seen.insert(next) {
                continue;
            }
            let decision = self.decisions[next.0 as usize - 2];
            pending.extend([decision.low, decision.high]);
            let variable = decision.variable;
            if let Some(bound) = self.atoms[(variable / 2) as usize].bound {
                if listed.insert(variable) {
                    let strength = if bound.lower { bound.at } else { -bound.at };
                    chains
                        .entry((bound.operand, bound.lower, variable % 2))
                        .or_default()
                        .push((strength, bound.strict, variable));
                }
            }
        }
        let mut chains: Vec<_> = chains.into_iter().collect();
        chains.sort_unstable_by_key(|&(key, _)| key);
        let mut result = f;
        for (_, mut chain) in chains {
            // Weakest first: each one is implied by the next.
            chain.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for pair in chain.windows(2) {
                let weaker = self.decide(pair[0].2, Formula::FALSE, Formula::TRUE);
                let stronger = self.decide(pair[1].2, Formula::FALSE, Formula::TRUE);
                let implied = self.choose(stronger, weaker, Formula::TRUE);
                result = self.and(result, implied);
            }
        }
        result != Formula::FALSE
    }

    fn atom(&mut self, fixed: bool, bound: Option<Bound>) -> Formula {
        let variable = 2 * self.atoms.len() as u32;
        self.atoms.push(Atom { fixed, bound });
        self.decide(variable, Formula::FALSE, Formula::TRUE)
    }

    /// A condition about which nothing is known.
    pub(crate) fn unknown_condition(&mut self) -> Formula {
        self.atom(false, None)
    }

    // ---- expressions ----

    /// Forgets the nodes from index `len` on, which the graph dropped.
    pub(crate) fn truncate(&mut self, len: usize) {
        self.of_node.truncate(len);
    }

    /// Classifies every node below index `len`. Operands precede their
    /// readers, so index order classifies every operand first.
    fn classify_below(&mut self, graph: &Graph, len: usize) {
        for index in self.of_node.len()..len {
            let class = self.classify(graph, NodeId::from_index(index));
            self.of_node.push(class);
        }
    }

    /// Records that `node` reads the flow of `branch`, against its direction
    /// when `reversed`. One evaluation completes one equation for a branch,
    /// so all its reads are one value.
    pub(crate) fn flow_read(&mut self, graph: &Graph, node: NodeId, branch: usize, reversed: bool) {
        self.classify_below(graph, node.index());
        let mut class = self.intern(format!("flow {branch}"), Class::free);
        if reversed {
            let of = class;
            class = self.intern(format!("flow -{branch}"), || Class {
                shape: Shape::Same(of),
                negates: Some(of),
                ..Class::free()
            });
        }
        self.of_node.push(class);
    }

    /// The formula under which the value of `node` is nonzero.
    pub(crate) fn truth(&mut self, graph: &Graph, node: NodeId) -> Formula {
        self.classify_below(graph, node.index() + 1);
        self.class_truth(self.of_node[node.index()])
    }

    fn class_truth(&mut self, class: u32) -> Formula {
        // A chain of assignments is as deep as the model is long.
        let mut pending = vec![class];
        while let Some(&next) = pending.last() {
            let index = next as usize;
            if self.classes[index].truth.is_some() {
                pending.pop();
                continue;
            }
            let shape = self.classes[index].shape;
            let literal = self.classes[index].literal.as_ref().map(Value::is_zero);
            if literal.is_none() {
                let waiting = pending.len();
                // Reversed, so that atoms are made in the order written.
                for operand in shape.operands().into_iter().rev().flatten() {
                    if self.classes[operand as usize].truth.is_none() {
                        pending.push(operand);
                    }
                }
                if pending.len() > waiting {
                    continue;
                }
            }
            let of = |a: u32| self.classes[a as usize].truth.expect("an operand's truth");
            let truth = match literal {
                Some(true) => Formula::FALSE,
                Some(false) => Formula::TRUE,
                None => match shape {
                    Shape::Atom => self.atom(self.classes[index].fixed, None),
                    Shape::Bound(bound) => self.bound(self.classes[index].fixed, bound),
                    Shape::Same(a) => of(a),
                    Shape::Not(a) => {
                        let a = of(a);
                        self.not(a)
                    }
                    Shape::And(a, b) => {
                        let (a, b) = (of(a), of(b));
                        self.and(a, b)
                    }
                    Shape::Or(a, b) => {
                        let (a, b) = (of(a), of(b));
                        self.or(a, b)
                    }
                    Shape::Choice(c, a, b) => {
                        let (c, a, b) = (of(c), of(a), of(b));
                        self.choose(c, a, b)
                    }
                },
            };
            self.classes[index].truth = Some(truth);
            pending.pop();
        }
        self.classes[class as usize].truth.expect("just computed")
    }

    fn bound(&mut self, fixed: bool, bound: Bound) -> Formula {
        let key = (bound.operand, bound.lower, bound.at.to_bits(), bound.strict);
        if let Some(&found) = self.bounds.get(&key) {
            return found;
        }
        let formula = self.atom(fixed, Some(bound));
        self.bounds.insert(key, formula);
        formula
    }

    /// The shape of `a op b` for an ordered comparison with one literal side.
    fn ordered(&self, op: BinaryOp, a: u32, b: u32) -> Option<Shape> {
        let (mut lower, strict) = match op {
            BinaryOp::Greater => (true, true),
            BinaryOp::GreaterEqual => (true, false),
            BinaryOp::Less => (false, true),
            BinaryOp::LessEqual => (false, false),
            _ => return None,
        };
        let literal = |class: u32| self.classes[class as usize].literal.as_ref();
        let (mut operand, mut at) = match (literal(a), literal(b)) {
            (None, Some(value)) => (a, value.to_real()),
            (Some(value), None) => {
                lower = !lower;
                (b, value.to_real())
            }
            _ => return None,
        };
        loop {
            let class = &self.classes[operand as usize];
            if let Some(inner) = class.widens {
                operand = inner;
            } else if let Some(inner) = class.negates {
                operand = inner;
                lower = !lower;
                at = -at;
            } else {
                break;
            }
        }
        // Adding zero makes the two zeros one bound.
        (!at.is_nan()).then_some(Shape::Bound(Bound {
            operand,
            lower,
            at: at + 0.0,
            strict,
        }))
    }

    fn intern(&mut self, key: String, class: impl FnOnce() -> Class) -> u32 {
        if let Some(&found) = self.interned.get(&key) {
            return found;
        }
        let id = self.classes.len() as u32;
        self.classes.push(class());
        self.interned.insert(key, id);
        id
    }

    /// The class of a node whose operands all have one.
    fn classify(&mut self, graph: &Graph, id: NodeId) -> u32 {
        let node = graph.node(id);
        let class_of = |operand: NodeId| self.of_node[operand.index()];
        // A loop's values, and a flow read that is not yet resolved (a
        // nonconstant node with only constant operands), are each their own.
        let mut unresolved =
            !node.constant && matches!(node.kind, NodeKind::Unary(UnaryOp::Plus, _));
        if let NodeKind::Unary(_, a) = node.kind {
            unresolved &= graph.node(a).constant;
        }
        if unresolved
            || matches!(
                node.kind,
                NodeKind::Carried { .. } | NodeKind::Loop(_) | NodeKind::LoopResult { .. }
            )
        {
            let own = format!("node {} of {}", id.index(), self.classes.len());
            return self.intern(own, Class::free);
        }
        let mut fixed = !matches!(
            node.kind,
            NodeKind::Input(Input::Voltage(_) | Input::Temperature)
                | NodeKind::Call(Function::Vt, _)
                | NodeKind::Simparam { .. }
                | NodeKind::SimparamAbsent { .. }
        );
        let mut literal = fixed && !matches!(node.kind, NodeKind::Input(_));
        node.kind.each_operand(|operand| {
            let class = &self.classes[class_of(operand) as usize];
            fixed &= class.fixed;
            literal &= class.literal.is_some();
        });
        // A choice with a decided test is its arm.
        if let NodeKind::Select {
            condition,
            then,
            otherwise,
        } = node.kind
        {
            if let Some(test) = &self.classes[class_of(condition) as usize].literal {
                return class_of(if test.is_zero() { otherwise } else { then });
            }
        }
        let literal = literal
            .then(|| {
                let get = |operand: NodeId| {
                    self.classes[class_of(operand) as usize]
                        .literal
                        .as_ref()
                        .expect("a literal operand")
                };
                graph
                    .evaluate_node(node, get, &Inputs::new(&[], &[], 300.0), id)
                    .ok()
            })
            .flatten();
        let is_zero = |operand: NodeId| {
            let class = &self.classes[class_of(operand) as usize];
            class.literal.as_ref().is_some_and(Value::is_zero)
        };
        let is_boolean = |operand: NodeId| self.classes[class_of(operand) as usize].boolean;
        let boolean = match node.kind {
            NodeKind::Unary(op, _) => op == UnaryOp::LogicalNot,
            NodeKind::Binary(op, ..) => matches!(
                op,
                BinaryOp::Less
                    | BinaryOp::LessEqual
                    | BinaryOp::Greater
                    | BinaryOp::GreaterEqual
                    | BinaryOp::Equal
                    | BinaryOp::NotEqual
                    | BinaryOp::CaseEqual
                    | BinaryOp::CaseNotEqual
                    | BinaryOp::LogicalAnd
                    | BinaryOp::LogicalOr
            ),
            NodeKind::ToReal(a) => is_boolean(a),
            NodeKind::Select {
                then, otherwise, ..
            } => is_boolean(then) && is_boolean(otherwise),
            _ => false,
        } || literal.as_ref().is_some_and(|value| {
            let value = value.to_real();
            value == 0.0 || value == 1.0
        });
        // A truth value compared with a literal.
        let mut literal = literal;
        let mut compared = None;
        if let NodeKind::Binary(op @ (BinaryOp::Equal | BinaryOp::NotEqual), a, b) = node.kind {
            for (value, other) in [(a, b), (b, a)] {
                let constant = &self.classes[class_of(other) as usize].literal;
                let Some(constant) = constant.as_ref().filter(|_| is_boolean(value)) else {
                    continue;
                };
                let equal = op == BinaryOp::Equal;
                let constant = constant.to_real();
                if constant == 0.0 || constant == 1.0 {
                    compared = Some(if (constant == 1.0) == equal {
                        Shape::Same(class_of(value))
                    } else {
                        Shape::Not(class_of(value))
                    });
                } else {
                    literal = Some(Value::Integer(i32::from(!equal)));
                }
                break;
            }
        }
        let widens = match node.kind {
            NodeKind::ToReal(a) => Some(class_of(a)),
            _ => None,
        };
        // Negating the least integer wraps, which reverses no order.
        let negates = match node.kind {
            NodeKind::Unary(UnaryOp::Minus, a) if node.ty == Type::Real => Some(class_of(a)),
            _ => None,
        };
        let shape = compared.unwrap_or_else(|| match node.kind {
            NodeKind::ToReal(a) => Shape::Same(class_of(a)),
            NodeKind::Unary(UnaryOp::LogicalNot, a) => Shape::Not(class_of(a)),
            NodeKind::Binary(BinaryOp::LogicalAnd, a, b) => Shape::And(class_of(a), class_of(b)),
            NodeKind::Binary(BinaryOp::LogicalOr, a, b) => Shape::Or(class_of(a), class_of(b)),
            NodeKind::Binary(BinaryOp::NotEqual, a, b) if is_zero(b) => Shape::Same(class_of(a)),
            NodeKind::Binary(BinaryOp::Equal, a, b) if is_zero(b) => Shape::Not(class_of(a)),
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } => Shape::Choice(class_of(condition), class_of(then), class_of(otherwise)),
            NodeKind::Binary(op, a, b) => self
                .ordered(op, class_of(a), class_of(b))
                .unwrap_or(Shape::Atom),
            _ => Shape::Atom,
        });
        let mut kind = node.kind.clone();
        kind.remap_operands(|operand| NodeId::from_index(class_of(operand) as usize));
        let key = format!("{:?} {kind:?}", node.ty);
        self.intern(key, || Class {
            shape,
            fixed,
            literal,
            boolean,
            widens,
            negates,
            truth: None,
        })
    }
}
