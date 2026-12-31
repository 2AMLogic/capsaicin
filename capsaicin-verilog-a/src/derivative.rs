//! The symbolic derivative of the expression graph: the nodes that a
//! `ddx(expr, V(a))` lowers to.
//!
//! The Verilog-AMS language reference manual, version 2.4.0
//! ([`docs/sources.md`]), defines `ddx` as "the partial derivative of its
//! first argument with respect to the unknown indicated by the second
//! argument, holding all other unknowns fixed and evaluated at the current
//! operating point", computed symbolically (4.5.6). The lowering applies
//! the chain rule to the nodes of `expr` once, as a subgraph of ordinary
//! nodes: a voltage input gets its rate of change along the direction
//! that raises the potential of the probe net and holds every other net
//! fixed, which is `+1`, `-1` or nothing as the net is the first terminal,
//! the second terminal or neither, and each operation combines the
//! derivatives of its operands by the rules below. The derivative is then
//! a value like any other: the operating point evaluates it,
//! [`diff`](crate::diff) differentiates it again, so that the Jacobian of
//! a flow that reads a `ddx` is the second derivative of the expression,
//! the split follows a `ddt` through it, and the emitter writes it as plain
//! arithmetic without a rule of its own. A nested `ddx` differentiates the
//! first subgraph the same way, one order further.
//!
//! The conventions are those of the forward mode of `diff` wherever they
//! are structural, and the crate's own elsewhere:
//!
//! - An integer node has derivative zero, whatever its operands, and so
//!   has a real-valued step (`floor`, `ceil`).
//! - A node whose derivative is zero by construction contributes no node:
//!   the expression does not depend explicitly on the probe (LRM 4.5.6),
//!   as a parameter, a literal or `$temperature` does not, or the chain
//!   rule has no term to add, as `sqrt(c)` for a parameter `c` does not.
//!   Derivative nodes over literals alone are folded to a literal, and a
//!   literal zero is no node, so `V(a) - V(a)`, whose derivative is
//!   `1.0 - 1.0`, keeps derivative zero under a `sqrt`, as the forward
//!   mode keeps it.
//! - `abs`, `min` and `max` follow their equivalences of LRM 4.3.1: the
//!   derivative is that of the operand the value takes, as a `Select` on
//!   the same comparison.
//! - A `Select` keeps its condition and takes the derivative of each arm,
//!   and evaluates both only when the source expression had to (LRM 4.2.3).
//! - `pow(x, y)` is `y * x ** (y - 1)` in `x`, which is zero when `y == 0`
//!   as `x ** 0` is one for every `x`, and `x ** y * ln(x)` in `y`, which
//!   is zero at `x == 0` for `y > 0`, where the power is zero (LRM Table
//!   4-14). At `(0, 0)`, the exponent term is also zero when the
//!   exponent is fixed with respect to the probe after binding. A `Select`
//!   drops it in those cases.
//! - `ddt(x)` has the derivative `ddt(dx/da)`: the time derivative and the
//!   derivative with respect to a potential commute. The result is a `ddt`
//!   of a value that reads voltages, which the split takes as the charge
//!   of a flow and the forward mode refuses, as it refuses any `ddt`.
//! - The real remainder has no derivative here: it is `Err`, and the
//!   lowering diagnoses it where it stands.
//! - The symbolic derivative treats a completed loop as constant when
//!   none of its dependencies vary with the probe. A probe-dependent loop
//!   or a live carried value is diagnosed at the `ddx` call.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md

use std::collections::HashMap;

use crate::ast::{BinaryOp, Site, UnaryOp};
use crate::graph::{Function, Graph, Input, NodeId, NodeKind, Type};
use crate::lower::Model;

/// The symbolic derivatives built while a module lowers, by node and by
/// probe net. A subexpression that two `ddx` calls with one probe read is
/// differentiated once.
#[derive(Debug, Default, Clone)]
pub(crate) struct Derivatives {
    built: HashMap<(NodeId, usize), Option<NodeId>>,
}

