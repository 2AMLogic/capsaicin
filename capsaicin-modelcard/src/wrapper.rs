//! Resolving a subcircuit that wraps one compiled (Verilog-A) device.
//!
//! An open PDK puts a subcircuit in front of each compiled model: an `N`
//! line, the `.model` card it names, and the `.param` statements both read.
//! [`Library::resolve_wrapper`](crate::Library::resolve_wrapper) evaluates
//! that shape for one call: the model's type, the nodes of the `N` line, and
//! every parameter written on the line and on the card. It does not know any
//! model: binding the names to one, and refusing those it does not have, is
//! the caller's.
//!
//! What the shape does not cover is an error, never a default: an argument
//! the subcircuit does not declare, a second element, a nested call, a
//! `.option scale`, a repeated name, or an expression that does not evaluate
//! to a finite number. A value that a statistical function takes part in is
//! evaluated at its nominal and named in
//! [`WrapperDevice::statistical`], for the caller to accept or refuse.

use std::collections::BTreeMap;

use capsaicin_netlist::expr::normalize_param_name;

use crate::ast::Param;
use crate::error::Error;
use crate::library::{Library, ScopeId};
use crate::resolve::{Bindings, Instance, Passed};

/// What a node of the wrapped element is, seen from the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WrapperNode {
    /// The subcircuit's port at this position: the call connects it.
    Port(usize),
    /// Ground, whatever the call connects.
    Ground,
    /// A node declared `.global`.
    Global(String),
    /// A node of the subcircuit that no port reaches.
    Internal(String),
}

/// The compiled device one call of a wrapper stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct WrapperDevice {
    /// The `N` element's name in its subcircuit.
    pub element: String,
    /// The `.model` card the element names.
    pub card: String,
    /// The card's type: the compiled model.
    pub model_type: String,
    /// The element's nodes, in the order of the line, which is the order of
    /// the model's ports.
    pub nodes: Vec<WrapperNode>,
    /// The parameters of the element line but `m`.
    pub instance_params: BTreeMap<String, f64>,
    /// The parameters of the model card.
    pub model_params: BTreeMap<String, f64>,
    /// The `m` of the element line; 1 when it has none.
    pub multiplier: f64,
    /// The parameters of either line that a statistical function takes part
    /// in; each holds its nominal value.
    pub statistical: Vec<String>,
}

pub(crate) fn resolve_wrapper(lib: &Library, instance: &Instance) -> Result<WrapperDevice, Error> {
    let name = instance.name.to_ascii_lowercase();
    let id = lib
        .find_subckt(ScopeId::ROOT, &name)
        .ok_or_else(|| Error::new(format!("`{name}` is not a subcircuit of this library")))?;
    let scope = lib.scope(id);
    let fail = |message: String| Error::new(message).at(scope.location.clone());
    if lib.scale() != 1.0 {
        return Err(fail(format!(
            "`{name}`: a wrapper under `.option scale` is not supported"
        )));
    }
    let passed: Vec<Passed> = instance
        .params
        .iter()
        .map(|(n, v)| Passed {
            name: normalize_param_name(n).into_boxed_str(),
            value: (*v, None),
            literal: true,
        })
        .collect();
    for given in &passed {
        if !scope.params.iter().any(|p| p.name == given.name) {
            return Err(fail(format!(
                "`{name}` declares no parameter `{}`",
                given.name
            )));
        }
        if !given.value.0.is_finite() {
            return Err(fail(format!("`{name}`: `{}` is not finite", given.name)));
        }
    }
    let [element] = &scope.elements[..] else {
        return Err(fail(format!(
            "`{name}` holds {} elements, not the one compiled device",
            scope.elements.len()
        )));
    };
    if element.kind() != 'n' {
        return Err(Error::new(format!(
            "`{name}` wraps `{}`, not a compiled device",
            element.name
        ))
        .at(element.location.clone()));
    }
    if !scope.subckts.is_empty() {
        return Err(fail(format!("`{name}` defines nested subcircuits")));
    }
    let target = element.target.as_deref().ok_or_else(|| {
        Error::new(format!("`{}` names no model", element.name)).at(element.location.clone())
    })?;
    let card = lib
        .chain(id)
        .find_map(|s| {
            lib.scope(s)
                .models
                .get(target.to_ascii_lowercase().as_str())
        })
        .ok_or_else(|| {
            Error::new(format!("undefined model `{target}`")).at(element.location.clone())
        })?;

    let multiplier_of_call = passed.iter().find(|p| &*p.name == "m").map(|p| p.value);
    let bindings = Bindings::new(lib).enter(scope, &passed, multiplier_of_call)?;
    let mut statistical = Vec::new();
    let mut evaluate = |params: &[Param]| -> Result<BTreeMap<String, f64>, Error> {
        let mut values = BTreeMap::new();
        for param in params {
            let (value, shifted) = param.value.eval_pair(&bindings, &param.location)?;
            if shifted.is_some_and(|s| s != value) {
                statistical.push(param.name.to_string());
            }
            if values.insert(param.name.to_string(), value).is_some() {
                return Err(Error::new(format!("`{}` is written twice", param.name))
                    .at(param.location.clone()));
            }
        }
        Ok(values)
    };
    let mut instance_params = evaluate(&element.params)?;
    let model_params = evaluate(&card.params)?;
    let multiplier = instance_params.remove("m").unwrap_or(1.0);

    let nodes = element
        .nodes
        .iter()
        .map(|node| {
            let node = node.to_ascii_lowercase();
            if let Some(port) = scope
                .ports
                .iter()
                .position(|p| p.eq_ignore_ascii_case(&node))
            {
                WrapperNode::Port(port)
            } else if node == "0" || node == "gnd" {
                WrapperNode::Ground
            } else if lib.is_global_node(&node) {
                WrapperNode::Global(node)
            } else {
                WrapperNode::Internal(node)
            }
        })
        .collect();

    Ok(WrapperDevice {
        element: element.name.to_string(),
        card: card.name.to_string(),
        model_type: card.kind.to_string(),
        nodes,
        instance_params,
        model_params,
        multiplier,
        statistical,
    })
}
