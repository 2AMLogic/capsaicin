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
//! A read that only passes the value on to the same variable, as in
//! `x = x * k`, is not checked: the new value counts as assigned where the
//! old one did, and the reads of it are checked (see `carried_reads` in
//! `lower`).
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
//! Equality and inequality are complementary. A truth value has two
//! possible values, and an integer parameter with constant range bounds
//! can only take values in those ranges. An ordered comparison with a
//! literal implies every weaker bound of the same direction on that operand.
//!
//! Models chain conditions without limit, so nothing here recurses.

use std::collections::{HashMap, HashSet};

use crate::ast::{BinaryOp, RangeKeyword, UnaryOp};
use crate::graph::{Function, Graph, Input, Inputs, NodeId, NodeKind, Type, Value};
use crate::lower::{Bound as RangeEnd, Range, RangeBound};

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
    /// May change from one iteration of a loop to the next.
    iteration_local: bool,
    bound: Option<Bound>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Reuse {
    OtherEvaluation,
    PreviousIteration,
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
    /// The value depends on a loop-carried value or result.
    iteration_local: bool,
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
            iteration_local: false,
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
    reused: HashMap<(Formula, Reuse), Formula>,
    atoms: Vec<Atom>,
    /// The atom of each bound, by operand, direction, value and strictness.
    bounds: HashMap<(u32, bool, u64, bool), Formula>,
    /// The enforced ranges of integer parameter classes.
    domains: HashMap<u32, Formula>,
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

    fn reused(&self, f: Formula, reuse: Reuse) -> Option<Formula> {
        if matches!(f, Formula::FALSE | Formula::TRUE | Formula::UNKNOWN) {
            return Some(f);
        }
        self.reused.get(&(f, reuse)).copied()
    }

    /// The same formula about another evaluation of the same instance: the
    /// fixed atoms keep their values, every other atom is renamed.
    pub(crate) fn elsewhere(&mut self, f: Formula) -> Formula {
        self.reuse(f, Reuse::OtherEvaluation)
    }

    /// Whether a formula could hold on the previous iteration, regardless
    /// of the current values of loop-carried variables.
    pub(crate) fn in_previous_iteration(&mut self, f: Formula) -> Formula {
        self.reuse(f, Reuse::PreviousIteration)
    }

    fn reuse(&mut self, f: Formula, reuse: Reuse) -> Formula {
        let mut pending = vec![f];
        while let Some(&next) = pending.last() {
            if self.reused(next, reuse).is_some() {
                pending.pop();
                continue;
            }
            let decision = self.decisions[next.0 as usize - 2];
            match (
                self.reused(decision.low, reuse),
                self.reused(decision.high, reuse),
            ) {
                (Some(low), Some(high)) => {
                    let atom = self.atoms[(decision.variable / 2) as usize];
                    let result = match reuse {
                        Reuse::OtherEvaluation => {
                            // Atom `k` is variable `2k` here and `2k + 1`
                            // elsewhere, so the renaming keeps the order.
                            let variable = decision.variable + u32::from(!atom.fixed);
                            self.decide(variable, low, high)
                        }
                        Reuse::PreviousIteration if atom.iteration_local => self.or(low, high),
                        Reuse::PreviousIteration => self.decide(decision.variable, low, high),
                    };
                    self.reused.insert((next, reuse), result);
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
        self.reused(f, reuse).expect("the last one translated")
    }

    /// Whether `f` can hold, given the parameter ranges and bound implications.
    pub(crate) fn satisfiable(&mut self, f: Formula) -> bool {
        if f == Formula::FALSE || f == Formula::UNKNOWN {
            return f != Formula::FALSE;
        }
        // The variables of `f` that bound something, by operand, direction
        // and evaluation, each with how strong its bound is.
        let mut chains = Chains::new();
        let mut seen = HashSet::new();
        let mut listed = HashSet::new();
        let mut constrained = HashSet::new();
        let mut result = f;
        let mut pending = vec![f];
        while let Some(next) = pending.pop() {
            if matches!(next, Formula::FALSE | Formula::TRUE | Formula::UNKNOWN)
                || !seen.insert(next)
            {
                continue;
            }
            let decision = self.decisions[next.0 as usize - 2];
            pending.extend([decision.low, decision.high]);
            let variable = decision.variable;
            if let Some(bound) = self.atoms[(variable / 2) as usize].bound {
                if let Some(&domain) = self.domains.get(&bound.operand) {
                    if constrained.insert(bound.operand) {
                        result = self.and(result, domain);
                        pending.push(domain);
                    }
                }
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

    fn atom(&mut self, fixed: bool, iteration_local: bool, bound: Option<Bound>) -> Formula {
        let variable = 2 * self.atoms.len() as u32;
        self.atoms.push(Atom {
            fixed,
            iteration_local,
            bound,
        });
        self.decide(variable, Formula::FALSE, Formula::TRUE)
    }

    /// A condition about which nothing is known.
    pub(crate) fn unknown_condition(&mut self) -> Formula {
        self.atom(false, true, None)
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
                    Shape::Atom => {
                        let class = &self.classes[index];
                        self.atom(class.fixed, class.iteration_local, None)
                    }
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
        let iteration_local = self.classes[bound.operand as usize].iteration_local;
        let formula = self.atom(fixed, iteration_local, Some(bound));
        self.bounds.insert(key, formula);
        formula
    }

    /// Register an integer parameter's allowed domain. Comparisons and range
    /// bounds share the predicates `parameter >= k` for integer values of
    /// `k`, so a complete case can cover the domain without enumerating it.
    pub(crate) fn integer_ranges(&mut self, graph: &Graph, input: NodeId, ranges: &[Range]) {
        self.classify_below(graph, graph.len());
        let operand = self.of_node[input.index()];
        let mut allowed = if ranges
            .iter()
            .any(|range| range.keyword == RangeKeyword::From)
        {
            Formula::FALSE
        } else {
            Formula::TRUE
        };
        let mut excluded = Formula::FALSE;
        for range in ranges {
            let Some((low, past_high)) = self.integer_interval(&range.bound) else {
                // A bound can depend on an earlier parameter or temperature.
                // Only use a domain when all its bounds are known here.
                return;
            };
            let interval = self.integer_values(operand, low, past_high);
            match range.keyword {
                RangeKeyword::From => allowed = self.or(allowed, interval),
                RangeKeyword::Exclude => excluded = self.or(excluded, interval),
            }
        }
        let included = self.not(excluded);
        let domain = self.and(allowed, included);
        self.domains.insert(operand, domain);
        let zero = self.integer_values(operand, 0.0, 1.0);
        self.classes[operand as usize].truth = Some(self.not(zero));
    }

    /// The integer bounds as a half-open interval.
    fn integer_interval(&self, range: &RangeBound) -> Option<(f64, f64)> {
        let value = |node: NodeId| {
            self.classes[self.of_node[node.index()] as usize]
                .literal
                .as_ref()
                .map(Value::to_real)
        };
        let bound = |end: &RangeEnd| match *end {
            RangeEnd::Value(node) => value(node),
            RangeEnd::NegInf => Some(f64::NEG_INFINITY),
            RangeEnd::Inf => Some(f64::INFINITY),
        };
        match range {
            RangeBound::Single(node) => {
                let at = value(*node)?;
                Some((at.ceil(), at.floor() + 1.0))
            }
            RangeBound::Interval(interval) => {
                let low = bound(&interval.low)?;
                let high = bound(&interval.high)?;
                if low >= high || low.is_nan() || high.is_nan() {
                    return None;
                }
                let low = if interval.low_included {
                    low.ceil()
                } else {
                    low.floor() + 1.0
                };
                let past_high = if interval.high_included {
                    high.floor() + 1.0
                } else {
                    high.ceil()
                };
                Some((low, past_high))
            }
        }
    }

    fn integer_values(&mut self, operand: u32, low: f64, past_high: f64) -> Formula {
        if low >= past_high || low.is_nan() || past_high.is_nan() {
            return Formula::FALSE;
        }
        let lower = self.integer_at_least(operand, low);
        let upper = self.integer_at_least(operand, past_high);
        let below = self.not(upper);
        self.and(lower, below)
    }

    fn integer_at_least(&mut self, operand: u32, at: f64) -> Formula {
        if at <= f64::from(i32::MIN) {
            Formula::TRUE
        } else if at > f64::from(i32::MAX) {
            Formula::FALSE
        } else {
            self.bound(
                true,
                Bound {
                    operand,
                    lower: true,
                    at: at + 0.0,
                    strict: false,
                },
            )
        }
    }

    fn integer_comparison(&mut self, op: BinaryOp, a: u32, b: u32) -> Option<Formula> {
        let widen = |class: u32| self.classes[class as usize].widens.unwrap_or(class);
        let (operand, literal, op) = if self.domains.contains_key(&widen(a)) {
            (widen(a), b, op)
        } else if self.domains.contains_key(&widen(b)) {
            let reversed = match op {
                BinaryOp::Greater => BinaryOp::Less,
                BinaryOp::GreaterEqual => BinaryOp::LessEqual,
                BinaryOp::Less => BinaryOp::Greater,
                BinaryOp::LessEqual => BinaryOp::GreaterEqual,
                op => op,
            };
            (widen(b), a, reversed)
        } else {
            return None;
        };
        let at = self.classes[literal as usize].literal.as_ref()?.to_real();
        let (low, past_high) = match op {
            BinaryOp::Equal | BinaryOp::NotEqual => (at.ceil(), at.floor() + 1.0),
            BinaryOp::Greater => (at.floor() + 1.0, f64::INFINITY),
            BinaryOp::GreaterEqual => (at.ceil(), f64::INFINITY),
            BinaryOp::Less => (f64::NEG_INFINITY, at.ceil()),
            BinaryOp::LessEqual => (f64::NEG_INFINITY, at.floor() + 1.0),
            _ => return None,
        };
        let matched = self.integer_values(operand, low, past_high);
        Some(if op == BinaryOp::NotEqual {
            self.not(matched)
        } else {
            matched
        })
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
            return self.intern(own, || Class {
                iteration_local: true,
                ..Class::free()
            });
        }
        if matches!(node.kind, NodeKind::Input(Input::Parameter(_))) {
            // A later declaration can reuse the input's parameter index
            // when lowering rolls back a scope.
            let own = format!("parameter {} of {}", id.index(), self.classes.len());
            return self.intern(own, || Class {
                fixed: true,
                ..Class::free()
            });
        }
        let mut fixed = !matches!(
            node.kind,
            NodeKind::Input(Input::Voltage(_) | Input::Flow(_) | Input::Temperature)
                | NodeKind::Call(Function::Vt, _)
                | NodeKind::Simparam { .. }
                | NodeKind::SimparamAbsent { .. }
        );
        let mut iteration_local = false;
        let mut literal = fixed && !matches!(node.kind, NodeKind::Input(_));
        node.kind.each_operand(|operand| {
            let class = &self.classes[class_of(operand) as usize];
            fixed &= class.fixed;
            iteration_local |= class.iteration_local;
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
        let truth = match node.kind {
            NodeKind::Binary(op, a, b) => self.integer_comparison(op, class_of(a), class_of(b)),
            _ => None,
        };
        let class_of = |operand: NodeId| self.of_node[operand.index()];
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
        let mut shape = compared.unwrap_or_else(|| match node.kind {
            NodeKind::ToReal(a) => Shape::Same(class_of(a)),
            NodeKind::Unary(UnaryOp::LogicalNot, a) => Shape::Not(class_of(a)),
            NodeKind::Binary(BinaryOp::LogicalAnd, a, b) => Shape::And(class_of(a), class_of(b)),
            NodeKind::Binary(BinaryOp::LogicalOr, a, b) => Shape::Or(class_of(a), class_of(b)),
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
        if truth.is_none() && literal.is_none() && matches!(shape, Shape::Atom) {
            if let NodeKind::Binary(op @ (BinaryOp::Equal | BinaryOp::NotEqual), a, b) = kind {
                let is_zero = |id: NodeId| {
                    self.classes[id.index()]
                        .literal
                        .as_ref()
                        .is_some_and(Value::is_zero)
                };
                let (a, b) = if a.index() <= b.index() {
                    (a, b)
                } else {
                    (b, a)
                };
                let (predicate, positive) = if is_zero(a) {
                    (b.index() as u32, op == BinaryOp::NotEqual)
                } else if is_zero(b) {
                    (a.index() as u32, op == BinaryOp::NotEqual)
                } else {
                    // The same equality atom for either operand order and
                    // either operator, including when a real operand is NaN.
                    let equal = self.intern(format!("equal {a} {b}"), || Class {
                        fixed,
                        iteration_local,
                        ..Class::free()
                    });
                    (equal, op == BinaryOp::Equal)
                };
                shape = if positive {
                    Shape::Same(predicate)
                } else {
                    Shape::Not(predicate)
                };
            }
        }
        let key = format!("{:?} {kind:?}", node.ty);
        self.intern(key, || Class {
            shape,
            fixed,
            iteration_local,
            literal,
            boolean,
            widens,
            negates,
            truth,
        })
    }
}