pub(crate) enum DerivativeError {
    RealRemainder(NodeId),
    LoopDependency,
}

impl Derivatives {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// The derivative of `root` with respect to the potential of `net`:
    /// a node appended to the graph of `model`, or `None` when it is zero
    /// by construction. Every node built stands at `site`, the `ddx` call
    /// that asked for it.
    pub(crate) fn of(
        &mut self,
        model: &mut Model,
        root: NodeId,
        net: usize,
        site: &Site,
    ) -> Result<Option<NodeId>, DerivativeError> {
        if let Some(built) = self.built.get(&(root, net)) {
            return Ok(*built);
        }
        for index in pending(model, root, net, &self.built)? {
            let id = NodeId::from_index(index);
            let node = model.graph.node(id);
            let (kind, short_circuit) = (node.kind.clone(), node.short_circuit);
            let mut builder = Builder {
                model,
                built: &self.built,
                net,
                site,
            };
            let derivative = differentiate(&mut builder, id, &kind, short_circuit)?
                .filter(|&id| !is_zero(&builder.model.graph, id));
            self.built.insert((id, net), derivative);
        }
        Ok(self.built[&(root, net)])
    }
}

/// The operands of `root`, itself included, whose derivative along `net`
/// is not built yet, in index order: each comes after the nodes it reads,
/// so its operands are built before it. A node already built ends the
/// walk, as its operands are done. Use an explicit stack because a chain
/// of assignments can be arbitrarily deep.
fn pending(
    model: &Model,
    root: NodeId,
    net: usize,
    built: &HashMap<(NodeId, usize), Option<NodeId>>,
) -> Result<Vec<usize>, DerivativeError> {
    let graph = &model.graph;
    let mut seen = vec![false; graph.len()];
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if seen[id.index()] || built.contains_key(&(id, net)) {
            continue;
        }
        seen[id.index()] = true;
        match &graph.node(id).kind {
            NodeKind::Carried { .. } => return Err(DerivativeError::LoopDependency),
            // Check the whole loop, including what decides its iteration
            // count. Its operands are never differentiated separately.
            NodeKind::LoopResult { of, .. } => stack.push(*of),
            NodeKind::Loop(_) if loop_reads_probe(model, id, net) => {
                return Err(DerivativeError::LoopDependency);
            }
            NodeKind::Loop(_) => {}
            kind => kind.each_operand(|operand| stack.push(operand)),
        }
    }
    Ok(seen
        .into_iter()
        .enumerate()
        .filter_map(|(index, seen)| seen.then_some(index))
        .collect())
}

fn voltage_direction(model: &Model, index: usize, net: usize) -> Option<f64> {
    let voltage = &model.voltages[index];
    if voltage.plus == net {
        Some(1.0)
    } else if voltage.minus == Some(net) {
        Some(-1.0)
    } else {
        None
    }
}

/// A loop whose test, updates and checks use no voltage involving the
/// probe can be held fixed. Following a completed loop reaches the initial
/// and updated values of its placeholders. A placeholder of an enclosing
/// loop still being lowered has no graph node describing its updates yet.
fn loop_reads_probe(model: &Model, root: NodeId, net: usize) -> bool {
    crate::activity::loop_reads(
        &model.graph,
        root,
        &|input| matches!(input, Input::Voltage(i) if voltage_direction(model, i, net).is_some()),
    )
}

fn is_zero(graph: &Graph, id: NodeId) -> bool {
    matches!(graph.node(id).kind, NodeKind::Real(x) if x == 0.0)
}

/// One node being differentiated: the graph it appends to, the
/// derivatives of the lower nodes, the probe net and the site.
struct Builder<'a> {
    model: &'a mut Model,
    built: &'a HashMap<(NodeId, usize), Option<NodeId>>,
    net: usize,
    site: &'a Site,
}

