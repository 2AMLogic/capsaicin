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
//! `.option scale`, a repeated name, unparsed model card text, an expression
//! that does not evaluate to a finite number, a conditional block or `.func`
//! definition in the subcircuit or at the top level, or a value that follows
//! `temper`.
//! Expressions require declarations for `pi`, `e`, `time` and `hertz`.
//! Ground and nodes declared global at the top level or in the called
//! wrapper retain their identities even when named as formal ports.
//! Parameters that depend on a draw take their nominal values
//! and are named in [`WrapperDevice::statistical`], even where the draws
//! would cancel or be multiplied by zero.

use std::collections::BTreeMap;

use crate::ast::Param;
use crate::error::Error;
use crate::library::{Library, ScopeId};
use crate::resolve::{Bindings, Instance};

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
    let passed = instance.passed();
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
    if let Some((directive, at)) = scope
        .unsupported_wrapper_directive
        .as_ref()
        .or(lib.root().unsupported_wrapper_directive.as_ref())
    {
        return Err(Error::new(format!("`{name}`: `{directive}` is not supported")).at(at.clone()));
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
    // The subcircuit is defined at the top level, so a card it does not
    // define itself is the library's, and reads only global parameters.
    let key = target.to_ascii_lowercase();
    let local = scope.models.get(key.as_str());
    let card = local
        .or_else(|| lib.root().models.get(key.as_str()))
        .ok_or_else(|| {
            Error::new(format!("undefined model `{target}`")).at(element.location.clone())
        })?;
    if let Some((_, at)) = &card.unparsed {
        return Err(Error::new(format!("unparsed text on `.model {target}`")).at(at.clone()));
    }

    // The call is the outermost one: its `m` is the argument of a declared
    // `m`, and there is no multiplier above it.
    let bindings = Bindings::new(lib).enter(scope, &passed, None)?;
    let global = Bindings::new(lib);
    let card_bindings = if local.is_some() { &bindings } else { &global };
    let mut statistical = Vec::new();
    let mut evaluate =
        |params: &[Param], bindings: &Bindings<'_>| -> Result<BTreeMap<String, f64>, Error> {
            let mut values = BTreeMap::new();
            for param in params {
                let (value, shifted) = bindings.eval_pair(&param.value, &param.location)?;
                if bindings.reads_temperature(&param.value, &param.location)? {
                    return Err(Error::new(format!(
                        "`{}` follows `temper`, which a wrapper cannot",
                        param.name
                    ))
                    .at(param.location.clone()));
                }
                // Whether the draws move the value together says nothing about
                // independent ones, so meeting one at all counts.
                if shifted.is_some() {
                    statistical.push(param.name.to_string());
                }
                if values.insert(param.name.to_string(), value).is_some() {
                    return Err(Error::new(format!("`{}` is written twice", param.name))
                        .at(param.location.clone()));
                }
            }
            Ok(values)
        };
    let mut instance_params = evaluate(&element.params, &bindings)?;
    let model_params = evaluate(&card.params, card_bindings)?;
    let multiplier = instance_params.remove("m").unwrap_or(1.0);

    let nodes = element
        .nodes
        .iter()
        .map(|node| {
            let node = node.to_ascii_lowercase();
            if node == "0" || node == "gnd" {
                WrapperNode::Ground
            } else if lib.is_wrapper_global_node(id, &node) {
                WrapperNode::Global(node)
            } else if let Some(port) = scope
                .ports
                .iter()
                .position(|p| p.eq_ignore_ascii_case(&node))
            {
                WrapperNode::Port(port)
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

/// One diode a subcircuit connects beside its other elements.
#[derive(Clone, Debug, PartialEq)]
pub struct WrapperDiode {
    /// The `D` element's name in its subcircuit.
    pub element: String,
    /// Anode and cathode.
    pub nodes: [WrapperNode; 2],
    /// The parameters of the element line, `area` and `pj` among them, as
    /// written: `.option scale` is not applied. `m` is the effective one: a
    /// call's `m` on a subcircuit that declares none replaces the line's, as
    /// in ngspice-47.
    pub instance_params: BTreeMap<String, f64>,
    /// The parameters of the model card.
    pub model_params: BTreeMap<String, f64>,
}

pub(crate) fn resolve_diodes(
    lib: &Library,
    instance: &Instance,
) -> Result<Vec<WrapperDiode>, Error> {
    let name = instance.name.to_ascii_lowercase();
    let id = lib
        .find_subckt(ScopeId::ROOT, &name)
        .ok_or_else(|| Error::new(format!("`{name}` is not a subcircuit of this library")))?;
    let scope = lib.scope(id);
    // Which arm of an `.if` defines a card or a parameter is not followed.
    if let Some(location) = &scope.conditional_definition {
        return Err(Error::new(format!(
            "subcircuit `{name}` defines a parameter, model or subcircuit inside `.if`, which is not supported"
        ))
        .at(location.clone()));
    }
    let passed = instance.passed();
    // A subcircuit that declares `m` reads the call's; one that does not
    // hands it to its elements.
    let handed_down = passed
        .iter()
        .find(|p| &*p.name == "m" && !scope.params.iter().any(|d| d.name == p.name))
        .map(|p| p.value.0);
    if handed_down.is_some_and(|m| !m.is_finite()) {
        return Err(Error::new(format!("`{name}`: `m` is not finite")).at(scope.location.clone()));
    }
    let bindings = Bindings::new(lib).enter(scope, &passed, None)?;
    let global = Bindings::new(lib);
    let evaluate =
        |params: &[Param], bindings: &Bindings<'_>| -> Result<BTreeMap<String, f64>, Error> {
            params
                .iter()
                .map(|param| {
                    let (value, _) = bindings.eval_pair(&param.value, &param.location)?;
                    Ok((param.name.to_string(), value))
                })
                .collect()
        };
    let mut diodes = Vec::new();
    for element in scope.elements.iter().filter(|e| e.kind() == 'd') {
        let fail = |message: String| Error::new(message).at(element.location.clone());
        if !element.guard.is_empty() {
            return Err(fail(format!("`{}` is inside `.if`", element.name)));
        }
        let target = element
            .target
            .as_deref()
            .ok_or_else(|| fail(format!("`{}` names no model", element.name)))?;
        let key = target.to_ascii_lowercase();
        let local = scope.models.get(key.as_str());
        let card = local
            .or_else(|| lib.root().models.get(key.as_str()))
            .ok_or_else(|| fail(format!("undefined model `{target}`")))?;
        if !card.kind.eq_ignore_ascii_case("d") {
            return Err(fail(format!(
                "`{}`: `.model {target}` is a `{}` card, not a diode's",
                element.name, card.kind
            )));
        }
        if let Some((_, at)) = &card.unparsed {
            return Err(Error::new(format!("unparsed text on `.model {target}`")).at(at.clone()));
        }
        let [anode, cathode] = &element.nodes[..] else {
            return Err(fail(format!("`{}` does not have two nodes", element.name)));
        };
        let node = |node: &str| {
            let node = node.to_ascii_lowercase();
            if node == "0" || node == "gnd" {
                WrapperNode::Ground
            } else if lib.is_wrapper_global_node(id, &node) {
                WrapperNode::Global(node)
            } else if let Some(port) = scope
                .ports
                .iter()
                .position(|p| p.eq_ignore_ascii_case(&node))
            {
                WrapperNode::Port(port)
            } else {
                WrapperNode::Internal(node)
            }
        };
        let card_bindings = if local.is_some() { &bindings } else { &global };
        let mut instance_params = evaluate(&element.params, &bindings)?;
        if let Some(m) = handed_down {
            instance_params.insert("m".to_owned(), m);
        }
        diodes.push(WrapperDiode {
            element: element.name.to_string(),
            nodes: [node(anode), node(cathode)],
            instance_params,
            model_params: evaluate(&card.params, card_bindings)?,
        });
    }
    Ok(diodes)
}
