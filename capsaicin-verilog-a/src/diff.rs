//! Automatic differentiation of the expression graph and of a lowered
//! model: the forward-mode derivative of every node with respect to the
//! voltage inputs, the split of each flow into a resistive part and a
//! charge, and the Jacobian of the flows and of the net currents.
//!
//! [Forward mode](Graph::tangents) takes one direction, a rate of change
//! for each voltage input, and gives every real node its derivative along
//! that direction next to its value, by the chain rule over its operands.
//! The conventions are the crate's own except where they cite the
//! Verilog-AMS language reference manual, version 2.4.0 ([`docs/sources.md`]):
//!
//! - An integer node has derivative zero, whatever its operands: a
//!   comparison, a logical or a bitwise operation, `abs`, `min` and `max`
//!   over integers, and a conversion by [`ToInteger`](NodeKind::ToInteger).
//!   An integer depends on the voltages only through step functions, and
//!   [`ToReal`](NodeKind::ToReal) passes the zero on. `floor` and `ceil`
//!   are real-valued steps and have derivative zero too.
//! - A [`Select`](NodeKind::Select) has the derivative of the arm its
//!   condition selects, the arm the value takes. `abs`, `min` and `max`
//!   follow their equivalences of LRM 4.3.1 at the discontinuity, `(x > 0)
//!   ? x : -x`, `(x < y) ? x : y` and `(x > y) ? x : y`: at zero, and on a
//!   tie, it is the negation or the second operand that supplies it.
//! - `x ** 0` has derivative zero in `x`, and `0 ** y` has none at `y = 0`,
//!   where it jumps.
//! - A real remainder follows its truncated quotient. At a nonzero integral
//!   quotient, a direction that changes the ratio to first order crosses a
//!   jump and has no finite derivative. Identical operands and direct
//!   constant multiples, including `v % (v / 3.0)`, have a fixed ratio.
//!   Otherwise every nonzero component of the residual counts.
//! - A derivative is carried as a sum of components, not rounded at each
//!   node: sums, sign changes and selections keep every one, and a chain
//!   rule applies its local factor to each. A small term therefore survives
//!   the cancellation of a larger one, within a branch or between branches.
//!   A rule whose intermediate leaves the normal range rounds instead.
//! - A term of the chain rule whose operand has derivative zero is left
//!   out, so a subexpression that reads no voltage input keeps derivative
//!   zero at a singular point: `sqrt(c)` for a parameter `c` that is zero
//!   is one, and so are `pow(0.0, y)`, `acosh(1.0)` and `hypot(0.0, 0.0)`.
//!   Where an operand does vary and the function has no finite derivative
//!   there, as `sqrt(0)`, `pow(0, y)` for `0 < y < 1` or `pow(x, y)` at a
//!   negative `x` whose exponent varies, the derivative is NaN or infinity,
//!   and [`Model::jacobian`] returns [`EvalError::NonFiniteDerivative`]
//!   instead of an entry that is not a number.
//! - `pow(x, y)` is differentiated as `y * x ** (y - 1)` in `x` and as
//!   `x ** y * ln(x)` in `y`, the latter zero at `x = 0`, where the
//!   function is zero for every `y > 0` (LRM Table 4-14). `atan2` has no
//!   finite derivative at `(0, 0)` or across the negative real axis, and
//!   `hypot` none at the origin, for a varying argument.
//! - `ddt` has no derivative with respect to the voltages at an operating
//!   point: its value there is zero (LRM 4.5.3), and its derivative would
//!   be the time derivative of the derivative of its argument.
//!   Differentiating a node that reads `ddt` is [`EvalError::Ddt`]; a flow
//!   is split first.
//! - A `ddx` is lowered to the derivative of its expression as a subgraph
//!   of ordinary nodes ([`derivative`](crate::derivative)), and these
//!   rules differentiate that subgraph again: the derivative of a flow
//!   that reads a `ddx` is the second derivative of the expression, with
//!   the same conventions one order up, and a `ddt` the subgraph carries
//!   is refused as any `ddt` is.
//!
//! # The split of a flow
//!
//! A simulator stamps the resistive current and the charge of a branch
//! apart. The flow is `g + ddt(q)`, with `g` and `q` free of `ddt`, and its
//! derivative with respect to the voltages is `dg/dV + d/dt (dq/dV)`.
//! [`Model::split_flows`] writes each branch flow and each net current of a
//! model in that form. It follows a `ddt` through addition, subtraction,
//! negation, multiplication and division by a value that cannot change
//! during a simulation (a literal, a parameter or `$temperature`), and a
//! choice between such values; the lowering already confines `ddt` to a
//! conditional whose condition is constant (LRM 4.5.15). A choice on any
//! other condition is split only when both arms carry the same charge, as
//! when a guarded resistive contribution follows a `ddt`. Every other use of
//! `ddt` is a [`FlowSplitError`]: a product with a voltage, `ddt(x) *
//! ddt(y)`, the `ddt` of an expression that reads `ddt`, a function of a
//! `ddt` or a comparison on one. Nothing is dropped: the error names the
//! flow and the node that combines the `ddt`. Such a flow still has an
//! operating-point value, where `ddt` is zero. Only the flows and the nodes
//! they read are split, so an assignment that reads `ddt` in such a form
//! and that no flow reads keeps its value and does not stand in the way.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md

use std::collections::HashSet;
use std::fmt;

use crate::ast::{BinaryOp, Site, UnaryOp};
use crate::graph::{
    EvalError, Evaluation, Function, Graph, Input, Inputs, NodeId, NodeKind, SimparamName, Type,
    Value,
};
use crate::lower::{Model, OperatingPoint};
use crate::source::Span;

/// The value and the derivative of every node of a graph along one
/// direction.
#[derive(Debug, Clone, PartialEq)]
pub struct Tangents {
    /// The value of each node, as [`Graph::evaluate`] gives it.
    pub values: Vec<Value>,
    /// The derivative of each node along the direction: zero for an
    /// integer node.
    pub slopes: Vec<f64>,
}

impl Tangents {
    /// The value of node `id`.
    pub fn value(&self, id: NodeId) -> &Value {
        &self.values[id.index()]
    }

    /// The derivative of node `id` along the direction.
    pub fn slope(&self, id: NodeId) -> f64 {
        self.slopes[id.index()]
    }
}

impl Graph {
    /// The value and the derivative of every node at `inputs` along
    /// `direction`, whose entry `k` is the rate of change of voltage input
    /// `k`; an input the direction does not name does not change. Every
    /// node is evaluated, inactive arms included, as in
    /// [`Graph::evaluate`], and the derivative is taken by the conventions
    /// of this module. A graph with a `ddt` has no tangents:
    /// [`EvalError::Ddt`] names it. Differentiate the parts that
    /// [`Model::split_flows`] gives instead.
    pub fn tangents(&self, inputs: &Inputs<'_>, direction: &[f64]) -> Result<Tangents, EvalError> {
        let (values, slopes) = self.inspect(inputs, Some(direction.to_vec()))?;
        Ok(Tangents {
            values,
            slopes: slopes.iter().map(Slope::value).collect(),
        })
    }
}

/// A derivative held as an exact sum of `f64` components, so that a term
/// too small to show beside a larger one is still there when the larger one
/// cancels, in the same branch or in another. The first component is the
/// correctly rounded sum, which is what every output reports.
#[derive(Debug, Clone, Default)]
pub(crate) struct Slope {
    head: f64,
    /// The components below `head`; empty for almost every derivative.
    tail: Vec<f64>,
}

impl From<f64> for Slope {
    fn from(head: f64) -> Self {
        Slope {
            head,
            tail: Vec::new(),
        }
    }
}

impl Slope {
    /// The derivative rounded to one `f64`.
    pub(crate) fn value(&self) -> f64 {
        self.head
    }

    fn terms(&self) -> impl Iterator<Item = f64> + '_ {
        std::iter::once(self.head).chain(self.tail.iter().copied())
    }

    /// The exact sum of `terms`: round it, take the rounded part away and
    /// repeat on what is left, until nothing is.
    fn sum(mut terms: Vec<f64>) -> Self {
        let mut parts = Vec::new();
        loop {
            let part = terminal_sum(terms.iter().copied());
            if part == 0.0 {
                break;
            }
            parts.push(part);
            if !part.is_finite() {
                break;
            }
            terms.push(-part);
        }
        let mut parts = parts.into_iter();
        Slope {
            head: parts.next().unwrap_or(0.0),
            tail: parts.collect(),
        }
    }

    fn add(&self, other: &Self) -> Self {
        Self::sum(self.terms().chain(other.terms()).collect())
    }

    fn negate(&self) -> Self {
        Slope {
            head: -self.head,
            tail: self.tail.iter().map(|term| -term).collect(),
        }
    }

    /// Every component times `factor`, with the rounding error of each
    /// product.
    fn times(&self, factor: f64) -> Self {
        let mut terms = Vec::new();
        for term in self.terms() {
            let product = term * factor;
            terms.push(product);
            if product.is_normal() {
                terms.push(term.mul_add(factor, -product));
            }
        }
        Self::sum(terms)
    }

    /// Every component over `divisor`, with the part of each quotient that
    /// the remainder gives.
    fn over(&self, divisor: f64) -> Self {
        let mut terms = Vec::new();
        for term in self.terms() {
            let quotient = term / divisor;
            terms.push(quotient);
            if quotient.is_normal() && divisor.is_finite() {
                terms.push((-quotient).mul_add(divisor, term) / divisor);
            }
        }
        Self::sum(terms)
    }

    /// [`times`](Self::times), or `None` when the leading product overflows
    /// or underflows and the caller has to keep the binary scale apart.
    fn try_times(&self, factor: f64) -> Option<Self> {
        if self.head == 0.0 || (factor == 0.0 && self.head.is_finite()) {
            return Some(Self::default());
        }
        (self.head * factor).is_normal().then(|| self.times(factor))
    }

    /// `p * self + q * other` over every component, or `None` when a product
    /// leaves the normal range.
    fn try_product_sum(&self, p: f64, other: &Self, q: f64) -> Option<Self> {
        Some(self.try_times(p)?.add(&other.try_times(q)?))
    }

    /// [`over`](Self::over), or `None` when the leading quotient overflows
    /// or underflows, and for a zero divisor.
    fn try_over(&self, divisor: f64) -> Option<Self> {
        if self.head == 0.0 {
            // 0 / 0 stays with the caller, whose formula reports it.
            return (divisor != 0.0).then(Self::default);
        }
        (self.head / divisor)
            .is_normal()
            .then(|| self.over(divisor))
    }
}