impl Builder<'_> {
    /// A real node at the `ddx` call.
    fn push(&mut self, kind: NodeKind) -> NodeId {
        self.model.graph.push(kind, Type::Real, self.site.clone())
    }

    /// An integer node at the `ddx` call: a comparison that selects.
    fn push_integer(&mut self, kind: NodeKind) -> NodeId {
        self.model
            .graph
            .push(kind, Type::Integer, self.site.clone())
    }

    fn real(&mut self, value: f64) -> NodeId {
        self.model.graph.real(value, self.site.clone())
    }

    fn function(&mut self, function: Function, args: Vec<NodeId>) -> NodeId {
        self.push(NodeKind::Call(function, args))
    }

    /// The derivative of `operand`, built already.
    fn d(&self, operand: NodeId) -> Option<NodeId> {
        self.built[&(operand, self.net)]
    }

    /// A real operation over literals is folded to its literal.
    fn binary(&mut self, op: BinaryOp, a: NodeId, b: NodeId) -> NodeId {
        if let (Some(x), Some(y)) = (
            self.model.graph.numeric_literal(a),
            self.model.graph.numeric_literal(b),
        ) {
            let folded = match op {
                BinaryOp::Add => x + y,
                BinaryOp::Subtract => x - y,
                BinaryOp::Multiply => x * y,
                BinaryOp::Divide => x / y,
                BinaryOp::Power => x.powf(y),
                _ => unreachable!("a real operation"),
            };
            if folded.is_finite() {
                return self.real(folded);
            }
        }
        self.push(NodeKind::Binary(op, a, b))
    }

    /// The comparison `x op y`, which a `Select` reads.
    fn comparison(&mut self, op: BinaryOp, x: NodeId, y: NodeId) -> NodeId {
        self.push_integer(NodeKind::Binary(op, x, y))
    }

    fn negate(&mut self, a: NodeId) -> NodeId {
        match self.model.graph.numeric_literal(a) {
            Some(x) => self.real(-x),
            None => self.push(NodeKind::Unary(UnaryOp::Minus, a)),
        }
    }

    /// `a' + b'`, where a zero part adds nothing.
    fn sum(&mut self, a: Option<NodeId>, b: Option<NodeId>) -> Option<NodeId> {
        match (a, b) {
            (None, None) => None,
            (Some(only), None) | (None, Some(only)) => Some(only),
            (Some(a), Some(b)) => Some(self.binary(BinaryOp::Add, a, b)),
        }
    }

    /// `a' - b'`, where a lone second part is negated.
    fn difference(&mut self, a: Option<NodeId>, b: Option<NodeId>) -> Option<NodeId> {
        match (a, b) {
            (None, None) => None,
            (Some(only), None) => Some(only),
            (None, Some(only)) => Some(self.negate(only)),
            (Some(a), Some(b)) => Some(self.binary(BinaryOp::Subtract, a, b)),
        }
    }

    /// The choice between two derivatives on `condition`, as the forward
    /// mode takes the selected arm's.
    fn select(&mut self, condition: NodeId, then: NodeId, otherwise: NodeId) -> NodeId {
        self.push(NodeKind::Select {
            condition,
            then,
            otherwise,
        })
    }

    fn product(&mut self, a: NodeId, c: NodeId) -> Option<NodeId> {
        let derivative = match (self.d(a), self.d(c)) {
            (None, None) => return None,
            (Some(only), None) => self.binary(BinaryOp::Multiply, only, c),
            (None, Some(only)) => self.binary(BinaryOp::Multiply, only, a),
            (Some(da), Some(dc)) => {
                let in_a = self.binary(BinaryOp::Multiply, da, c);
                let in_c = self.binary(BinaryOp::Multiply, dc, a);
                self.binary(BinaryOp::Add, in_a, in_c)
            }
        };
        if let Some((base, factor)) = crate::diff::removable_power_product(&self.model.graph, a, c)
        {
            let ordinary = self.push_integer(NodeKind::Binary(BinaryOp::LogicalOr, base, factor));
            let zero = self.real(0.0);
            Some(self.select(ordinary, derivative, zero))
        } else {
            Some(derivative)
        }
    }

    fn exponent_activity(&mut self, y: NodeId, net: Option<usize>) -> NodeId {
        use crate::activity::{Activity, Bit, Test};
        let (plan, active) = Activity::exponent(&self.model.graph, y, |input| match input {
            Input::Voltage(i) => {
                net.is_none_or(|net| voltage_direction(self.model, i, net).is_some())
            }
            Input::Flow(_) => net.is_none(),
            _ => false,
        });
        if let Bit::Constant(value) = active {
            return self.push_integer(NodeKind::Integer(i32::from(value)));
        }
        let mut nodes = Vec::with_capacity(plan.tests.len());
        let no = self.push_integer(NodeKind::Integer(0));
        let yes = self.push_integer(NodeKind::Integer(1));
        let literal = |b| if b { yes } else { no };
        for test in plan.tests {
            let bit = |b: Bit| b.resolve(&nodes, literal);
            let kind = match test {
                Test::Differs(id, value) => {
                    let other = if self.model.graph.node(id).ty == Type::Integer {
                        self.push_integer(NodeKind::Integer(value))
                    } else {
                        self.real(f64::from(value))
                    };
                    NodeKind::Binary(BinaryOp::NotEqual, id, other)
                }
                Test::And(a, b) => NodeKind::Binary(BinaryOp::LogicalAnd, bit(a), bit(b)),
                Test::Or(a, b) => NodeKind::Binary(BinaryOp::LogicalOr, bit(a), bit(b)),
                Test::Select(c, a, b) => NodeKind::Select {
                    condition: c,
                    then: bit(a),
                    otherwise: bit(b),
                },
                Test::SimparamAbsent(name) => NodeKind::SimparamAbsent { name },
            };
            nodes.push(self.push_integer(kind));
        }
        active.resolve(&nodes, literal)
    }

    /// The derivative of `own = x ** y`, by the convention of this module.
    fn power(&mut self, x: NodeId, y: NodeId, own: NodeId) -> Option<NodeId> {
        let (dx, dy) = (self.d(x), self.d(y));
        let in_base = match (self.model.graph.numeric_literal(y), dx) {
            // x ** 0 is one for every x, so it has no derivative in x.
            (Some(0.0), _) | (_, None) => None,
            (Some(_), Some(dx)) => Some(self.in_base(x, y, dx)),
            (None, Some(dx)) => {
                let zero = self.real(0.0);
                let zero_exponent = self.comparison(BinaryOp::Equal, y, zero);
                let formula = self.in_base(x, y, dx);
                Some(self.select(zero_exponent, zero, formula))
            }
        };
        let in_exponent = dy.map(|dy| {
            let zero = self.real(0.0);
            let zero_base = self.comparison(BinaryOp::Equal, x, zero);
            let positive_exponent = self.comparison(BinaryOp::Greater, y, zero);
            let vanishes = self.push_integer(NodeKind::Binary(
                BinaryOp::LogicalAnd,
                zero_base,
                positive_exponent,
            ));
            let active = self.exponent_activity(y, Some(self.net));
            // At a regular base keep mixed derivatives: in d(a*b)/da the
            // coefficient b can be zero at this bias yet vary along b.
            // Only an instance-fixed guard can discard the term everywhere.
            let active = if self.model.graph.node(active).constant {
                active
            } else {
                let any_voltage = self.exponent_activity(y, None);
                let positive_base = self.comparison(BinaryOp::Greater, x, zero);
                self.push_integer(NodeKind::Select {
                    condition: positive_base,
                    then: any_voltage,
                    otherwise: active,
                })
            };
            let logarithm = self.function(Function::Ln, vec![x]);
            let formula = self.binary(BinaryOp::Multiply, own, logarithm);
            let formula = self.binary(BinaryOp::Multiply, formula, dy);
            let varying = self.select(vanishes, zero, formula);
            self.select(active, varying, zero)
        });
        self.sum(in_base, in_exponent)
    }

    /// `y * x ** (y - 1) * dx`.
    fn in_base(&mut self, x: NodeId, y: NodeId, dx: NodeId) -> NodeId {
        let one = self.real(1.0);
        let exponent = self.binary(BinaryOp::Subtract, y, one);
        let power = self.binary(BinaryOp::Power, x, exponent);
        let factor = self.binary(BinaryOp::Multiply, y, power);
        self.binary(BinaryOp::Multiply, factor, dx)
    }

    /// `sqrt((1 - x) * (1 + x))`, the root under the derivatives of asin
    /// and acos.
    fn unit_root(&mut self, x: NodeId) -> NodeId {
        let one = self.real(1.0);
        let below = self.binary(BinaryOp::Subtract, one, x);
        let above = self.binary(BinaryOp::Add, one, x);
        let product = self.binary(BinaryOp::Multiply, below, above);
        self.function(Function::Sqrt, vec![product])
    }

    /// The derivative of a mathematical function, of one argument `x` or
    /// of two, `x` and `y`: `None` when no argument has a derivative.
    fn call(&mut self, function: Function, args: &[NodeId], own: NodeId) -> Option<NodeId> {
        let x = args[0];
        let dx = self.d(x);
        let (y, dy) = (args.get(1).copied(), args.get(1).and_then(|&y| self.d(y)));
        // Only min, max, pow, atan2 and hypot can vary in y alone; every
        // other function is differentiated no further without dx.
        if dx.is_none()
            && !matches!(
                function,
                Function::Min | Function::Max | Function::Pow | Function::Atan2 | Function::Hypot
            )
        {
            return None;
        }
        // The partial factor of a one-argument function, which a zero
        // derivative leaves out.
        let product =
            |b: &mut Self, partial: NodeId| dx.map(|dx| b.binary(BinaryOp::Multiply, dx, partial));
        let quotient =
            |b: &mut Self, divisor: NodeId| dx.map(|dx| b.binary(BinaryOp::Divide, dx, divisor));
        Some(match function {
            Function::Abs => {
                // `(x > 0) ? x : -x` (LRM 4.3.1): the derivative of the arm.
                let zero = self.real(0.0);
                let positive = self.comparison(BinaryOp::Greater, x, zero);
                let dx = dx?;
                let negative = self.negate(dx);
                self.select(positive, dx, negative)
            }
            Function::Min | Function::Max => {
                // `(x < y) ? x : y`, or `>` for max (LRM 4.3.1).
                let y = y?;
                if dx.is_none() && dy.is_none() {
                    return None;
                }
                let order = if function == Function::Min {
                    BinaryOp::Less
                } else {
                    BinaryOp::Greater
                };
                let chosen = self.comparison(order, x, y);
                let zero = self.real(0.0);
                self.select(chosen, dx.unwrap_or(zero), dy.unwrap_or(zero))
            }
            Function::Pow => return self.power(x, y?, own),
            Function::Floor | Function::Ceil => return None,
            Function::Ln => quotient(self, x)?,
            Function::Log10 => {
                let over = quotient(self, x)?;
                let base = self.real(std::f64::consts::LN_10);
                self.binary(BinaryOp::Divide, over, base)
            }
            Function::Exp => product(self, own)?,
            Function::Sqrt => {
                let two = self.real(2.0);
                let root = self.binary(BinaryOp::Multiply, two, own);
                quotient(self, root)?
            }
            // `$vt(1.0)` is `k / q`, the rate of the thermal voltage.
            Function::Vt => {
                let one = self.real(1.0);
                let rate = self.function(Function::Vt, vec![one]);
                product(self, rate)?
            }
            Function::Sin => {
                let cosine = self.function(Function::Cos, vec![x]);
                product(self, cosine)?
            }
            Function::Cos => {
                let sine = self.function(Function::Sin, vec![x]);
                let negative = self.negate(sine);
                product(self, negative)?
            }
            Function::Tan => {
                let square = self.binary(BinaryOp::Multiply, own, own);
                let one = self.real(1.0);
                let secant = self.binary(BinaryOp::Add, one, square);
                product(self, secant)?
            }
            Function::Asin => {
                let root = self.unit_root(x);
                quotient(self, root)?
            }
            Function::Acos => {
                let root = self.unit_root(x);
                let quotient = quotient(self, root)?;
                self.negate(quotient)
            }
            Function::Atan => {
                let square = self.binary(BinaryOp::Multiply, x, x);
                let one = self.real(1.0);
                let radius = self.binary(BinaryOp::Add, one, square);
                quotient(self, radius)?
            }
            // `(dx * y - dy * x) / (x * x + y * y)`.
            Function::Atan2 => {
                let y = y?;
                let in_x = dx.map(|dx| self.binary(BinaryOp::Multiply, dx, y));
                let in_y = dy.map(|dy| self.binary(BinaryOp::Multiply, dy, x));
                let numerator = self.difference(in_x, in_y)?;
                let square_x = self.binary(BinaryOp::Multiply, x, x);
                let square_y = self.binary(BinaryOp::Multiply, y, y);
                let radius = self.binary(BinaryOp::Add, square_x, square_y);
                self.binary(BinaryOp::Divide, numerator, radius)
            }
            // `(dx * x + dy * y) / hypot(x, y)`.
            Function::Hypot => {
                let y = y?;
                let in_x = dx.map(|dx| self.binary(BinaryOp::Multiply, dx, x));
                let in_y = dy.map(|dy| self.binary(BinaryOp::Multiply, dy, y));
                let numerator = self.sum(in_x, in_y)?;
                self.binary(BinaryOp::Divide, numerator, own)
            }
            Function::Sinh => {
                let cosine = self.function(Function::Cosh, vec![x]);
                product(self, cosine)?
            }
            Function::Cosh => {
                let sine = self.function(Function::Sinh, vec![x]);
                product(self, sine)?
            }
            Function::Tanh => {
                // sech^2, not 1 - tanh^2, which cancels to zero.
                let cosine = self.function(Function::Cosh, vec![x]);
                let over = quotient(self, cosine)?;
                self.binary(BinaryOp::Divide, over, cosine)
            }
            Function::Asinh => {
                let one = self.real(1.0);
                let radius = self.function(Function::Hypot, vec![x, one]);
                quotient(self, radius)?
            }
            Function::Acosh => {
                let one = self.real(1.0);
                let below = self.binary(BinaryOp::Subtract, x, one);
                let above = self.binary(BinaryOp::Add, x, one);
                let below = self.function(Function::Sqrt, vec![below]);
                let above = self.function(Function::Sqrt, vec![above]);
                let root = self.binary(BinaryOp::Multiply, below, above);
                quotient(self, root)?
            }
            Function::Atanh => {
                let one = self.real(1.0);
                let below = self.binary(BinaryOp::Subtract, one, x);
                let above = self.binary(BinaryOp::Add, one, x);
                let root = self.binary(BinaryOp::Multiply, below, above);
                quotient(self, root)?
            }
        })
    }
}

