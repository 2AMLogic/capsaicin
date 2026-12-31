//! Voltage dependence of an exponent at a singular real power. The selected
//! expression can be constant after binding even when its graph reads a
//! probe. A zero tangent alone cannot establish that constancy.

use std::collections::{HashMap, HashSet};

use crate::ast::BinaryOp;
use crate::graph::{Function, Graph, Input, NodeId, NodeKind, SimparamName, Type};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bit {
    Constant(bool),
    Test(usize),
}

pub(crate) enum Test {
    Differs(NodeId, i32),
    And(Bit, Bit),
    Or(Bit, Bit),
    Select(NodeId, Bit, Bit),
    SimparamAbsent(SimparamName),
}

/// A straight-line predicate. Shared subexpressions have one test, including
/// when the exponent is a long chain of local assignments.
#[derive(Default)]
pub(crate) struct Activity {
    pub tests: Vec<Test>,
}

impl Activity {
    fn test(&mut self, test: Test) -> Bit {
        self.tests.push(test);
        Bit::Test(self.tests.len() - 1)
    }

    fn or(&mut self, a: Bit, b: Bit) -> Bit {
        match (a, b) {
            (Bit::Constant(true), _) | (_, Bit::Constant(true)) => Bit::Constant(true),
            (Bit::Constant(false), other) | (other, Bit::Constant(false)) => other,
            _ if a == b => a,
            _ => self.test(Test::Or(a, b)),
        }
    }

    fn and(&mut self, a: Bit, b: Bit) -> Bit {
        match (a, b) {
            (Bit::Constant(false), _) | (_, Bit::Constant(false)) => Bit::Constant(false),
            (Bit::Constant(true), other) | (other, Bit::Constant(true)) => other,
            _ if a == b => a,
            _ => self.test(Test::And(a, b)),
        }
    }

    /// Can the operand differ from the value that makes the operation
    /// constant (zero for a product, one for the base of a power)?
    fn may_differ(&mut self, graph: &Graph, id: NodeId, value: i32, active: Bit) -> Bit {
        if active == Bit::Constant(true) {
            return active;
        }
        let differs = match graph.numeric_literal(id) {
            Some(x) => Bit::Constant(x != f64::from(value)),
            None => self.test(Test::Differs(id, value)),
        };
        self.or(active, differs)
    }

    /// A product can vary only when neither factor is fixed at zero.
    /// In a real power the corresponding absorbing values are base one
    /// and exponent zero.
    fn scaled(
        &mut self,
        graph: &Graph,
        a: (NodeId, Bit),
        b: (NodeId, Bit),
        fixed_base: i32,
    ) -> Bit {
        if a.1 == b.1 {
            return a.1;
        }
        let varies = self.or(a.1, b.1);
        let a_live = self.may_differ(graph, a.0, fixed_base, a.1);
        let b_live = self.may_differ(graph, b.0, 0, b.1);
        let live = self.and(a_live, b_live);
        self.and(varies, live)
    }

    /// `moving` identifies the inputs perturbed along this direction.
    pub fn exponent(graph: &Graph, root: NodeId, moving: impl Fn(Input) -> bool) -> (Self, Bit) {
        let mut plan = Self::default();
        if graph.node(root).constant {
            return (plan, Bit::Constant(false));
        }
        let mut known = HashMap::new();
        let mut stack = vec![(root, false)];
        while let Some((id, visited)) = stack.pop() {
            if known.contains_key(&id) {
                continue;
            }
            let node = graph.node(id);
            let fixed = Bit::Constant(false);
            let result = if node.constant || node.ty == Type::Integer {
                fixed
            } else {
                match &node.kind {
                    NodeKind::Input(input) => Bit::Constant(moving(*input)),
                    NodeKind::Carried { .. } | NodeKind::LoopResult { .. } => {
                        Bit::Constant(loop_reads(graph, id, &moving))
                    }
                    NodeKind::Call(Function::Floor | Function::Ceil, _) => fixed,
                    _ if !visited => {
                        stack.push((id, true));
                        node.kind.each_operand(|arg| stack.push((arg, false)));
                        continue;
                    }
                    NodeKind::Binary(op @ (BinaryOp::Multiply | BinaryOp::Power), a, b) => plan
                        .scaled(
                            graph,
                            (*a, known[a]),
                            (*b, known[b]),
                            i32::from(*op == BinaryOp::Power),
                        ),
                    NodeKind::Call(Function::Pow, args) => plan.scaled(
                        graph,
                        (args[0], known[&args[0]]),
                        (args[1], known[&args[1]]),
                        1,
                    ),
                    NodeKind::Binary(BinaryOp::Divide, a, b) => {
                        let numerator = plan.may_differ(graph, *a, 0, known[a]);
                        let denominator_term = plan.and(numerator, known[b]);
                        plan.or(known[a], denominator_term)
                    }
                    NodeKind::Binary(BinaryOp::Subtract, a, b)
                        if crate::diff::same_expression(graph, *a, *b) =>
                    {
                        fixed
                    }
                    NodeKind::Select {
                        condition,
                        then,
                        otherwise,
                    } => {
                        let (a, b) = (known[then], known[otherwise]);
                        if a == b {
                            a
                        } else {
                            plan.test(Test::Select(*condition, a, b))
                        }
                    }
                    NodeKind::Simparam { name, fallback } => match fallback {
                        Some(f) if known[f] != fixed => {
                            let absent = plan.test(Test::SimparamAbsent(name.clone()));
                            plan.and(known[f], absent)
                        }
                        _ => fixed,
                    },
                    kind => {
                        let mut any = fixed;
                        kind.each_operand(|arg| any = plan.or(any, known[&arg]));
                        any
                    }
                }
            };
            known.insert(id, result);
        }
        (plan, known[&root])
    }
}

impl Bit {
    pub(crate) fn resolve<T: Clone>(self, values: &[T], literal: impl FnOnce(bool) -> T) -> T {
        match self {
            Self::Constant(b) => literal(b),
            Self::Test(i) => values[i].clone(),
        }
    }
}

// A loop is opaque outside its body. Follow its carried edges conservatively
// without emitting references to locals outside their scope.
pub(crate) fn loop_reads(graph: &Graph, root: NodeId, moving: &impl Fn(Input) -> bool) -> bool {
    let mut seen = HashSet::new();
    let mut pending = vec![root];
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            continue;
        }
        let kind = &graph.node(id).kind;
        match kind {
            NodeKind::Input(input) if moving(*input) => return true,
            NodeKind::Carried { index } => {
                let carried = graph.nodes().iter().find_map(|node| match &node.kind {
                    NodeKind::Loop(body) => {
                        body.carried.get(*index).filter(|c| c.placeholder == id)
                    }
                    _ => None,
                });
                // An enclosing loop still being lowered has no update yet.
                let Some(carried) = carried else {
                    return true;
                };
                pending.extend([carried.initial, carried.updated]);
            }
            _ => kind.each_operand(|a| pending.push(a)),
        }
    }
    false
}