/// The derivative of `node` along `direction`, from the values of its
/// operands, their derivatives, its own value `own` and the inputs, whose
/// simulation parameters decide whether a `$simparam` call reads its
/// fallback. The conventions are those of this module.
pub(crate) fn slope_node<'a, 's>(
    graph: &Graph,
    own: &Value,
    peek: impl Fn(NodeId) -> Option<&'a Value>,
    exact: impl Fn(NodeId) -> &'s Slope,
    direction: &[f64],
    inputs: &Inputs<'_>,
    id: NodeId,
) -> Result<Slope, EvalError> {
    let node = graph.node(id);
    let value = |id| peek(id).expect("evaluated operand");
    let constants = &inputs.constants;
    match &node.kind {
        NodeKind::Input(Input::Voltage(index)) => {
            return Ok(direction.get(*index).copied().unwrap_or(0.0).into());
        }
        // The flow unknowns follow the voltages in a direction.
        NodeKind::Input(Input::Flow(index)) => {
            let at = inputs.voltages.len() + index;
            return Ok(direction.get(at).copied().unwrap_or(0.0).into());
        }
        NodeKind::Ddt(_) => return Err(EvalError::Ddt(id)),
        // A loop counts its iterations, and sets the slope of each variable
        // it carries as it runs.
        NodeKind::Loop(_) => return Ok(Slope::default()),
        NodeKind::Carried { .. } | NodeKind::LoopResult { .. } => {
            unreachable!("a loop sets the slope of each variable it carries")
        }
        // A supplied simulation parameter is what the call reads, and it
        // does not vary with the voltages; otherwise the fallback does.
        NodeKind::Simparam { name, fallback } => {
            return Ok(match (supplied(name, inputs), fallback) {
                (true, _) | (false, None) => Slope::default(),
                (false, Some(fallback)) => exact(*fallback).clone(),
            });
        }
        NodeKind::Input(_)
        | NodeKind::Integer(_)
        | NodeKind::Real(_)
        | NodeKind::SimparamAbsent { .. } => return Ok(Slope::default()),
        _ => {}
    }
    if let NodeKind::Binary(BinaryOp::Multiply, a, b) = node.kind {
        if (value(a).is_zero() || value(b).is_zero())
            && removable_power_product(graph, a, b)
                .is_some_and(|(base, factor)| value(base).is_zero() && value(factor).is_zero())
        {
            return Ok(Slope::default());
        }
    }
    if let Some((a, b)) = graph.power_operands(id) {
        let (x, y) = (value(a).to_real(), value(b).to_real());
        let (base, exponent) = (exact(a), exact(b));
        let at_origin = x == 0.0 && y == 0.0;
        if at_origin || !exponent.value().is_finite() {
            let active = exponent_varies(graph, b, peek, direction, inputs);
            if at_origin {
                return Ok(if active { f64::NAN } else { 0.0 }.into());
            }
            if !active {
                return Ok(power(x, y, own.to_real(), base, &Slope::default()));
            }
        }
        return Ok(power(x, y, own.to_real(), base, exponent));
    }
    // The derivative of an operand, rounded: what a nonlinear rule reads.
    let slope = |operand: NodeId| exact(operand).value();
    // A node whose every operand has derivative zero has derivative zero,
    // whatever its own value: the chain rule has no term to add.
    let varies = {
        let mut varies = false;
        node.kind
            .each_operand(|operand| varies |= slope(operand) != 0.0);
        varies
    };
    if !varies || node.ty == Type::Integer {
        return Ok(Slope::default());
    }
    let real = |operand: NodeId| value(operand).to_real();
    // One term of the chain rule, left out when its operand does not vary.
    // The local factor applies to every component, as a constant scale does.
    let term = |operand: NodeId, partial: f64| {
        if slope(operand) == 0.0 {
            Slope::default()
        } else {
            exact(operand).times(partial)
        }
    };
    // A term written as a quotient, for a partial derivative whose
    // reciprocal can overflow or underflow although the term does not.
    let over = |operand: NodeId, divisor: f64| {
        if slope(operand) == 0.0 {
            Slope::default()
        } else {
            exact(operand).over(divisor)
        }
    };
    let pair = |a: NodeId, p: f64, b: NodeId, q: f64| exact(a).try_product_sum(p, exact(b), q);
    // The rules that are linear in the derivatives keep every component.
    let chosen = |operand: NodeId| Ok(exact(operand).clone());
    match &node.kind {
        NodeKind::ToReal(a) | NodeKind::Unary(UnaryOp::Plus, a) => return chosen(*a),
        NodeKind::Unary(UnaryOp::Minus, a) => return Ok(exact(*a).negate()),
        NodeKind::Select {
            condition,
            then,
            otherwise,
        } => {
            return chosen(if value(*condition).is_zero() {
                *otherwise
            } else {
                *then
            });
        }
        NodeKind::NetSum(terms) => {
            return Ok(Slope::sum(
                terms.iter().flat_map(|term| exact(*term).terms()).collect(),
            ));
        }
        NodeKind::Binary(BinaryOp::Add, a, b) => return Ok(exact(*a).add(exact(*b))),
        NodeKind::Binary(BinaryOp::Subtract, a, b) => {
            return Ok(exact(*a).add(&exact(*b).negate()));
        }
        NodeKind::Binary(BinaryOp::Multiply, a, b) if slope(*b) == 0.0 => {
            return Ok(exact(*a).times(real(*b)));
        }
        NodeKind::Binary(BinaryOp::Multiply, a, b) if slope(*a) == 0.0 => {
            return Ok(exact(*b).times(real(*a)));
        }
        NodeKind::Binary(BinaryOp::Divide, a, b) if slope(*b) == 0.0 => {
            return Ok(exact(*a).over(real(*b)));
        }
        NodeKind::Call(Function::Abs, args) => {
            return Ok(if real(args[0]) > 0.0 {
                exact(args[0]).clone()
            } else {
                exact(args[0]).negate()
            });
        }
        NodeKind::Call(function @ (Function::Min | Function::Max), args) => {
            let (x, y) = (real(args[0]), real(args[1]));
            let first = if *function == Function::Min {
                x < y
            } else {
                x > y
            };
            return chosen(args[usize::from(!first)]);
        }
        _ => {}
    }
    let own = own.to_real();
    let derivative = match &node.kind {
        NodeKind::Input(_)
        | NodeKind::Integer(_)
        | NodeKind::Real(_)
        | NodeKind::ToInteger(_)
        | NodeKind::Loop(_)
        | NodeKind::Carried { .. }
        | NodeKind::LoopResult { .. } => unreachable!("a constant, an integer or a loop"),
        NodeKind::Simparam { .. } | NodeKind::SimparamAbsent { .. } => {
            unreachable!("a simulation parameter is read above")
        }
        NodeKind::ToReal(_)
        | NodeKind::Unary(UnaryOp::Plus | UnaryOp::Minus, _)
        | NodeKind::Select { .. }
        | NodeKind::NetSum(_)
        | NodeKind::Binary(BinaryOp::Add | BinaryOp::Subtract, ..) => {
            unreachable!("a linear rule")
        }
        NodeKind::Unary(..) => Slope::default(),
        NodeKind::Binary(BinaryOp::Multiply, a, b) => pair(*a, real(*b), *b, real(*a))
            .unwrap_or_else(|| product_slope(real(*a), real(*b), slope(*a), slope(*b)).into()),
        NodeKind::Binary(BinaryOp::Divide, a, b) => {
            // Use the original operands: the rounded quotient can turn
            // exact cancellation into a large error after division by b.
            let b_value = real(*b);
            pair(*a, b_value, *b, -real(*a))
                .and_then(|n| n.try_over(b_value)?.try_over(b_value))
                .unwrap_or_else(|| quotient_slope(real(*a), b_value, slope(*a), slope(*b)).into())
        }
        NodeKind::Binary(BinaryOp::Modulo, a, b) => {
            let ratio = real(*a) / real(*b);
            let quotient = ratio.trunc();
            if quotient == 0.0 {
                // |x| < |y| around this point, where x % y is x. The
                // divisor's derivative, finite or not, has no part in it.
                exact(*a).clone()
            } else if ratio == quotient && fixed_ratio(graph, *a, *b, quotient, real) {
                // Cancel the common expression before subtracting singular
                // slopes or introducing a residue from a rounded division.
                Slope::default()
            } else {
                // At a wrap, x' - q * y' is y times the rate of the ratio.
                // A small, resolved term can survive cancellation of large
                // common slopes, so test the residual itself for zero.
                let residual = if slope(*b) == 0.0 {
                    exact(*a).clone()
                } else {
                    exact(*a).add(&exact(*b).times(-quotient))
                };
                if ratio == quotient && residual.value() != 0.0 {
                    f64::NAN.into()
                } else {
                    residual
                }
            }
        }
        NodeKind::Binary(BinaryOp::Power, ..) => unreachable!("real powers handled above"),
        NodeKind::Binary(..) => Slope::default(),
        NodeKind::Call(function, args) => {
            let x = real(args[0]);
            // The second argument of a function of two.
            let y = args.get(1).map_or(x, |operand| real(*operand));
            match function {
                Function::Ln => over(args[0], x),
                Function::Log10 => exact(args[0])
                    .try_over(x)
                    .and_then(|s| s.try_over(std::f64::consts::LN_10))
                    .unwrap_or_else(|| log10_slope(x, slope(args[0])).into()),
                Function::Exp => term(args[0], own),
                Function::Sqrt => over(args[0], 2.0 * own),
                Function::Floor | Function::Ceil => Slope::default(),
                Function::Abs | Function::Min | Function::Max => unreachable!("a linear rule"),
                Function::Pow => unreachable!("powers handled above"),
                Function::Sin => term(args[0], x.cos()),
                Function::Cos => term(args[0], -x.sin()),
                Function::Tan => term(args[0], 1.0 + own * own),
                Function::Asin => over(args[0], ((1.0 - x) * (1.0 + x)).sqrt()),
                Function::Acos => over(args[0], ((1.0 - x) * (1.0 + x)).sqrt()).negate(),
                Function::Atan | Function::Atan2 => {
                    // atan(x) is atan2(x, 1). Use the same squared radius
                    // for both so their slopes cancel exactly.
                    let zero = Slope::default();
                    let (y, dy) = args.get(1).map_or((1.0, &zero), |&b| (real(b), exact(b)));
                    let dx = exact(args[0]);
                    // Keep every slope component off the branch cut when
                    // the intermediate products fit. The scalar rule also
                    // handles the cut, the origin and extreme scales.
                    let radius_squared = x * x + y * y;
                    dx.try_product_sum(y, dy, -x)
                        .filter(|_| radius_squared.is_normal() && (x != 0.0 || y > 0.0))
                        .and_then(|n| n.try_over(radius_squared))
                        .unwrap_or_else(|| atan2_slope(x, y, dx.value(), dy.value()).into())
                }
                Function::Sinh => term(args[0], x.cosh()),
                Function::Cosh => term(args[0], x.sinh()),
                Function::Tanh => {
                    // sech^2, not 1 - tanh^2, which cancels to zero.
                    let c = x.cosh();
                    over(args[0], c).over(c)
                }
                Function::Asinh => over(args[0], x.hypot(1.0)),
                Function::Acosh => over(args[0], (x - 1.0).sqrt() * (x + 1.0).sqrt()),
                Function::Atanh => over(args[0], (1.0 - x) * (1.0 + x)),
                Function::Hypot => pair(args[0], x, args[1], y)
                    .and_then(|n| n.try_over(own))
                    .unwrap_or_else(|| {
                        hypot_slope(x, y, own, slope(args[0]), slope(args[1])).into()
                    }),
                Function::Vt => term(args[0], constants.boltzmann / constants.charge),
            }
        }
        NodeKind::Ddt(_) => unreachable!("a ddt has no derivative"),
    };
    Ok(derivative)
}

/// Whether the simulator supplies the named parameter.
fn supplied(name: &SimparamName, inputs: &Inputs<'_>) -> bool {
    let name = match name {
        SimparamName::Literal(name) => Some(name.as_str()),
        SimparamName::Parameter(index) => match inputs.parameters.get(*index) {
            Some(Value::String(name)) => Some(name.as_str()),
            _ => None,
        },
    };
    name.is_some_and(|name| inputs.simparams.iter().any(|found| found.name == name))
}