/// The derivative of the real node `id` of kind `kind`. A `Select` skips
/// its operands as the source expression lets it, `short_circuit`. An
/// integer node has derivative zero.
fn differentiate(
    b: &mut Builder<'_>,
    id: NodeId,
    kind: &NodeKind,
    short_circuit: bool,
) -> Result<Option<NodeId>, DerivativeError> {
    if b.model.graph.node(id).ty == Type::Integer {
        return Ok(None);
    }
    Ok(match kind {
        // Raising the probe net changes a voltage input by the sign of the
        // terminal the net is.
        NodeKind::Input(Input::Voltage(index)) => {
            voltage_direction(b.model, *index, b.net).map(|direction| b.real(direction))
        }
        NodeKind::Input(_) | NodeKind::Integer(_) | NodeKind::Real(_) | NodeKind::ToInteger(_) => {
            None
        }
        NodeKind::SimparamAbsent { .. } => None,
        // A supplied simulation parameter does not vary with the potential;
        // otherwise the fallback does.
        NodeKind::Simparam { name, fallback } => fallback.and_then(|f| b.d(f)).map(|slope| {
            let absent = b.push_integer(NodeKind::SimparamAbsent { name: name.clone() });
            let zero = b.real(0.0);
            b.select(absent, slope, zero)
        }),
        NodeKind::ToReal(a) => b.d(*a),
        NodeKind::Unary(UnaryOp::Plus, a) => b.d(*a),
        NodeKind::Unary(UnaryOp::Minus, a) => b.d(*a).map(|a| b.negate(a)),
        NodeKind::Unary(..) => None,
        NodeKind::NetSum(terms) => {
            let parts: Vec<_> = terms.iter().filter_map(|&term| b.d(term)).collect();
            b.model.graph.net_sum(parts, b.site)
        }
        NodeKind::Binary(BinaryOp::Add, a, c) => b.sum(b.d(*a), b.d(*c)),
        NodeKind::Binary(BinaryOp::Subtract, a, c) => b.difference(b.d(*a), b.d(*c)),
        NodeKind::Binary(BinaryOp::Multiply, a, c) => b.product(*a, *c),
        NodeKind::Binary(BinaryOp::Divide, a, c) => match (b.d(*a), b.d(*c)) {
            (None, None) => None,
            (Some(only), None) => Some(b.binary(BinaryOp::Divide, only, *c)),
            // (a' * c - c' * a) / (c * c): the original operands, not the
            // rounded quotient.
            (da, Some(dc)) => {
                let in_a = da.map(|da| b.binary(BinaryOp::Multiply, da, *c));
                let in_c = b.binary(BinaryOp::Multiply, dc, *a);
                let Some(numerator) = b.difference(in_a, Some(in_c)) else {
                    return Ok(None);
                };
                let divisor = b.binary(BinaryOp::Multiply, *c, *c);
                Some(b.binary(BinaryOp::Divide, numerator, divisor))
            }
        },
        NodeKind::Binary(BinaryOp::Power, a, c) => b.power(*a, *c, id),
        // Its derivative at a wrap is not a chain-rule expression.
        NodeKind::Binary(BinaryOp::Modulo, ..) => return Err(DerivativeError::RealRemainder(id)),
        NodeKind::Binary(..) => None,
        NodeKind::Call(Function::Pow, args) => b.power(args[0], args[1], id),
        NodeKind::Call(function, args) => b.call(*function, args, id),
        NodeKind::Select {
            condition,
            then,
            otherwise,
        } => {
            let (then, otherwise) = (b.d(*then), b.d(*otherwise));
            match (then, otherwise) {
                (None, None) => None,
                (then, otherwise) => {
                    let zero = b.real(0.0);
                    let select =
                        b.select(*condition, then.unwrap_or(zero), otherwise.unwrap_or(zero));
                    if !short_circuit {
                        b.model.graph.require_all_operands(select);
                    }
                    Some(select)
                }
            }
        }
        // ddt(x)' is ddt(x'): the two derivatives commute.
        NodeKind::Ddt(a) => b.d(*a).map(|a| b.push(NodeKind::Ddt(a))),
        NodeKind::Loop(_) | NodeKind::LoopResult { .. } => None,
        NodeKind::Carried { .. } => {
            unreachable!("the operand walk rejects live carried values")
        }
    })
}
