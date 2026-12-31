//! The conversion of a transient result into the form the oracle writes.

use capsaicin::transient::TranResult;
use capsaicin_diff::raw::{Data, Plot, Variable};

/// A real variable called `name`, as a plot lists it.
pub fn variable(name: &str) -> Variable {
    Variable {
        name: name.to_owned(),
        kind: String::new(),
        extra: Vec::new(),
    }
}

/// The result as a plot of the form the oracle writes: `time`, then every
/// signal of the result.
pub fn plot(result: &TranResult) -> Plot {
    let mut variables = vec![variable("time")];
    let mut columns = vec![result.times().to_vec()];
    for name in result.names() {
        variables.push(variable(name));
        columns.push(result.signal(name).unwrap());
    }
    Plot {
        title: String::new(),
        date: None,
        command: None,
        plot_name: None,
        flags: vec!["real".to_owned()],
        n_points: result.times().len(),
        variables,
        data: Data::Real(columns),
    }
}
