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
//! Any other one, of a voltage, `$temperature`, `$simparam`, a loop or a
//! branch flow, is free to differ between them. Two conditions are the same
//! atom when their expressions are the same. Comparisons are otherwise not
//! related to each other: nothing here knows that `x > 2` implies `x > 1`,
//! and treating them as independent can only refuse more.

use std::collections::HashMap;

use crate::ast::{BinaryOp, UnaryOp};
use crate::graph::{Function, Graph, Input, Inputs, NodeId, NodeKind, Value};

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

/// How the truth of a class of equal expressions follows from others.
#[derive(Debug, Clone, Copy)]
enum Shape {
    Atom,
    Same(u32),
    Not(u32),
    And(u32, u32),
    Or(u32, u32),
    Choice(u32, u32, u32),
}

/// Expressions that have the same value in one evaluation.
#[derive(Debug)]
struct Class {
    shape: Shape,
    /// The value is the same in every evaluation of one instance.
    fixed: bool,
    /// The value, when the expression reads no input.
    literal: Option<Value>,
    truth: Option<Formula>,
}

#[derive(Debug, Default)]
pub(crate) struct Conditions {
    decisions: Vec<Decision>,
    unique: HashMap<Decision, Formula>,
    cache: HashMap<(Formula, Formula, Formula), Formula>,
    primed: HashMap<Formula, Formula>,
    /// Which atoms are the same in both evaluations.
    fixed_atoms: Vec<bool>,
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

    /// `if f then g else h`.
    pub(crate) fn choose(&mut self, f: Formula, g: Formula, h: Formula) -> Formula {
        if [f, g, h].contains(&Formula::UNKNOWN) {
            return Formula::UNKNOWN;
        }
        match (f, g, h) {
            (Formula::TRUE, g, _) => return g,
            (Formula::FALSE, _, h) => return h,
            (_, g, h) if g == h => return g,
            (f, Formula::TRUE, Formula::FALSE) => return f,
            _ => {}
        }
        if let Some(&found) = self.cache.get(&(f, g, h)) {
            return found;
        }
        let top = self.variable(f).min(self.variable(g)).min(self.variable(h));
        let [low, high] = [false, true].map(|side| {
            let f = self.cofactor(f, top, side);
            let g = self.cofactor(g, top, side);
            let h = self.cofactor(h, top, side);
            self.choose(f, g, h)
        });
        let result = self.decide(top, low, high);
        self.cache.insert((f, g, h), result);
        result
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

    /// The same formula about another evaluation of the same instance: the
    /// fixed atoms keep their values, every other atom is renamed.
    pub(crate) fn elsewhere(&mut self, f: Formula) -> Formula {
        if matches!(f, Formula::FALSE | Formula::TRUE | Formula::UNKNOWN) {
            return f;
        }
        if let Some(&found) = self.primed.get(&f) {
            return found;
        }
        let decision = self.decisions[f.0 as usize - 2];
        let low = self.elsewhere(decision.low);
        let high = self.elsewhere(decision.high);
        // Atom `k` is variable `2k` here and `2k + 1` elsewhere, so the
        // renaming keeps the order.
        let atom = (decision.variable / 2) as usize;
        let variable = decision.variable + u32::from(!self.fixed_atoms[atom]);
        let result = self.decide(variable, low, high);
        self.primed.insert(f, result);
        result
    }

    fn atom(&mut self, fixed: bool) -> Formula {
        let variable = 2 * self.fixed_atoms.len() as u32;
        self.fixed_atoms.push(fixed);
        self.decide(variable, Formula::FALSE, Formula::TRUE)
    }

    /// A condition about which nothing is known.
    pub(crate) fn unknown_condition(&mut self) -> Formula {
        self.atom(false)
    }

    // ---- expressions ----

    /// Forgets the nodes from index `len` on, which the graph dropped.
    pub(crate) fn truncate(&mut self, len: usize) {
        self.of_node.truncate(len);
    }

    /// The formula under which the value of `node` is nonzero.
    pub(crate) fn truth(&mut self, graph: &Graph, node: NodeId) -> Formula {
        // Operands precede their readers, so index order classifies every
        // operand first, without recursion.
        for index in self.of_node.len()..=node.index() {
            let class = self.classify(graph, NodeId::from_index(index));
            self.of_node.push(class);
        }
        self.class_truth(self.of_node[node.index()])
    }

    fn class_truth(&mut self, class: u32) -> Formula {
        let index = class as usize;
        if let Some(truth) = self.classes[index].truth {
            return truth;
        }
        let truth = if let Some(value) = &self.classes[index].literal {
            if value.is_zero() {
                Formula::FALSE
            } else {
                Formula::TRUE
            }
        } else {
            match self.classes[index].shape {
                Shape::Atom => self.atom(self.classes[index].fixed),
                Shape::Same(a) => self.class_truth(a),
                Shape::Not(a) => {
                    let a = self.class_truth(a);
                    self.not(a)
                }
                Shape::And(a, b) => {
                    let (a, b) = (self.class_truth(a), self.class_truth(b));
                    self.and(a, b)
                }
                Shape::Or(a, b) => {
                    let (a, b) = (self.class_truth(a), self.class_truth(b));
                    self.or(a, b)
                }
                Shape::Choice(c, a, b) => {
                    let c = self.class_truth(c);
                    let (a, b) = (self.class_truth(a), self.class_truth(b));
                    self.choose(c, a, b)
                }
            }
        };
        self.classes[index].truth = Some(truth);
        truth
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
                shape: Shape::Atom,
                fixed: false,
                literal: None,
                truth: None,
            });
        }
        let mut fixed = !matches!(
            node.kind,
            NodeKind::Input(Input::Voltage(_) | Input::Temperature)
                | NodeKind::Simparam { .. }
                | NodeKind::SimparamAbsent { .. }
        );
        // `$vt` takes its constants from the simulator, so it is the same
        // in every evaluation and still has no value here.
        let mut literal = fixed
            && !matches!(
                node.kind,
                NodeKind::Input(_) | NodeKind::Call(Function::Vt, _)
            );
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
        let shape = match node.kind {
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
            _ => Shape::Atom,
        };
        let mut kind = node.kind.clone();
        kind.remap_operands(|operand| NodeId::from_index(class_of(operand) as usize));
        let key = format!("{:?} {kind:?}", node.ty);
        self.intern(key, || Class {
            shape,
            fixed,
            literal,
            truth: None,
        })
    }
}