/// At the singularity, decide voltage dependence from the bound expression
/// before inspecting a possibly stationary or singular numerical tangent.
fn exponent_varies<'a>(
    graph: &Graph,
    y: NodeId,
    peek: impl Fn(NodeId) -> Option<&'a Value>,
    direction: &[f64],
    inputs: &Inputs<'_>,
) -> bool {
    use crate::activity::{Activity, Bit, Test};
    let (plan, active) = Activity::exponent(graph, y, |input| {
        let index = match input {
            Input::Voltage(index) => index,
            Input::Flow(index) => inputs.voltages.len() + index,
            _ => return false,
        };
        direction.get(index).is_some_and(|v| *v != 0.0)
    });
    let mut values = Vec::with_capacity(plan.tests.len());
    // Unread values belong to an unselected arm. Its predicate is
    // immaterial to the enclosing Select.
    let nonzero = |id| peek(id).is_some_and(|v| !v.is_zero());
    for test in plan.tests {
        let bit = |b: Bit| b.resolve(&values, |v| v);
        let result = match test {
            Test::Differs(id, value) => peek(id).is_some_and(|x| x.to_real() != f64::from(value)),
            Test::And(a, b) => bit(a) && bit(b),
            Test::Or(a, b) => bit(a) || bit(b),
            Test::Select(c, a, b) => bit(if nonzero(c) { a } else { b }),
            Test::SimparamAbsent(name) => !supplied(&name, inputs),
        };
        values.push(result);
    }
    active.resolve(&values, |v| v)
}

/// The derivative of the power `own = x ** y`, from its operand slopes:
/// the partials of [`power_slope`] applied to every component,
/// or `power_slope` itself when a partial or a product leaves the normal
/// range. A partial that is zero by the function, not by underflow, drops
/// its term and leaves the components of the other.
fn power(x: f64, y: f64, own: f64, base: &Slope, exponent: &Slope) -> Slope {
    let part = |slope: &Slope, zero: bool, partial: &dyn Fn() -> f64| {
        if slope.value() == 0.0 || zero {
            return Some(Slope::default());
        }
        let partial = partial();
        partial.is_normal().then(|| slope.try_times(partial))?
    };
    let (zero_in_base, zero_in_exponent) = zero_power_partials(x, y);
    let in_base = part(base, zero_in_base, &|| power_slope(x, y, own, 1.0, 0.0));
    let in_exponent = part(exponent, zero_in_exponent, &|| {
        power_slope(x, y, own, 0.0, 1.0)
    });
    match (in_base, in_exponent) {
        (Some(in_base), Some(in_exponent)) => in_base.add(&in_exponent),
        _ => power_slope(x, y, own, base.value(), exponent.value()).into(),
    }
}

/// A significand times a power of two. Keep the exponent separate until
/// the whole derivative is formed, including any division after a sum.
struct Scaled {
    significand: f64,
    exponent: i32,
}

impl Scaled {
    fn new(value: f64) -> Self {
        if value == 0.0 || !value.is_finite() {
            return Self {
                significand: value,
                exponent: 0,
            };
        }
        // Normalize subnormals exactly before reading the biased exponent.
        if value.is_subnormal() {
            let mut scaled = Self::new(value * 2.0_f64.powi(53));
            scaled.exponent -= 53;
            return scaled;
        }
        let exponent = ((value.to_bits() >> 52) & 0x7ff) as i32 - 1023;
        Self {
            significand: value * 2.0_f64.powi(-exponent),
            exponent,
        }
    }

    fn times(self, factor: f64) -> Self {
        let factor = Self::new(factor);
        Self {
            significand: self.significand * factor.significand,
            exponent: self.exponent + factor.exponent,
        }
    }

    fn divide(self, divisor: Self) -> Self {
        Self {
            significand: self.significand / divisor.significand,
            exponent: self.exponent - divisor.exponent,
        }
    }

    fn over(self, divisor: f64) -> Self {
        self.divide(Self::new(divisor))
    }

    fn value(self) -> f64 {
        if self.significand == 0.0 || !self.significand.is_finite() {
            return self.significand;
        }
        // Split the scale so even a subnormal result rounds only once.
        // Beyond these limits even the smallest cancellation residual
        // overflows, or the largest significand underflows.
        let exponent = self.exponent.clamp(-2044, 2044);
        let half = exponent / 2;
        self.significand * 2.0_f64.powi(half) * 2.0_f64.powi(exponent - half)
    }
}

/// `a*b + c*d` with a common binary scale. The first factor of each
/// chain-rule term is its slope, so omit the term when that slope is zero.
/// A finite product that is zero is omitted too: its exponent says nothing
/// about the scale of the other term, which it would push out of range.
fn product_sum(a: f64, b: f64, c: f64, d: f64) -> Scaled {
    if a == 0.0 || (b == 0.0 && a.is_finite()) {
        return Scaled::new(c).times(d);
    }
    if c == 0.0 || (d == 0.0 && c.is_finite()) {
        return Scaled::new(a).times(b);
    }
    let [a, b, c, d] = [a, b, c, d].map(Scaled::new);
    let left = a.exponent + b.exponent;
    let right = c.exponent + d.exponent;
    let exponent = left.max(right);
    let a = a.significand * 2.0_f64.powi(left - exponent);
    let c = c.significand * 2.0_f64.powi(right - exponent);
    // Fuse the first product with the rounded second product, then add
    // back the second product's rounding error. In particular, equal
    // products cancel exactly and a small residual survives subtraction.
    let second = c * d.significand;
    let error = c.mul_add(d.significand, -second);
    let sum = a.mul_add(b.significand, second);
    Scaled {
        significand: sum + error,
        exponent,
    }
}

/// The directional derivative of `x * y`. Combine the two products before
/// restoring their scale so even overflowing terms can cancel.
pub fn product_slope(x: f64, y: f64, dx: f64, dy: f64) -> f64 {
    if dx == 0.0 && dy == 0.0 {
        return 0.0;
    }
    product_sum(dx, y, dy, x).value()
}

/// The directional derivative of `x / y`. Keep the scale of the
/// numerator through both divisions without forming `y * y`.
pub fn quotient_slope(x: f64, y: f64, dx: f64, dy: f64) -> f64 {
    if dy == 0.0 {
        return if dx == 0.0 { 0.0 } else { dx / y };
    }
    product_sum(dx, y, -dy, x).over(y).over(y).value()
}

/// The directional derivative of the base-ten logarithm. The intermediate
/// `dx / x` can overflow even when division by `ln(10)` brings it into range.
pub fn log10_slope(x: f64, dx: f64) -> f64 {
    if dx == 0.0 {
        return 0.0;
    }
    Scaled::new(dx)
        .over(x)
        .over(std::f64::consts::LN_10)
        .value()
}

/// The directional derivative of `radius = hypot(x, y)` for argument
/// slopes `dx` and `dy`. Keep the binary scale of `dx*x + dy*y` through
/// division by the radius, so the intermediate products can exceed the
/// range of an `f64` in either direction. At the origin a varying
/// argument gives 0/0, while two constant arguments have zero slope.
pub fn hypot_slope(x: f64, y: f64, radius: f64, dx: f64, dy: f64) -> f64 {
    if dx == 0.0 && dy == 0.0 {
        return 0.0;
    }
    product_sum(dx, x, dy, y).over(radius).value()
}

/// The directional derivative of `atan2(x, y)`, with `x` the ordinate.
/// A stationary pair has zero slope even at the origin. A direction that
/// varies at the origin or crosses the negative real axis has no finite
/// derivative. Elsewhere the slope is `(dx*y - dy*x) / (x² + y²)`.
pub fn atan2_slope(x: f64, y: f64, dx: f64, dy: f64) -> f64 {
    if dx == 0.0 && dy == 0.0 {
        return 0.0;
    }
    if x == 0.0 && y < 0.0 && dx != 0.0 {
        return f64::NAN;
    }
    product_sum(dx, y, -dy, x)
        .divide(product_sum(x, x, y, y))
        .value()
}

/// From this magnitude on every `f64` is an even integer, and `y - 1.0` can
/// round back to one.
const EVEN_FROM: f64 = (1_u64 << f64::MANTISSA_DIGITS) as f64;

/// The partials in the base and exponent that vanish algebraically.
/// These terms can be dropped even for a singular incoming slope.
fn zero_power_partials(x: f64, y: f64) -> (bool, bool) {
    (
        y == 0.0 || (x == 0.0 && y > 1.0),
        x == 1.0 || (x == 0.0 && y > 0.0),
    )
}

/// The derivative of `x ** y` (LRM Table 4-14): `y * x ** (y - 1)` in the
/// base and `x ** y * ln(x)` in the exponent, which is zero at `x = 0`,
/// where the power is zero for every positive exponent. `x ** 0` is one for
/// every `x`, so it has derivative zero in the base. At `x = 0` and `y = 0`
/// a nonzero exponent tangent crosses a jump and gives NaN. At a zero
/// tangent the caller must determine whether the exponent is fixed.
pub fn power_slope(x: f64, y: f64, own: f64, dx: f64, dy: f64) -> f64 {
    let (zero_in_base, zero_in_exponent) = zero_power_partials(x, y);
    let in_base = if dx == 0.0 || zero_in_base {
        0.0
    } else {
        let mut power = x.powf(y - 1.0);
        // A negative base takes its sign from the parity of `y - 1`, which
        // is odd for an even `y` but lost when the difference rounds.
        if x < 0.0 && y.abs() >= EVEN_FROM {
            power = -power.abs();
        }
        // If x ** (y - 1) leaves the normal range, recover it from
        // x ** y before applying the other factors.
        let power = if !power.is_normal() && x != 0.0 && own.is_normal() {
            Scaled::new(own).over(x)
        } else {
            Scaled::new(power)
        };
        power.times(y).times(dx).value()
    };
    let in_exponent = if dy == 0.0 || zero_in_exponent {
        0.0
    } else if x == 0.0 {
        if y == 0.0 {
            f64::NAN
        } else {
            0.0
        }
    } else {
        Scaled::new(own).times(x.ln()).times(dy).value()
    };
    in_base + in_exponent
}

/// A branch flow or a net current split into the two parts a simulator
/// stamps apart: the flow is `resistive + ddt(charge)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowParts {
    /// The resistive current: the part of the flow that reads no `ddt`.
    /// `None` when that part is zero.
    pub resistive: Option<NodeId>,
    /// The charge, whose time derivative is the rest of the flow. `None`
    /// when the flow reads no `ddt`.
    pub charge: Option<NodeId>,
}

/// Why a flow cannot be written as a resistive part plus the `ddt` of a
/// charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowSplitError {
    /// The flow: a node of the graph.
    pub flow: NodeId,
    /// The `ddt` whose argument reads `ddt`, or the node that combines a
    /// `ddt` with an operation the split cannot take apart.
    pub at: NodeId,
    /// Where `at` was written.
    pub span: Span,
}

impl std::error::Error for FlowSplitError {}

impl fmt::Display for FlowSplitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the flow at {} reads ddt at {} in a form that is not a sum of a resistive current, constant scales and sign changes (source file {}, byte {}), so it has no resistive part and charge",
            self.flow, self.at, self.span.file, self.span.start
        )
    }
}

/// A branch or net's charge at the operating point and the derivatives of
/// both flow parts with respect to every voltage input.
#[derive(Debug, Clone, PartialEq)]
pub struct FlowJacobian {
    /// The value of the selected charge (coulombs for an electrical
    /// current), zero for a purely resistive flow.
    pub charge_value: f64,
    /// `resistive[k]` is the derivative of the resistive part with respect
    /// to voltage input `k` ([`Model::voltages`](Model::voltages)), then to
    /// each flow unknown ([`Model::unknowns`](Model::unknowns)); all zero
    /// when the flow has no resistive part.
    pub resistive: Vec<f64>,
    /// `charge[k]` is the derivative of the charge with respect to voltage
    /// input `k`; all zero when the flow reads no `ddt`.
    pub charge: Vec<f64>,
}

/// The flows and the net currents of a model at one operating point, with
/// their derivatives with respect to the voltage inputs and with respect to
/// the potential of each net.
#[derive(Debug, Clone, PartialEq)]
pub struct Jacobian {
    /// The operating point the derivatives are taken at, as
    /// [`Model::operating_point`] gives it: `ddt` is zero there.
    pub point: OperatingPoint,
    /// For each branch, in the order of [`Model::flows`](Model::flows), the
    /// derivative of its resistive part and of its charge with respect to
    /// each voltage input; `None` where nothing contributes to the branch.
    pub flows: Vec<Option<FlowJacobian>>,
    /// For each net, in the order of [`Model::currents`](Model::currents),
    /// the derivative of the resistive part and of the charge of the
    /// current out of it; `None` where no flow touches the net.
    pub currents: Vec<Option<FlowJacobian>>,
    /// For each of [`Model::unknowns`](Model::unknowns), the derivatives of
    /// the resistive part and of the charge of its equation.
    pub residuals: Vec<Option<FlowJacobian>>,
    /// `conductance[i][j]` is the derivative of the resistive current out
    /// of net `i` with respect to the potential of net `j`, with the
    /// potential of ground fixed at zero. The rows and columns after the
    /// nets are those of the flow unknowns: a row is an equation and a
    /// column a flow.
    pub conductance: Vec<Vec<f64>>,
    /// `capacitance[i][j]` is the derivative of the charge out of net `i`
    /// with respect to the potential of net `j`.
    pub capacitance: Vec<Vec<f64>>,
}

/// Why a model has no Jacobian at an operating point.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum JacobianError {
    /// A flow combines `ddt` with what the split cannot take apart.
    Split(FlowSplitError),
    /// The operating point has no value, or a derivative is not finite.
    Evaluation(EvalError),
}

impl From<FlowSplitError> for JacobianError {
    fn from(error: FlowSplitError) -> Self {
        JacobianError::Split(error)
    }
}

impl From<EvalError> for JacobianError {
    fn from(error: EvalError) -> Self {
        JacobianError::Evaluation(error)
    }
}

impl std::error::Error for JacobianError {}

impl fmt::Display for JacobianError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JacobianError::Split(error) => write!(f, "{error}"),
            JacobianError::Evaluation(error) => write!(f, "{error}"),
        }
    }
}

impl Graph {
    /// Split the roots that have no parts yet. Node IDs belong to this
    /// graph, and appending nodes preserves previously computed parts.
    fn split_roots(&mut self, roots: impl Iterator<Item = NodeId>) -> Result<(), FlowSplitError> {
        let missing: Vec<_> = roots
            .filter(|id| !self.split_parts.contains_key(id))
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        let len = self.len();
        let reads = self.reads_ddt();
        let operands = self.reachable(missing.iter().copied());
        // The parts of each node, or the node that stops its split.
        let zero = FlowParts {
            resistive: None,
            charge: None,
        };
        let mut parts = vec![Ok(zero); len];
        // Nodes come after the nodes they read, so each part is known
        // before the node that combines it. Restrict the split to the
        // branch and net roots and their operands.
        for index in 0..len {
            if !operands[index] {
                continue;
            }
            let id = NodeId::from_index(index);
            parts[index] = if let Some(&known) = self.split_parts.get(&id) {
                Ok(known)
            } else if reads[index] {
                split_node(self, &reads, &parts, id)
            } else {
                Ok(FlowParts {
                    resistive: Some(id),
                    charge: None,
                })
            };
        }
        for flow in missing {
            if let Err(at) = parts[flow.index()] {
                self.truncate(len);
                return Err(FlowSplitError {
                    flow,
                    at,
                    span: self.node(at).site.start,
                });
            }
        }
        // Publish only after every root succeeded, so cached IDs always
        // refer to nodes retained in this graph.
        for (index, used) in operands.into_iter().enumerate() {
            if used {
                let split = parts[index].expect("operand of a successfully split flow");
                self.split_parts.insert(NodeId::from_index(index), split);
            }
        }
        Ok(())
    }
}

impl Model {
    /// Writes each branch flow, each net current and each unknown's equation as `resistive + ddt(charge)`
    /// and refreshes [`Model::flow_parts`] and [`Model::current_parts`] from
    /// the current roots. The graph reuses parts it already holds. The split
    /// follows a `ddt` through the operations in this module's documentation.
    /// A flow that uses `ddt` in any other way is a [`FlowSplitError`], and
    /// both output lists are empty on error.
    pub fn split_flows(&mut self) -> Result<(), FlowSplitError> {
        self.flow_parts.clear();
        self.current_parts.clear();
        self.residual_parts.clear();
        let residuals = self.unknowns.iter().map(|unknown| unknown.residual);
        self.graph.split_roots(
            (self.flows.iter().chain(&self.currents).flatten().copied()).chain(residuals),
        )?;
        let parts = |root: &Option<NodeId>| root.map(|id| self.graph.split_parts[&id]);
        self.flow_parts.extend(self.flows.iter().map(parts));
        self.current_parts.extend(self.currents.iter().map(parts));
        let residuals = self.unknowns.iter();
        self.residual_parts
            .extend(residuals.map(|unknown| parts(&Some(unknown.residual))));
        Ok(())
    }

    /// The flows and the net currents of the model at `inputs` with their
    /// derivatives: [`Model::operating_point`] first, with the same errors,
    /// then the derivative of the resistive part and of the charge of each
    /// flow and current with respect to every voltage input, and the
    /// terminal Jacobian over the nets that follows from it. The split runs
    /// first. The charges, which the operating point does not read, must be
    /// finite too: [`EvalError::NonFiniteCharge`] is at the charge of the
    /// flow or current that is not. A derivative that is NaN or infinity is
    /// [`EvalError::NonFiniteDerivative`] at the part of the flow, so no
    /// entry that is not a number is returned.
    pub fn jacobian(&mut self, inputs: &Inputs<'_>) -> Result<Jacobian, JacobianError> {
        self.split_flows()?;
        let point = self.operating_point(inputs)?;
        let (mut flows, mut currents, mut residuals) = {
            let mut evaluation = self.graph.evaluation();
            (
                self.parts_at(&self.flow_parts, &mut evaluation, inputs)?,
                self.parts_at(&self.current_parts, &mut evaluation, inputs)?,
                self.parts_at(&self.residual_parts, &mut evaluation, inputs)?,
            )
        };
        let voltages = self.voltages.len();
        let variables = voltages + self.unknowns.len();
        for k in 0..variables {
            let mut direction = vec![0.0; variables];
            direction[k] = 1.0;
            let mut evaluation = self.graph.differentiation(direction);
            for (parts, jacobians) in [
                (&self.flow_parts, &mut flows),
                (&self.current_parts, &mut currents),
                (&self.residual_parts, &mut residuals),
            ] {
                for (parts, jacobian) in parts.iter().zip(jacobians.iter_mut()) {
                    let (Some(parts), Some(jacobian)) = (parts, jacobian) else {
                        continue;
                    };
                    (jacobian.resistive[k], jacobian.charge[k]) =
                        self.part_slopes(*parts, &mut evaluation, inputs)?;
                }
            }
        }
        // Moving one net changes all probes touching it together. Seed
        // those changes at the inputs so they can cancel within a branch.
        let nets = self.nets.len();
        let size = nets + self.unknowns.len();
        let mut conductance = vec![vec![0.0; size]; size];
        let mut capacitance = vec![vec![0.0; size]; size];
        for moved in 0..size {
            let direction = self
                .voltages
                .iter()
                .map(|v| f64::from(v.plus == moved) - f64::from(v.minus == Some(moved)))
                .chain((nets..size).map(|flow| f64::from(flow == moved)))
                .collect();
            let mut evaluation = self.graph.differentiation(direction);
            let rows = self.current_parts.iter().chain(&self.residual_parts);
            for (row, parts) in rows.enumerate() {
                if let Some(parts) = parts {
                    (conductance[row][moved], capacitance[row][moved]) =
                        self.part_slopes(*parts, &mut evaluation, inputs)?;
                }
            }
        }
        Ok(Jacobian {
            point,
            flows,
            currents,
            residuals,
            conductance,
            capacitance,
        })
    }

    /// Start each Jacobian with the selected charge. Reading it here also
    /// checks the charge of models with no voltage inputs to differentiate.
    fn parts_at(
        &self,
        parts: &[Option<FlowParts>],
        evaluation: &mut Evaluation<'_>,
        inputs: &Inputs<'_>,
    ) -> Result<Vec<Option<FlowJacobian>>, EvalError> {
        let mut read = |parts: FlowParts| {
            let mut charge_value = 0.0;
            if let Some(node) = parts.charge {
                charge_value = evaluation.read(node, inputs)?.to_real();
                if !charge_value.is_finite() {
                    let span = self.graph.node(node).site.start;
                    return Err(EvalError::NonFiniteCharge { node, span });
                }
            }
            Ok(FlowJacobian {
                charge_value,
                resistive: vec![0.0; self.voltages.len() + self.unknowns.len()],
                charge: vec![0.0; self.voltages.len() + self.unknowns.len()],
            })
        };
        parts
            .iter()
            .map(|part| part.map(&mut read).transpose())
            .collect()
    }

    /// The slopes of the resistive part and charge along one direction.
    fn part_slopes(
        &self,
        parts: FlowParts,
        evaluation: &mut Evaluation<'_>,
        inputs: &Inputs<'_>,
    ) -> Result<(f64, f64), EvalError> {
        let mut slope = |node: Option<NodeId>| {
            let Some(node) = node else { return Ok(0.0) };
            let value = evaluation.tangent(node, inputs)?;
            if value.is_finite() {
                Ok(value)
            } else {
                Err(EvalError::NonFiniteDerivative {
                    node,
                    span: self.graph.node(node).site.start,
                })
            }
        };
        Ok((slope(parts.resistive)?, slope(parts.charge)?))
    }
}

/// `a op b` part by part, where a zero part adds nothing; the parts of a
/// subtraction negate a lone second operand.
fn combine(graph: &mut Graph, a: FlowParts, b: FlowParts, op: BinaryOp, site: &Site) -> FlowParts {
    FlowParts {
        resistive: joined(graph, a.resistive, b.resistive, op, site),
        charge: joined(graph, a.charge, b.charge, op, site),
    }
}

fn joined(
    graph: &mut Graph,
    a: Option<NodeId>,
    b: Option<NodeId>,
    op: BinaryOp,
    site: &Site,
) -> Option<NodeId> {
    match (a, b) {
        (None, None) => None,
        (None, Some(b)) => match op {
            BinaryOp::Add => Some(b),
            _ => Some(graph.push(NodeKind::Unary(UnaryOp::Minus, b), Type::Real, site.clone())),
        },
        (Some(a), None) => Some(a),
        (Some(a), Some(b)) => {
            Some(graph.push(NodeKind::Binary(op, a, b), Type::Real, site.clone()))
        }
    }
}

fn negate(graph: &mut Graph, parts: FlowParts, site: &Site) -> FlowParts {
    FlowParts {
        resistive: negated(graph, parts.resistive, site),
        charge: negated(graph, parts.charge, site),
    }
}

fn negated(graph: &mut Graph, node: Option<NodeId>, site: &Site) -> Option<NodeId> {
    node.map(|node| {
        graph.push(
            NodeKind::Unary(UnaryOp::Minus, node),
            Type::Real,
            site.clone(),
        )
    })
}

/// `parts` scaled by the constant `factor`, by `op` (`*` or `/`), with the
/// factor written first when `factor_first`, as the source had them.
fn scaled(
    graph: &mut Graph,
    parts: FlowParts,
    factor: NodeId,
    op: BinaryOp,
    factor_first: bool,
    site: &Site,
) -> FlowParts {
    FlowParts {
        resistive: scaled_node(graph, parts.resistive, factor, op, factor_first, site),
        charge: scaled_node(graph, parts.charge, factor, op, factor_first, site),
    }
}

fn scaled_node(
    graph: &mut Graph,
    node: Option<NodeId>,
    factor: NodeId,
    op: BinaryOp,
    factor_first: bool,
    site: &Site,
) -> Option<NodeId> {
    node.map(|node| {
        let operands = if factor_first {
            (factor, node)
        } else {
            (node, factor)
        };
        graph.push(
            NodeKind::Binary(op, operands.0, operands.1),
            Type::Real,
            site.clone(),
        )
    })
}

/// The choice between two parts of one kind, where a zero part is a zero
/// literal and two zero parts are zero.
fn chosen(
    graph: &mut Graph,
    condition: NodeId,
    then: Option<NodeId>,
    otherwise: Option<NodeId>,
    site: &Site,
) -> Option<NodeId> {
    if then.is_none() && otherwise.is_none() {
        return None;
    }
    let zero = graph.real(0.0, site.clone());
    Some(graph.push(
        NodeKind::Select {
            condition,
            then: then.unwrap_or(zero),
            otherwise: otherwise.unwrap_or(zero),
        },
        Type::Real,
        site.clone(),
    ))
}

/// Whether `node` can scale a `ddt`: it cannot change during a simulation
/// and it reads no `ddt`.
fn scale(graph: &Graph, reads: &[bool], node: NodeId) -> bool {
    graph.node(node).constant && !reads[node.index()]
}

/// The node under any negations of `node`, and whether their number is odd.
fn unnegated(graph: &Graph, mut node: NodeId) -> (NodeId, bool) {
    let mut odd = false;
    while let NodeKind::Unary(UnaryOp::Minus, operand) = graph.node(node).kind {
        node = operand;
        odd = !odd;
    }
    (node, odd)
}

/// At an integral quotient `q`, recognize `x % x`, `(q*x) % x` and
/// `x % (x/q)` directly. The last can leave a rounding residue even with
/// two components per division. A factor must be constant throughout the
/// simulation, since a voltage-dependent factor can itself cross the wrap.
fn fixed_ratio(
    graph: &Graph,
    numerator: NodeId,
    divisor: NodeId,
    q: f64,
    real: impl Fn(NodeId) -> f64,
) -> bool {
    let (a, neg_a) = unnegated(graph, numerator);
    let (b, neg_b) = unnegated(graph, divisor);
    let q = if neg_a == neg_b { q } else { -q };
    let factor = |id| graph.node(id).constant && real(id) == q;
    if q == 1.0 && same_expression(graph, a, b) {
        return true;
    }
    if let NodeKind::Binary(BinaryOp::Multiply, left, right) = graph.node(a).kind {
        if factor(left) && same_expression(graph, right, b) {
            return true;
        }
        if factor(right) && same_expression(graph, left, b) {
            return true;
        }
    }
    matches!(
        graph.node(b).kind,
        NodeKind::Binary(BinaryOp::Divide, x, d) if factor(d) && same_expression(graph, a, x)
    )
}

/// For a fixed zero base the entire product `v * base^(v*v)` is
/// zero on both sides of the jump in the power. At v == 0 its derivative
/// is zero. Keep ordinary value evaluation (including signed zero and
/// underflow), and the product rule at every other point.
pub(crate) fn removable_power_product(
    graph: &Graph,
    a: NodeId,
    b: NodeId,
) -> Option<(NodeId, NodeId)> {
    [(a, b), (b, a)].into_iter().find_map(|(factor, power)| {
        let (base, exponent) = graph.power_operands(power)?;
        if !graph.node(base).constant {
            return None;
        }
        let same = |v| same_expression(graph, factor, v);
        let square = match graph.node(exponent).kind {
            NodeKind::Binary(BinaryOp::Multiply, x, y) => same(x) && same(y),
            _ => graph
                .power_operands(exponent)
                .is_some_and(|(x, n)| graph.numeric_literal(n) == Some(2.0) && same(x)),
        };
        square.then_some((base, factor))
    })
}

/// Two sites can build the same expression, e.g. `2.0*z` in each arm of
/// a conditional. Compare the operations and their ordered operands,
/// including the identity of each input, independently of the node IDs.
/// Walk shared subgraphs once per pair and keep deep chains off the stack.
pub(crate) fn same_expression(graph: &Graph, a: NodeId, b: NodeId) -> bool {
    if a == b {
        return true;
    }
    let mut pending = vec![(a, b)];
    let mut seen = HashSet::new();
    while let Some((a, b)) = pending.pop() {
        // A contribution against the branch with a negated value negates
        // twice, so compare under the negations and their parity.
        let ((a, negated), (b, other)) = (unnegated(graph, a), unnegated(graph, b));
        if negated != other {
            return false;
        }
        if a == b || !seen.insert((a, b)) {
            continue;
        }
        let (left, right) = (graph.node(a), graph.node(b));
        if left.ty != right.ty || left.short_circuit != right.short_circuit {
            return false;
        }
        match (&left.kind, &right.kind) {
            (NodeKind::Real(x), NodeKind::Real(y)) if x.to_bits() == y.to_bits() => {}
            (NodeKind::Integer(x), NodeKind::Integer(y)) if x == y => {}
            (NodeKind::Input(x), NodeKind::Input(y)) if x == y => {}
            (NodeKind::ToReal(x), NodeKind::ToReal(y))
            | (NodeKind::ToInteger(x), NodeKind::ToInteger(y)) => pending.push((*x, *y)),
            (NodeKind::Unary(op, x), NodeKind::Unary(other, y)) if op == other => {
                pending.push((*x, *y));
            }
            (NodeKind::Binary(op, x, y), NodeKind::Binary(other, u, v)) if op == other => {
                pending.extend([(*x, *u), (*y, *v)]);
            }
            (NodeKind::NetSum(args), NodeKind::NetSum(other)) if args.len() == other.len() => {
                pending.extend(args.iter().copied().zip(other.iter().copied()));
            }
            (NodeKind::Call(f, args), NodeKind::Call(g, other))
                if f == g && args.len() == other.len() =>
            {
                pending.extend(args.iter().copied().zip(other.iter().copied()));
            }
            (
                NodeKind::Select {
                    condition,
                    then,
                    otherwise,
                },
                NodeKind::Select {
                    condition: test,
                    then: yes,
                    otherwise: no,
                },
            ) => pending.extend([(*condition, *test), (*then, *yes), (*otherwise, *no)]),
            _ => return false,
        }
    }
    true
}

/// The parts of `id`, a node that reads `ddt`, from the parts of its
/// operands, or the node that stops the split: `id` itself unless it is a
/// `ddt` of an expression without one, an addition, a subtraction, a
/// negation, a constant scale, or a choice that either has a constant
/// condition or carries the same charge in both arms. The last is how the
/// lowering writes a guarded resistive contribution to a flow that already
/// has a charge.
fn split_node(
    graph: &mut Graph,
    reads: &[bool],
    parts: &[Result<FlowParts, NodeId>],
    id: NodeId,
) -> Result<FlowParts, NodeId> {
    let of = |operand: NodeId| parts[operand.index()];
    let site = graph.node(id).site.clone();
    Ok(match graph.node(id).kind.clone() {
        NodeKind::Ddt(a) if !reads[a.index()] => FlowParts {
            resistive: None,
            charge: Some(a),
        },
        NodeKind::NetSum(terms) => {
            let terms = terms.into_iter().map(of).collect::<Result<Vec<_>, _>>()?;
            FlowParts {
                resistive: graph.net_sum(terms.iter().filter_map(|p| p.resistive).collect(), &site),
                charge: graph.net_sum(terms.iter().filter_map(|p| p.charge).collect(), &site),
            }
        }
        NodeKind::Binary(op @ (BinaryOp::Add | BinaryOp::Subtract), a, b) => {
            combine(graph, of(a)?, of(b)?, op, &site)
        }
        NodeKind::Unary(UnaryOp::Minus, a) => negate(graph, of(a)?, &site),
        NodeKind::Binary(BinaryOp::Multiply, a, b) if scale(graph, reads, a) => {
            scaled(graph, of(b)?, a, BinaryOp::Multiply, true, &site)
        }
        NodeKind::Binary(op @ (BinaryOp::Multiply | BinaryOp::Divide), a, b)
            if scale(graph, reads, b) =>
        {
            scaled(graph, of(a)?, b, op, false, &site)
        }
        NodeKind::Select {
            condition,
            then,
            otherwise,
        } if !reads[condition.index()] => {
            let (then, otherwise) = (of(then)?, of(otherwise)?);
            let same_charge = match (then.charge, otherwise.charge) {
                (Some(a), Some(b)) => same_expression(graph, a, b),
                (None, None) => true,
                _ => false,
            };
            let charge = if same_charge {
                then.charge
            } else if scale(graph, reads, condition) {
                chosen(graph, condition, then.charge, otherwise.charge, &site)
            } else {
                return Err(id);
            };
            FlowParts {
                resistive: chosen(graph, condition, then.resistive, otherwise.resistive, &site),
                charge,
            }
        }
        _ => return Err(id),
    })
}

/// Sum a net's signed branch values or slopes, rounding only after all
/// cancellations. Even an overflowing partial sum can have a finite residual.
pub fn terminal_sum(mut terms: impl ExactSizeIterator<Item = f64>) -> f64 {
    match terms.len() {
        0 => return 0.0,
        1 => return terms.next().unwrap(),
        2 => return terms.next().unwrap() + terms.next().unwrap(),
        _ => {}
    }

    // In units of the least subnormal (2^-1074), every finite term is an integer.
    // A 53-bit significand shifted by at most 2045 bits spans at most two
    // adjacent words. Each term adds at most a u64 to each signed i128 bin.
    let mut words = [0_i128; 33];
    while let Some(term) = terms.next() {
        if !term.is_finite() {
            // From here only another infinity or NaN can change the result.
            return terms.fold(term, |sum, x| sum + x);
        }
        let bits = term.to_bits();
        let exponent = ((bits >> 52) & 0x7ff) as usize;
        let fraction = bits & ((1 << 52) - 1);
        let significand = fraction | (u64::from(exponent != 0) << 52);
        let shift = exponent.saturating_sub(1);
        let word = shift / 64;
        let shifted = u128::from(significand) << (shift % 64);
        let sign = if term.is_sign_negative() { -1 } else { 1 };
        words[word] += sign * i128::from(shifted as u64);
        words[word + 1] += sign * i128::from((shifted >> 64) as u64);
    }

    // Carry with sign extension. Only the highest word is signed afterwards.
    for i in 0..words.len() - 1 {
        words[i + 1] += words[i] >> 64;
        words[i] &= i128::from(u64::MAX);
    }
    let mut i = words.len() - 1;
    let mut leading = words[i];
    while i > 0 && leading.unsigned_abs() < (1 << 55) {
        i -= 1;
        leading = (leading << 64) + words[i];
    }
    // Keep a sticky bit below the rounding bit. The conversion to f64
    // then rounds ties to even, including for a negative sum.
    if words[..i].iter().any(|&word| word != 0) {
        leading |= 1;
    }
    let mut total = Scaled::new(leading as f64);
    total.exponent += 64 * i as i32 - 1074;
    total.value()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Config, Lowerer, MemProvider, Parser, Preprocessor};

    const ELECTRICAL: &str = "\
        nature Voltage; units = \"V\"; access = V; abstol = 1e-6; endnature
        nature Current; units = \"A\"; access = I; abstol = 1e-12; endnature
        discipline electrical; potential Voltage; flow Current; enddiscipline
    ";
    const PARAMETERS: &str = "parameter real c = 1.0; parameter real d = 0.0;";

    #[test]
    fn terminal_sums_round_once_after_cancellation() {
        let tiny = f64::from_bits(1);
        let half_ulp = 2.0_f64.powi(-53);
        for (terms, expected) in [
            ([f64::MAX, tiny, -f64::MAX], tiny),
            ([f64::MAX, f64::MAX, -f64::MAX], f64::MAX),
            ([f64::MAX, f64::MAX, -1.0], f64::INFINITY),
            ([1.0, half_ulp, -tiny], 1.0),
            ([1.0, half_ulp, tiny], 1.0_f64.next_up()),
        ] {
            assert_eq!(terminal_sum(terms.into_iter()), expected);
            assert_eq!(terminal_sum(terms.into_iter().map(|term| -term)), -expected);
        }
    }

    #[test]
    fn net_sums_propagate_nonfinite_graph_operands() {
        for terms in [
            [f64::NAN, 1.0, 2.0],
            [f64::INFINITY, 1.0, f64::NEG_INFINITY],
        ] {
            assert!(terminal_sum(terms.into_iter()).is_nan());
        }
        let terms = [f64::MAX, f64::MAX, f64::NEG_INFINITY];
        assert_eq!(terminal_sum(terms.into_iter()), f64::NEG_INFINITY);
    }

    /// The module `m(p, n)` of electrical nets with the parameters `c` and
    /// `d` and the analog `body`, lowered.
    fn lowered(body: &str) -> Model {
        let mut files = MemProvider::new();
        files.add("d.va", ELECTRICAL);
        let stream = Preprocessor::new(Config::default(), Box::new(files))
            .preprocess_str(
                "m.va",
                &format!(
                    "`include \"d.va\"\nmodule m(p, n);\n  inout p, n;\n  electrical p, n;\n  {PARAMETERS}\n  analog begin : evaluate\n{body}\n  end\nendmodule\n"
                ),
            )
            .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
        let tree = Parser::default().parse(stream).unwrap();
        let models = Lowerer::new()
            .lower(&tree)
            .unwrap_or_else(|diagnostics| panic!("{diagnostics}"));
        models.into_iter().next().unwrap()
    }

    /// The model of `I(p, n) <+ expression`, with the node of its flow.
    fn flow_of(expression: &str) -> (Model, NodeId) {
        let model = lowered(&format!("I(p, n) <+ {expression};"));
        let flow = model.flows[0].unwrap();
        (model, flow)
    }

    /// The inputs of `model` at `voltage`, with its parameters at their
    /// defaults.
    fn inputs(model: &Model, voltage: f64) -> (Box<[f64]>, Box<[Value]>) {
        let parameters = model.parameter_values(300.0, &[]).unwrap();
        (Box::from([voltage]), parameters.into_boxed_slice())
    }

    /// The slope of `node` along the first voltage at `voltage`, by
    /// `Graph::tangents`.
    fn slope(model: &Model, node: NodeId, voltage: f64) -> f64 {
        let (voltages, parameters) = inputs(model, voltage);
        model
            .graph
            .tangents(&Inputs::new(&voltages, &parameters, 300.0), &[1.0])
            .unwrap()
            .slope(node)
    }

    /// The value of `node` at `voltage`, by `Graph::evaluate`.
    fn value(model: &Model, node: NodeId, voltage: f64) -> f64 {
        let (voltages, parameters) = inputs(model, voltage);
        match &model
            .graph
            .evaluate(&Inputs::new(&voltages, &parameters, 300.0))
            .unwrap()[node.index()]
        {
            Value::Real(x) => *x,
            other => panic!("a real, found {other:?}"),
        }
    }

    /// The central difference of `node` at `voltage`.
    fn difference(model: &Model, node: NodeId, voltage: f64) -> f64 {
        let h = 1e-6 * voltage.abs().max(1.0);
        (value(model, node, voltage + h) - value(model, node, voltage - h)) / (2.0 * h)
    }

    fn close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1e-5 * expected.abs().max(1e-3),
            "{actual} is not {expected}"
        );
    }

    /// The node as a shape over the inputs: `n5 = (* c V0)` is `(* c V0)`.
    fn shape(model: &Model, node: NodeId) -> String {
        let graph = &model.graph;
        match &graph.node(node).kind {
            NodeKind::Input(Input::Voltage(index)) => format!("V{index}"),
            NodeKind::Input(Input::Parameter(index)) => model.parameters[*index].name.clone(),
            NodeKind::Input(Input::Temperature) => "$temperature".to_string(),
            NodeKind::Input(Input::Mfactor) => "$mfactor".to_string(),
            NodeKind::Input(Input::Dynamic) => "(dynamic)".to_string(),
            NodeKind::Input(Input::Flow(index)) => format!("I{index}"),
            NodeKind::Input(Input::Given(index)) => {
                format!("(given {})", model.parameters[*index].name)
            }
            NodeKind::Input(Input::Connected(index)) => {
                format!("($port_connected {})", model.nets[model.ports[*index]].name)
            }
            NodeKind::Simparam { name, fallback } => format!(
                "($simparam {}{})",
                match name {
                    SimparamName::Literal(name) => format!("{name:?}"),
                    SimparamName::Parameter(index) => model.parameters[*index].name.clone(),
                },
                fallback
                    .map(|fallback| format!(" {}", shape(model, fallback)))
                    .unwrap_or_default()
            ),
            NodeKind::SimparamAbsent { name } => format!("($simparam_absent {name:?})"),
            NodeKind::Integer(i) => i.to_string(),
            NodeKind::Real(x) => format!("{x:?}"),
            NodeKind::Unary(op, a) => format!("({} {})", op.symbol(), shape(model, *a)),
            NodeKind::Binary(op, a, b) => {
                format!(
                    "({} {} {})",
                    op.symbol(),
                    shape(model, *a),
                    shape(model, *b)
                )
            }
            NodeKind::ToReal(a) => format!("(to_real {})", shape(model, *a)),
            NodeKind::ToInteger(a) => format!("(to_integer {})", shape(model, *a)),
            NodeKind::NetSum(terms) => format!(
                "(net_sum {})",
                terms
                    .iter()
                    .map(|&a| shape(model, a))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            NodeKind::Call(function, args) => format!(
                "({} {})",
                function.name(),
                args.iter()
                    .map(|a| shape(model, *a))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            NodeKind::Select {
                condition,
                then,
                otherwise,
            } => format!(
                "(?: {} {} {})",
                shape(model, *condition),
                shape(model, *then),
                shape(model, *otherwise)
            ),
            NodeKind::Ddt(a) => format!("(ddt {})", shape(model, *a)),
            NodeKind::Carried { index } => format!("(carried {index})"),
            NodeKind::Loop(this) => format!(
                "(while {})",
                std::iter::once(this.condition)
                    .chain(this.carried.iter().map(|carried| carried.updated))
                    .map(|node| shape(model, node))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            NodeKind::LoopResult { of, index } => format!("(after {of} {index})"),
        }
    }

    #[test]
    fn every_function_and_operator_matches_a_finite_difference() {
        let cases: &[(&str, &[f64])] = &[
            ("V(p, n)", &[0.7, -0.7]),
            ("-V(p, n) + 1.0", &[0.7]),
            ("2.0 * V(p, n) - V(p, n) * c", &[0.7]),
            ("c / V(p, n)", &[0.7, -0.7]),
            ("V(p, n) / (c + 1.0)", &[0.7]),
            ("V(p, n) % 3.75", &[10.0, -10.0]),
            ("V(p, n) ** 3", &[0.7, -0.7]),
            ("V(p, n) ** V(p, n)", &[0.7, 2.0]),
            ("pow(V(p, n), 2.5)", &[0.7]),
            ("pow(-V(p, n), 3.0)", &[0.7, 0.0]),
            ("pow(2.0, V(p, n))", &[0.7]),
            ("pow(c, V(p, n))", &[0.7]),
            ("sqrt(V(p, n))", &[0.7]),
            ("ln(V(p, n))", &[0.7, 5.0]),
            ("log(V(p, n))", &[0.7, 5.0]),
            ("exp(V(p, n))", &[0.7, -3.0]),
            ("sin(V(p, n))", &[0.7, -2.0]),
            ("cos(V(p, n))", &[0.7, -2.0]),
            ("tan(V(p, n))", &[0.7, -0.2]),
            ("asin(V(p, n))", &[0.7, -0.7]),
            ("acos(V(p, n))", &[0.7, -0.7]),
            ("atan(V(p, n))", &[0.7, -3.0]),
            ("atan2(V(p, n), 2.0)", &[0.7, -0.7]),
            ("atan2(2.0, V(p, n))", &[0.7, -0.7]),
            ("sinh(V(p, n))", &[0.7, -0.2]),
            ("cosh(V(p, n))", &[0.7]),
            ("tanh(V(p, n))", &[0.7, -2.0]),
            ("asinh(V(p, n))", &[0.7, -3.0]),
            ("acosh(2.0 + V(p, n))", &[0.7, -0.5]),
            ("atanh(V(p, n))", &[0.7, -0.7]),
            ("hypot(V(p, n), 2.0)", &[0.7, -3.0]),
            ("hypot(3.0, V(p, n))", &[0.7]),
            ("$vt(300.0 + V(p, n))", &[0.7]),
            ("abs(V(p, n)) + 2.0 * abs(-V(p, n))", &[0.7, -0.7]),
            ("min(V(p, n), 1.0) + max(V(p, n), -1.0)", &[0.7, -0.7]),
            ("hypot(V(p, n), 2.0 * V(p, n))", &[0.7]),
            ("V(p, n) * V(p, n) / (1.0 + V(p, n) ** 2)", &[0.7, -0.7]),
        ];
        for (expression, voltages) in cases {
            let (model, flow) = flow_of(expression);
            for voltage in voltages.iter().copied() {
                let slope = slope(&model, flow, voltage);
                close(slope, difference(&model, flow, voltage));
            }
        }
    }

    #[test]
    fn integer_truth_and_step_results_have_zero_derivative() {
        for expression in [
            "floor(V(p, n))",
            "ceil(V(p, n))",
            "1.0 * (V(p, n) > 0.5)",
            "1.0 * (V(p, n) == 0.0)",
            "1.0 * (V(p, n) != 1.0)",
            "1.0 * !(V(p, n) < 2.0)",
            "1.0 * ((V(p, n) > 0.0) && (V(p, n) < 1.0))",
            "1.0 * (V(p, n) ? 3 : 4)",
            "abs(3 - 2) + min(1, V(p, n) > 0.0) + max(V(p, n) < 1.0, 0)",
            "5.0 * floor(V(p, n)) + 2.0",
        ] {
            let (model, flow) = flow_of(expression);
            for voltage in [0.3, 0.7] {
                assert_eq!(
                    slope(&model, flow, voltage),
                    0.0,
                    "{expression} at {voltage}"
                );
            }
        }
        // An integer variable that reads a voltage keeps its derivative zero.
        let model = lowered("integer k; k = V(p, n); I(p, n) <+ k + 0.5 * k;");
        let flow = model.flows[0].unwrap();
        assert_eq!(slope(&model, flow, 0.7), 0.0);
        // A real variable passes the derivative on.
        let model = lowered("real x; x = 2.0 * V(p, n); I(p, n) <+ x * x;");
        let flow = model.flows[0].unwrap();
        close(slope(&model, flow, 0.7), 8.0 * 0.7);
    }

    #[test]
    fn a_select_takes_the_derivative_of_the_arm_its_condition_selects() {
        let (model, flow) = flow_of("(V(p, n) > 0.5) ? V(p, n) * V(p, n) : 3.0 * V(p, n)");
        for (voltage, expected) in [(0.3, 3.0), (0.5, 3.0), (0.7, 1.4)] {
            assert_eq!(slope(&model, flow, voltage), expected, "at {voltage}");
        }
        let model =
            lowered("if (V(p, n) > 0.0) I(p, n) <+ 3.0; else I(p, n) <+ V(p, n) * V(p, n);");
        let flow = model.flows[0].unwrap();
        for (voltage, expected) in [(1.0, 0.0), (-1.0, -2.0), (0.0, 0.0)] {
            assert_eq!(slope(&model, flow, voltage), expected, "at {voltage}");
        }
        // A parameter selects once, and both arms are differentiated.
        let model = lowered("I(p, n) <+ (c > 0.5) ? 2.0 * V(p, n) : 3.0 * V(p, n);");
        let flow = model.flows[0].unwrap();
        assert_eq!(slope(&model, flow, 0.7), 2.0);
    }

    #[test]
    fn abs_min_and_max_take_the_second_operand_at_the_discontinuity() {
        let (model, flow) = flow_of("abs(V(p, n))");
        for (voltage, expected) in [(0.0, -1.0), (0.5, 1.0), (-0.5, -1.0)] {
            assert_eq!(slope(&model, flow, voltage), expected, "abs at {voltage}");
        }
        let (model, flow) = flow_of("min(V(p, n), 0.5 * V(p, n))");
        for (voltage, expected) in [(0.0, 0.5), (0.2, 0.5), (-0.2, 1.0)] {
            assert_eq!(slope(&model, flow, voltage), expected, "min at {voltage}");
        }
        let (model, flow) = flow_of("max(V(p, n), 0.5 * V(p, n))");
        for (voltage, expected) in [(0.0, 0.5), (0.2, 1.0), (-0.2, 0.5)] {
            assert_eq!(slope(&model, flow, voltage), expected, "max at {voltage}");
        }
        let (model, flow) = flow_of("min(V(p, n), 0.5)");
        assert_eq!(slope(&model, flow, 0.5), 0.0, "the second operand on a tie");
        let (model, flow) = flow_of("max(V(p, n), 0.5)");
        assert_eq!(slope(&model, flow, 0.5), 0.0, "the second operand on a tie");
    }

    #[test]
    fn scalar_power_drops_only_inactive_singular_slopes() {
        // x³ at x = 0 has zero partial in x. At x = 1 the partial in y
        // vanishes, but the partial in x is still y.
        assert_eq!(power_slope(0.0, 3.0, 0.0, f64::INFINITY, 0.0), 0.0);
        assert_eq!(power_slope(1.0, 2.0, 1.0, 1.0, f64::INFINITY), 2.0);
        assert!(power_slope(0.0, 0.5, 0.0, 1.0, 0.0).is_infinite());
    }

    #[test]
    fn a_voltage_independent_subexpression_keeps_a_zero_slope_at_a_singular_point() {
        // `d` is a parameter whose value is zero.
        for expression in [
            "sqrt(d)",
            "pow(d, 0.5)",
            "pow(d, 2.0)",
            "acosh(1.0)",
            "hypot(d, d)",
            "atan2(d, d)",
            "d * d / (d + 1.0)",
            "V(p, n) * sqrt(d)",
            "sqrt(V(p, n) - V(p, n))",
            "sqrt(1.0 - 1.0)",
            "1.0 / d",
        ] {
            let (model, flow) = flow_of(&format!("{expression} + 0.0"));
            let value = value(&model, flow, 0.7);
            assert_eq!(
                value.is_infinite(),
                expression.contains("1.0 / d"),
                "{expression}: {value}"
            );
            assert_eq!(slope(&model, flow, 0.7), 0.0, "{expression}");
        }
        // A voltage that varies at a singular point has a derivative that
        // is not finite, and the Jacobian refuses it, after the value.
        for expression in [
            "sqrt(V(p, n))",
            "pow(V(p, n), 0.5)",
            "1.0 / V(p, n)",
            "pow(-1.0, V(p, n))",
        ] {
            let (model, flow) = flow_of(expression);
            assert!(!slope(&model, flow, 0.0).is_finite(), "{expression}");
        }
        for expression in ["sqrt(V(p, n))", "pow(V(p, n), 0.5)", "pow(-1.0, V(p, n))"] {
            let (mut model, flow) = flow_of(expression);
            let parameters = model.parameter_values(300.0, &[]).unwrap();
            let span = model.graph.node(flow).site.start;
            assert_eq!(
                model.jacobian(&Inputs::new(&[0.0], &parameters, 300.0)),
                Err(JacobianError::Evaluation(EvalError::NonFiniteDerivative {
                    node: flow,
                    span,
                })),
                "{expression}"
            );
        }
        // A flow that is not finite is reported as such, as at an operating point.
        let (mut model, flow) = flow_of("1.0 / V(p, n)");
        let parameters = model.parameter_values(300.0, &[]).unwrap();
        let span = model.contributions[0].site.start;
        assert_eq!(
            model.jacobian(&Inputs::new(&[0.0], &parameters, 300.0)),
            Err(JacobianError::Evaluation(EvalError::NonFiniteFlow {
                node: flow,
                span
            }))
        );
        // At points where the derivative is finite it is returned.
        for (expression, voltage, expected) in [
            ("sqrt(V(p, n))", 0.25, 1.0),
            ("pow(V(p, n), 2.0)", 0.0, 0.0),
            ("pow(V(p, n), 1.0)", 0.0, 1.0),
            ("pow(d, V(p, n))", 0.7, 0.0),
            ("1.0 / V(p, n)", 2.0, -0.25),
            ("pow(-V(p, n), 3.0)", 0.5, -3.0 * 0.25),
        ] {
            let (model, flow) = flow_of(expression);
            assert_eq!(
                slope(&model, flow, voltage),
                expected,
                "{expression} at {voltage}"
            );
        }
    }

    /// The flow under the multiplier of the instance (LRM 6.3.6), which
    /// every contribution carries.
    fn unscaled(model: &Model, flow: NodeId) -> NodeId {
        match model.graph.node(flow).kind {
            NodeKind::Binary(BinaryOp::Multiply, factor, value)
                if matches!(
                    model.graph.node(factor).kind,
                    NodeKind::Input(Input::Mfactor)
                ) =>
            {
                value
            }
            _ => panic!("a flow is multiplied by $mfactor"),
        }
    }

    #[test]
    fn ddt_has_no_derivative_until_the_flow_is_split() {
        let (model, flow) = flow_of("ddt(V(p, n))");
        let ddt = unscaled(&model, flow);
        assert!(matches!(model.graph.node(ddt).kind, NodeKind::Ddt(_)));
        let (voltages, parameters) = inputs(&model, 0.7);
        assert_eq!(
            model
                .graph
                .tangents(&Inputs::new(&voltages, &parameters, 300.0), &[1.0]),
            Err(EvalError::Ddt(ddt))
        );
    }

    #[test]
    fn the_split_follows_ddt_through_variables_signs_and_constant_scales() {
        for (body, flow_shape, resistive, charge) in [
            (
                "real q; q = c * V(p, n); I(p, n) <+ ddt(q);",
                "(* $mfactor (ddt (* c V0)))",
                None,
                Some("(* c V0)"),
            ),
            (
                "I(p, n) <+ (0.0 - 2.0 * ddt(c * V(p, n))) / 3.0;",
                "(* $mfactor (/ (- 0.0 (* 2.0 (ddt (* c V0)))) 3.0))",
                Some("(/ 0.0 3.0)"),
                Some("(/ (- (* 2.0 (* c V0))) 3.0)"),
            ),
            (
                "I(n, p) <+ ddt(c * V(p, n));",
                "(* $mfactor (ddt (* c (- V0))))",
                None,
                Some("(* c (- V0))"),
            ),
            (
                "I(p, n) <+ 0.0 - ddt(c * V(p, n));",
                "(* $mfactor (- 0.0 (ddt (* c V0))))",
                Some("0.0"),
                Some("(- (* c V0))"),
            ),
            (
                "I(p, n) <+ ddt(c * V(p, n)) + V(p, n) / 1.0k;",
                "(* $mfactor (+ (ddt (* c V0)) (/ V0 1000.0)))",
                Some("(/ V0 1000.0)"),
                Some("(* c V0)"),
            ),
            (
                "real k; k = 2.0 * c; I(p, n) <+ k * ddt(V(p, n)) + $vt * ddt(3.0 * V(p, n));",
                "(* $mfactor (+ (* (* 2.0 c) (ddt V0)) (* ($vt $temperature) (ddt (* 3.0 V0)))))",
                None,
                Some("(+ (* (* 2.0 c) V0) (* ($vt $temperature) (* 3.0 V0)))"),
            ),
            (
                "I(p, n) <+ ddt(c * V(p, n)) + ((V(p, n) > 0.5) ? 1.0 : 2.0);",
                "(* $mfactor (+ (ddt (* c V0)) (?: (> V0 0.5) 1.0 2.0)))",
                Some("(?: (> V0 0.5) 1.0 2.0)"),
                Some("(* c V0)"),
            ),
            (
                "I(p, n) <+ 2.0 * (V(p, n) + ddt(c * V(p, n)));",
                "(* $mfactor (* 2.0 (+ V0 (ddt (* c V0)))))",
                Some("(* 2.0 V0)"),
                Some("(* 2.0 (* c V0))"),
            ),
            (
                "I(p, n) <+ ddt(c * V(p, n)); I(p, n) <+ -V(p, n);",
                "(+ (* $mfactor (ddt (* c V0))) (* $mfactor (- V0)))",
                Some("(- V0)"),
                Some("(* c V0)"),
            ),
        ] {
            let mut model = lowered(body);
            let flow = model.flows[0].unwrap();
            assert_eq!(shape(&model, flow), flow_shape, "{body}");
            model.split_flows().unwrap();
            let parts = model.flow_parts[0].unwrap();
            // Each part keeps the multiplier of the contribution.
            let scaled = |shape: Option<&str>| shape.map(|shape| format!("(* $mfactor {shape})"));
            assert_eq!(
                parts.resistive.map(|node| shape(&model, node)),
                scaled(resistive),
                "{body}"
            );
            assert_eq!(
                parts.charge.map(|node| shape(&model, node)),
                scaled(charge),
                "{body}"
            );
            assert_eq!(model.currents.len(), model.current_parts.len());
            assert_eq!(model.flows.len(), model.flow_parts.len());
            // The current out of the branch's first net is the flow, and
            // the current out of its second net the negation, part by part.
            let (plus, minus) = (model.branches[0].plus, model.branches[0].minus.unwrap());
            assert_eq!(model.current_parts[plus], Some(parts), "{body}");
            let current_n = model.current_parts[minus].unwrap();
            for (out, part) in [
                (current_n.resistive, parts.resistive),
                (current_n.charge, parts.charge),
            ] {
                match (out, part) {
                    (None, None) => {}
                    (Some(out), Some(part)) => assert!(
                        matches!(&model.graph.node(out).kind, NodeKind::Unary(UnaryOp::Minus, inner) if *inner == part),
                        "{body}: {} is not the negation of {}",
                        shape(&model, out),
                        shape(&model, part)
                    ),
                    _ => panic!("{body}: {out:?} against {part:?}"),
                }
            }
            // Each part is free of ddt, so it has a derivative.
            let parameters = model.parameter_values(300.0, &[]).unwrap();
            model
                .jacobian(&Inputs::new(&[0.7], &parameters, 300.0))
                .unwrap();
            let len = model.graph.len();
            model.split_flows().unwrap();
            assert_eq!(
                model.graph.len(),
                len,
                "{body}: splitting again appends nothing"
            );
        }
        // A constant condition selects between two splittable arms.
        let mut model = lowered("I(p, n) <+ (c > 0.5) ? ddt(V(p, n)) : ddt(2.0 * V(p, n));");
        model.split_flows().unwrap();
        let parts = model.flow_parts[0].unwrap();
        assert_eq!(
            shape(&model, parts.charge.unwrap()),
            "(* $mfactor (?: (> c 0.5) V0 (* 2.0 V0)))"
        );
        assert_eq!(parts.resistive, None, "neither arm has a resistive part");
    }

    #[test]
    fn an_assignment_no_flow_reads_does_not_block_the_split() {
        // The square root of a ddt is no form a flow can take, but no flow
        // reads it: the flow splits, and the assignment keeps its value.
        let mut model = lowered("real d; d = sqrt(ddt(V(p, n))); I(p, n) <+ ddt(c * V(p, n));");
        model.split_flows().unwrap();
        let parts = model.flow_parts[0].unwrap();
        assert_eq!(
            shape(&model, parts.charge.unwrap()),
            "(* $mfactor (* c V0))"
        );
        let derivatives = jacobian(&mut model, &[0.7], 300.0).unwrap();
        exact(derivatives.flows[0].as_ref().unwrap().charge[0], 1.0);
        // Read by a flow through a comparison, it is refused.
        let mut model =
            lowered("real d; d = sqrt(ddt(V(p, n))); I(p, n) <+ d > 0.0 ? V(p, n) : 0.0;");
        assert_eq!(
            model.split_flows(),
            Err(FlowSplitError {
                flow: model.flows[0].unwrap(),
                at: find(&model, "(?: (> (sqrt (ddt V0)) 0.0) V0 0.0)"),
                span: model
                    .graph
                    .node(find(&model, "(?: (> (sqrt (ddt V0)) 0.0) V0 0.0)"))
                    .site
                    .start,
            })
        );
    }

    #[test]
    fn a_chain_of_assignments_through_ddt_is_split_without_recursing() {
        // 5000 variables, each twice the one before plus one, from a ddt.
        let count = 5000;
        let declarations: Vec<String> = (0..count).map(|i| format!("x{i}")).collect();
        let assignments: Vec<String> = (0..count)
            .map(|i| {
                if i == 0 {
                    "x0 = ddt(c * V(p, n));".to_string()
                } else {
                    format!("x{i} = 2.0 * x{} + 1.0;", i - 1)
                }
            })
            .collect();
        let mut model = lowered(&format!(
            "real {}; {} I(p, n) <+ x{};",
            declarations.join(", "),
            assignments.join(" "),
            count - 1
        ));
        let before = model.graph.len();
        model.split_flows().unwrap();
        let parts = model.flow_parts[0].unwrap();
        // The charge is the chain with the ddt taken out, so it is a new
        // node; the resistive part is the chain of the added ones.
        assert!(parts.charge.unwrap().index() >= before);
        assert!(parts.resistive.unwrap().index() >= before);
        // 2^5000 overflows a double many times over: the flow is not finite,
        // which the operating point reports before any derivative.
        assert!(matches!(
            jacobian(&mut model, &[0.7], 300.0),
            Err(JacobianError::Evaluation(EvalError::NonFiniteFlow { .. }))
        ));
        // With one step per variable, the charge is c * 2^count * V.
        let assignments: Vec<String> = (0..count)
            .map(|i| {
                if i == 0 {
                    "x0 = ddt(c * V(p, n));".to_string()
                } else {
                    format!("x{i} = 0.5 * x{};", i - 1)
                }
            })
            .collect();
        let mut model = lowered(&format!(
            "real {}; {} I(p, n) <+ x{};",
            declarations.join(", "),
            assignments.join(" "),
            count - 1
        ));
        let derivatives = jacobian(&mut model, &[0.7], 300.0).unwrap();
        exact(
            derivatives.flows[0].as_ref().unwrap().charge[0],
            0.5f64.powi(count),
        );
    }

    fn find(model: &Model, shape: &str) -> NodeId {
        (0..model.graph.len())
            .map(NodeId::from_index)
            .find(|id| self::shape(model, *id) == shape)
            .unwrap_or_else(|| panic!("no node {shape}"))
    }

    fn jacobian(
        model: &mut Model,
        voltages: &[f64],
        temperature: f64,
    ) -> Result<Jacobian, JacobianError> {
        let parameters = model.parameter_values(temperature, &[]).unwrap();
        model.jacobian(&Inputs::new(voltages, &parameters, temperature))
    }

    fn exact(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1e-12 * expected.abs().max(1.0),
            "{actual} is not {expected}"
        );
    }

    #[test]
    fn a_flow_that_uses_ddt_in_any_other_way_cannot_be_split() {
        for (body, at_shape) in [
            (
                "I(p, n) <+ V(p, n) * ddt(c * V(p, n));",
                "(* V0 (ddt (* c V0)))",
            ),
            (
                "I(p, n) <+ ddt(V(p, n)) * ddt(2.0 * V(p, n));",
                "(* (ddt V0) (ddt (* 2.0 V0)))",
            ),
            ("I(p, n) <+ ddt(ddt(V(p, n)));", "(ddt (ddt V0))"),
            ("I(p, n) <+ abs(ddt(V(p, n)));", "(abs (ddt V0))"),
            (
                "I(p, n) <+ 2.0 / (ddt(V(p, n)) + 1.0);",
                "(/ 2.0 (+ (ddt V0) 1.0))",
            ),
            ("I(p, n) <+ exp(ddt(V(p, n)));", "(exp (ddt V0))"),
            (
                "I(p, n) <+ (ddt(V(p, n)) > 0.0) ? 1.0 : 2.0;",
                "(?: (> (ddt V0) 0.0) 1.0 2.0)",
            ),
            (
                "real k; k = V(p, n); I(p, n) <+ k * ddt(c * V(p, n));",
                "(* V0 (ddt (* c V0)))",
            ),
            ("I(p, n) <+ ddt(1.0) * V(p, n);", "(* (ddt 1.0) V0)"),
            ("I(p, n) <+ ddt(V(p, n)) / V(p, n);", "(/ (ddt V0) V0)"),
            (
                "I(p, n) <+ ddt(V(p, n)) + sqrt(ddt(2.0 * V(p, n)));",
                "(sqrt (ddt (* 2.0 V0)))",
            ),
            (
                "I(p, n) <+ 3.0 * ddt(V(p, n)) + V(p, n) * ddt(2.0 * V(p, n));",
                "(* V0 (ddt (* 2.0 V0)))",
            ),
        ] {
            let mut model = lowered(body);
            let flow = model.flows[0].unwrap();
            let len = model.graph.len();
            let at = (0..len)
                .map(NodeId::from_index)
                .find(|id| shape(&model, *id) == at_shape)
                .unwrap_or_else(|| panic!("{body}: no node {at_shape}"));
            let span = model.graph.node(at).site.start;
            assert_eq!(
                model.split_flows(),
                Err(FlowSplitError { flow, at, span }),
                "{body}"
            );
            assert!(
                model.flow_parts.is_empty() && model.graph.len() == len,
                "{body}: nothing is split"
            );
            // The operating point is still available, with ddt at zero.
            let parameters = model.parameter_values(300.0, &[]).unwrap();
            let point = model
                .operating_point(&Inputs::new(&[0.7], &parameters, 300.0))
                .unwrap();
            assert!(
                point.flows[0].as_ref().unwrap().to_real().is_finite(),
                "{body}"
            );
        }
    }

    #[test]
    fn the_jacobian_of_small_flows_is_their_slope_and_conserves_current() {
        // A branch between p and n with a resistor and a capacitor, and a
        // branch from each of two other nets to ground.
        let mut files = MemProvider::new();
        files.add("d.va", ELECTRICAL);
        let stream = Preprocessor::new(Config::default(), Box::new(files))
            .preprocess_str(
                "m.va",
                &format!(
                    "`include \"d.va\"\nmodule m(p, n, g1, g2);\n  inout p, n, g1, g2;\n  electrical p, n, g1, g2;\n  {PARAMETERS}\n  analog begin\n    I(p, n) <+ V(p, n) / 1.0k + ddt(2.0 * c * V(p, n));\n    I(g1) <+ V(g1) * 3.0;\n    I(g2) <+ -V(g2);\n  end\nendmodule\n"
                ),
            )
            .unwrap();
        let tree = Parser::default().parse(stream).unwrap();
        let mut model = Lowerer::new()
            .lower(&tree)
            .unwrap()
            .into_iter()
            .next()
            .unwrap();
        let [p, n, g1, g2] = ["p", "n", "g1", "g2"].map(|net| model.net(net).unwrap());
        // The voltage inputs, in the order of first reference.
        let between = model
            .voltages
            .iter()
            .position(|v| (v.plus, v.minus) == (p, Some(n)))
            .unwrap();
        let [to_g1, to_g2] = [g1, g2].map(|net| {
            model
                .voltages
                .iter()
                .position(|v| (v.plus, v.minus) == (net, None))
                .unwrap()
        });
        assert_eq!([between, to_g1, to_g2], [0, 1, 2]);
        let parameters = model.parameter_values(300.0, &[]).unwrap();
        let jacobian = model
            .jacobian(&Inputs::new(&[0.7, 1.5, -2.0], &parameters, 300.0))
            .unwrap();
        let (g, cap) = (1e-3, 2.0);
        let pn = jacobian.flows[model
            .branches
            .iter()
            .position(|b| (b.plus, b.minus) == (p, Some(n)))
            .unwrap()]
        .as_ref()
        .unwrap();
        assert_eq!(pn.resistive, [g, 0.0, 0.0]);
        assert_eq!(pn.charge, [cap, 0.0, 0.0]);
        // V(p, n) is the potential of p less that of n, so each part of
        // the current out of p is the negation of the one out of n.
        assert_eq!(jacobian.conductance[p], [g, -g, 0.0, 0.0]);
        assert_eq!(jacobian.capacitance[p], [cap, -cap, 0.0, 0.0]);
        assert_eq!(jacobian.conductance[n], [-g, g, 0.0, 0.0]);
        assert_eq!(jacobian.capacitance[n], [-cap, cap, 0.0, 0.0]);
        // A branch to ground reads its own net alone.
        assert_eq!(jacobian.conductance[g1], &[0.0, 0.0, 3.0, 0.0]);
        assert_eq!(jacobian.capacitance[g1], [0.0; 4]);
        assert_eq!(jacobian.conductance[g2], &[0.0, 0.0, 0.0, -1.0]);
        // A column sums to zero over the nets when its net has no branch
        // to ground: a common shift of p and n changes no current. A net
        // with a grounded branch sends that current to ground instead.
        for matrix in [&jacobian.conductance, &jacobian.capacitance] {
            for column in [p, n] {
                let sum: f64 = matrix.iter().map(|row| row[column]).sum();
                assert_eq!(sum, 0.0, "column {column}");
            }
            let to_ground: f64 = matrix.iter().map(|row| row[g1]).sum();
            assert_eq!(to_ground, matrix[g1][g1]);
        }
        // The net current with respect to the voltage inputs is the signed
        // sum of the branch flows', and the operating point comes along.
        assert_eq!(
            jacobian.currents[n].as_ref().unwrap().charge,
            [-cap, 0.0, 0.0]
        );
        assert_eq!(
            jacobian.currents[g1].as_ref().unwrap().resistive,
            &[0.0, 3.0, 0.0]
        );
        assert_eq!(jacobian.point.currents[p], Some(Value::Real(g * 0.7)));
        assert_eq!(jacobian.point.currents[g2], Some(Value::Real(2.0)));
    }
}
