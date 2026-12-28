//! Binding a generated device: the defaults, the overrides by name, the
//! ranges, and the errors, each naming the parameter. The values `bind`
//! gives are compared with `Model::parameter_values` of the lowered fixture,
//! and no invalid value reaches `evaluate`: every path into a block, by
//! instance or by column, checks the same ranges.

mod common;

use capsaicin::newton::{Block, Linearized};
use capsaicin_verilog_a::graph::Value;
use capsaicin_verilog_a_devices::generated::smoke_diode::{
    SmokeDiode, SmokeDiodeColumns, SmokeDiodeInstance,
};
use capsaicin_verilog_a_devices::generated::smoke_resistor::{
    SmokeResistor, SmokeResistorColumns, SmokeResistorInstance,
};
use capsaicin_verilog_a_devices::{Argument, BindError};

const KELVIN: f64 = 300.15;

/// The real of a parameter value.
fn real(value: &Value) -> f64 {
    match value {
        Value::Real(x) => *x,
        other => panic!("a real, found {other:?}"),
    }
}

#[test]
fn the_resistor_binds_its_defaults_and_its_overrides_by_name() {
    let model = common::model(common::RESISTOR);
    let defaults = SmokeResistorInstance::bind(KELVIN, &[]).unwrap();
    assert_eq!(defaults.r, 1.0e3);
    assert_eq!(defaults.tc1, 0.0);
    assert_eq!(defaults.count, 1);
    assert_eq!(defaults.model_name, "smoke_resistor");
    assert_eq!(defaults.temperature, KELVIN);

    let overrides: Vec<(&str, Argument)> = vec![
        ("tc1", Argument::from(-0.02)),
        ("model_name", Argument::from("other")),
        ("count", Argument::from(4)),
        ("r", Argument::from(2.5e3)),
    ];
    let instance = SmokeResistorInstance::bind(350.15, &overrides).unwrap();
    assert_eq!(instance.r, 2.5e3);
    assert_eq!(instance.tc1, -0.02);
    assert_eq!(instance.count, 4);
    assert_eq!(instance.model_name, "other");
    assert_eq!(instance.temperature, 350.15);

    // The same values the compiler's own binding gives.
    let values = model
        .parameter_values(350.15, &common::indexed(&model, &overrides))
        .unwrap();
    assert_eq!(real(&values[0]), instance.r);
    assert_eq!(real(&values[1]), instance.tc1);
    assert_eq!(values[2], Value::Integer(instance.count));
    assert_eq!(values[3], Value::String(instance.model_name.clone()));
    let values = model.parameter_values(KELVIN, &[]).unwrap();
    assert_eq!(real(&values[0]), defaults.r);
    assert_eq!(values[2], Value::Integer(defaults.count));

    // An integer given as a real rounds, as the graph converts it (LRM 4.2.1.1).
    let rounded = SmokeResistorInstance::bind(KELVIN, &[("count", Argument::from(2.6))]).unwrap();
    assert_eq!(rounded.count, 3);
    let values = model
        .parameter_values(
            KELVIN,
            &common::indexed(&model, &[("count", Argument::from(2.6))]),
        )
        .unwrap();
    assert_eq!(values[2], Value::Integer(3));
    // A real given as an integer keeps its value.
    let integral = SmokeResistorInstance::bind(KELVIN, &[("r", Argument::Integer(2000))]).unwrap();
    assert_eq!(integral.r, 2000.0);
}

#[test]
fn the_diode_binds_its_defaults_and_its_overrides_by_name() {
    let model = common::model(common::DIODE);
    let defaults = SmokeDiodeInstance::bind(KELVIN, &[]).unwrap();
    assert_eq!(defaults.is, 1.0e-14);
    assert_eq!(defaults.n, 1.0);
    let instance = SmokeDiodeInstance::bind(
        350.15,
        &[("n", Argument::from(1.2)), ("is", Argument::from(1e-9))],
    )
    .unwrap();
    assert_eq!(instance.is, 1e-9);
    assert_eq!(instance.n, 1.2);
    let values = model
        .parameter_values(
            350.15,
            &common::indexed(
                &model,
                &[("n", Argument::from(1.2)), ("is", Argument::from(1e-9))],
            ),
        )
        .unwrap();
    assert_eq!(real(&values[0]), instance.is);
    assert_eq!(real(&values[1]), instance.n);
}

#[test]
fn an_unknown_name_is_diagnosed_with_the_name() {
    let error = SmokeDiodeInstance::bind(KELVIN, &[("iss", Argument::from(1e-14))]).unwrap_err();
    assert_eq!(error, BindError::unknown("smoke_diode", "iss"));
    assert_eq!(error.to_string(), "smoke_diode has no parameter 'iss'");
    let error = SmokeResistorInstance::bind(KELVIN, &[("nope", Argument::from(1.0))]).unwrap_err();
    assert_eq!(error.to_string(), "smoke_resistor has no parameter 'nope'");
}

#[test]
fn a_wrong_type_is_diagnosed_with_the_name() {
    let error =
        SmokeDiodeInstance::bind(KELVIN, &[("is", Argument::from("fourteen"))]).unwrap_err();
    assert_eq!(
        error,
        BindError::wrong_type("smoke_diode", "is", Argument::from("fourteen"))
    );
    assert_eq!(
        error.to_string(),
        "the value \"fourteen\" has the wrong type for parameter 'is' of smoke_diode"
    );
    // A real that rounds to no 32-bit integer is the wrong type for an integer parameter.
    let error =
        SmokeResistorInstance::bind(KELVIN, &[("count", Argument::from(1e30))]).unwrap_err();
    assert_eq!(
        error,
        BindError::wrong_type("smoke_resistor", "count", Argument::from(1e30))
    );
    let error =
        SmokeResistorInstance::bind(KELVIN, &[("count", Argument::from(f64::NAN))]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the value NaN has the wrong type for parameter 'count' of smoke_resistor"
    );
    // A number is the wrong type for a string parameter.
    let error =
        SmokeResistorInstance::bind(KELVIN, &[("model_name", Argument::from(1))]).unwrap_err();
    assert_eq!(
        error,
        BindError::wrong_type("smoke_resistor", "model_name", Argument::from(1))
    );
    assert_eq!(
        common::model(common::RESISTOR)
            .parameter_values(
                KELVIN,
                &common::indexed(
                    &common::model(common::RESISTOR),
                    &[("model_name", Argument::from(1))]
                )
            )
            .unwrap_err()
            .to_string(),
        "the value 1 has the wrong type for parameter 3"
    );
}

#[test]
fn a_value_out_of_range_or_excluded_is_diagnosed_with_the_name() {
    let error = SmokeResistorInstance::bind(KELVIN, &[("r", Argument::from(0.0))]).unwrap_err();
    assert_eq!(
        error,
        BindError::out_of_range("smoke_resistor", "r", Argument::from(0.0))
    );
    assert_eq!(
        error.to_string(),
        "the value 0 is out of range for parameter 'r' of smoke_resistor"
    );
    for value in [-1.0, -1e-300] {
        let error =
            SmokeResistorInstance::bind(KELVIN, &[("r", Argument::from(value))]).unwrap_err();
        assert!(
            matches!(error, BindError::OutOfRange { ref parameter, .. } if parameter == "r"),
            "{value}: {error}"
        );
    }
    // An infinite value is refused before its range is read, where the
    // compiler's binding refuses it through the range.
    let error =
        SmokeResistorInstance::bind(KELVIN, &[("r", Argument::from(f64::INFINITY))]).unwrap_err();
    assert_eq!(error, BindError::not_finite("smoke_resistor", "r"));
    let error = common::model(common::RESISTOR)
        .parameter_values(
            KELVIN,
            &common::indexed(
                &common::model(common::RESISTOR),
                &[("r", Argument::from(f64::INFINITY))],
            ),
        )
        .unwrap_err();
    assert!(
        matches!(
            error,
            capsaicin_verilog_a::ParameterError::OutOfRange { .. }
        ),
        "{error}"
    );
    // `count = 2` is excluded; 0 and -1 are below the interval; the bounds themselves are in.
    let error = SmokeResistorInstance::bind(KELVIN, &[("count", Argument::from(2))]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the value 2 is out of range for parameter 'count' of smoke_resistor"
    );
    for value in [0, -1] {
        let error =
            SmokeResistorInstance::bind(KELVIN, &[("count", Argument::from(value))]).unwrap_err();
        assert!(
            matches!(error, BindError::OutOfRange { ref parameter, .. } if parameter == "count"),
            "{value}: {error}"
        );
    }
    for value in [1, 3, i32::MAX] {
        SmokeResistorInstance::bind(KELVIN, &[("count", Argument::from(value))]).unwrap();
    }
    // A closed interval keeps its ends.
    for value in [-0.1, 0.1] {
        let instance =
            SmokeResistorInstance::bind(KELVIN, &[("tc1", Argument::from(value))]).unwrap();
        assert_eq!(instance.tc1, value);
    }
    let error =
        SmokeResistorInstance::bind(KELVIN, &[("tc1", Argument::from(0.1000001))]).unwrap_err();
    assert!(matches!(error, BindError::OutOfRange { ref parameter, .. } if parameter == "tc1"));
    // An open interval keeps its interior only.
    let error = SmokeDiodeInstance::bind(KELVIN, &[("is", Argument::from(0.0))]).unwrap_err();
    assert!(matches!(error, BindError::OutOfRange { ref parameter, .. } if parameter == "is"));
    let error = SmokeDiodeInstance::bind(KELVIN, &[("n", Argument::from(0.0))]).unwrap_err();
    assert!(matches!(error, BindError::OutOfRange { ref parameter, .. } if parameter == "n"));
    let error = SmokeDiodeInstance::bind(KELVIN, &[("n", Argument::from(-1.0))]).unwrap_err();
    assert!(matches!(error, BindError::OutOfRange { ref parameter, .. } if parameter == "n"));
}

#[test]
fn a_parameter_given_twice_is_diagnosed() {
    let error = SmokeDiodeInstance::bind(
        KELVIN,
        &[
            ("n", Argument::from(1.0)),
            ("is", Argument::from(1e-14)),
            ("n", Argument::from(2.0)),
        ],
    )
    .unwrap_err();
    assert_eq!(error, BindError::duplicate("smoke_diode", "n"));
    assert_eq!(
        error.to_string(),
        "parameter 'n' of smoke_diode is given twice"
    );
}

#[test]
fn a_column_of_the_wrong_length_is_diagnosed_with_its_parameter() {
    let error = SmokeResistor::new(SmokeResistorColumns {
        r: vec![1e3, 2e3],
        tc1: vec![0.0],
        count: vec![1, 1, 1],
        mfactor: vec![1.0; 2],
        temperature: vec![KELVIN, KELVIN],
    })
    .unwrap_err();
    assert_eq!(error, BindError::length("smoke_resistor", "tc1", 2, 1));
    assert_eq!(
        error.to_string(),
        "the column of parameter 'tc1' of smoke_resistor has 1 entries where temperature has 2"
    );
    let error = SmokeDiode::new(SmokeDiodeColumns {
        is: vec![1e-14],
        n: vec![1.0, 1.0],
        mfactor: vec![1.0; 2],
        temperature: vec![KELVIN, KELVIN],
    })
    .unwrap_err();
    assert_eq!(error, BindError::length("smoke_diode", "is", 2, 1));
    // Equal lengths bind.
    SmokeDiode::new(SmokeDiodeColumns {
        is: vec![1e-14, 1e-14],
        n: vec![1.0, 1.0],
        mfactor: vec![1.0; 2],
        temperature: vec![KELVIN, KELVIN],
    })
    .unwrap();
}

#[test]
fn no_invalid_value_reaches_evaluate_by_any_path() {
    // A value out of range in a column.
    for column in [
        SmokeResistorColumns {
            r: vec![1e3, 0.0],
            tc1: vec![0.0, 0.0],
            count: vec![1, 1],
            mfactor: vec![1.0; 2],
            temperature: vec![KELVIN, KELVIN],
        },
        SmokeResistorColumns {
            r: vec![1e3, 1e3],
            tc1: vec![0.0, 0.0],
            count: vec![1, 2],
            mfactor: vec![1.0; 2],
            temperature: vec![KELVIN, KELVIN],
        },
        SmokeResistorColumns {
            r: vec![1e3, 1e3],
            tc1: vec![0.0, f64::NAN],
            count: vec![1, 1],
            mfactor: vec![1.0; 2],
            temperature: vec![KELVIN, KELVIN],
        },
    ] {
        let error = SmokeResistor::new(column).unwrap_err();
        assert!(
            matches!(
                error,
                BindError::OutOfRange { .. } | BindError::NotFinite { .. }
            ),
            "{error}"
        );
    }
    let error = SmokeDiode::new(SmokeDiodeColumns {
        is: vec![1e-14, f64::INFINITY],
        n: vec![1.0, 1.0],
        mfactor: vec![1.0; 2],
        temperature: vec![KELVIN, KELVIN],
    })
    .unwrap_err();
    assert_eq!(error, BindError::not_finite("smoke_diode", "is"));
    assert_eq!(
        error.to_string(),
        "the value of parameter 'is' of smoke_diode is not finite"
    );
    // An instance built by hand with a value `bind` would refuse.
    let instance = SmokeResistorInstance {
        r: -5.0,
        tc1: 0.0,
        count: 1,
        model_name: String::from("smoke_resistor"),
        temperature: KELVIN,
        mfactor: 1.0,
    };
    let error = SmokeResistor::from_instances(&[instance]).unwrap_err();
    assert_eq!(
        error,
        BindError::out_of_range("smoke_resistor", "r", Argument::from(-5.0))
    );
}

#[test]
fn a_block_evaluates_its_bound_instances() {
    let first = SmokeResistorInstance::bind(300.15, &[("r", Argument::from(1.0e3))]).unwrap();
    let second = SmokeResistorInstance::bind(
        373.15,
        &[("count", Argument::from(3)), ("tc1", Argument::from(0.01))],
    )
    .unwrap();
    let block = SmokeResistor::from_instances(&[first, second]).unwrap();
    assert_eq!(block.terminals(), 2);
    assert_eq!(block.lanes(), 2);
    let out = common::evaluate(
        &block,
        2,
        |lane, terminal| {
            if terminal == 0 {
                f64::from(lane as i32) + 1.0
            } else {
                0.0
            }
        },
        0.0,
    );
    // 1 V over 1 kOhm.
    assert!((out.current(0, 0) - 1e-3).abs() < 1e-15);
    // 2 V over 3 * 1 kOhm * (1 + 0.01 * 100) = 6 kOhm.
    assert!((out.current(0, 1) - 1.0 / 3.0e3).abs() < 1e-15);
    assert!((out.conductance(0, 0, 1) - 1.0 / 6.0e3).abs() < 1e-18);
    assert_eq!(out.current(1, 1), -out.current(0, 1));

    // More instances to evaluate than lanes bound is a contract failure, not a wrong value.
    let mut out = Linearized::new(2, 3);
    let v = [0.0; 6];
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        block.evaluate(&v, 0.0, &mut out);
    }));
    assert!(
        result.is_err(),
        "evaluating three instances on two lanes panics"
    );
    let mut out = Linearized::new(2, 0);
    block.evaluate(&[], 0.0, &mut out);
    assert_eq!(out.lanes(), 0);

    let diodes = SmokeDiode::from_instances(&[
        SmokeDiodeInstance::bind(KELVIN, &[]).unwrap(),
        SmokeDiodeInstance::bind(KELVIN, &[("is", Argument::from(1e-12))]).unwrap(),
    ])
    .unwrap();
    let out = common::evaluate(
        &diodes,
        2,
        |_, terminal| if terminal == 0 { 0.6 } else { 0.0 },
        0.0,
    );
    assert!(
        out.current(0, 1) / out.current(0, 0) > 99.0
            && out.current(0, 1) / out.current(0, 0) < 101.0
    );
}

#[test]
fn nonfinite_temperatures_fail_on_every_construction_path() {
    for t in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        let expected = BindError::not_finite("smoke_diode", "$temperature");
        assert_eq!(SmokeDiodeInstance::bind(t, &[]).unwrap_err(), expected);
        let mut instance = SmokeDiodeInstance::bind(KELVIN, &[]).unwrap();
        instance.temperature = t;
        assert_eq!(
            SmokeDiode::from_instances(&[instance]).unwrap_err(),
            expected
        );
        let columns = SmokeDiodeColumns {
            mfactor: vec![1.0; 2],
            temperature: vec![KELVIN, t],
            is: vec![1.0e-14; 2],
            n: vec![1.0; 2],
        };
        assert_eq!(SmokeDiode::new(columns).unwrap_err(), expected);
    }
}

/// The multiplier of the instance binds by `$mfactor` (LRM 9.18): one unless
/// given, a positive finite real, and every error names `$mfactor`. The
/// block is as many instances as the multiplier says.
#[test]
fn the_multiplier_binds_by_name() {
    let defaults = SmokeDiodeInstance::bind(KELVIN, &[]).unwrap();
    assert_eq!(defaults.mfactor, 1.0);
    let four = SmokeDiodeInstance::bind(KELVIN, &[("$mfactor", Argument::from(4.0))]).unwrap();
    assert_eq!((four.mfactor, four.is, four.n), (4.0, 1.0e-14, 1.0));
    // An integer multiplier converts, as a real parameter's value does.
    let two = SmokeDiodeInstance::bind(KELVIN, &[("$mfactor", Argument::from(2))]).unwrap();
    assert_eq!(two.mfactor, 2.0);
    for (value, error) in [
        (
            Argument::from(0.0),
            BindError::out_of_range("smoke_diode", "$mfactor", Argument::from(0.0)),
        ),
        (
            Argument::from(-1.0),
            BindError::out_of_range("smoke_diode", "$mfactor", Argument::from(-1.0)),
        ),
        (
            Argument::from(f64::NAN),
            BindError::not_finite("smoke_diode", "$mfactor"),
        ),
        (
            Argument::from(f64::INFINITY),
            BindError::not_finite("smoke_diode", "$mfactor"),
        ),
        (
            Argument::from("four"),
            BindError::wrong_type("smoke_diode", "$mfactor", Argument::from("four")),
        ),
    ] {
        assert_eq!(
            SmokeDiodeInstance::bind(KELVIN, &[("$mfactor", value.clone())]).unwrap_err(),
            error,
            "{value}"
        );
    }
    let error =
        SmokeDiodeInstance::bind(KELVIN, &[("$mfactor", Argument::from(-1.0))]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the value -1 is out of range for parameter '$mfactor' of smoke_diode"
    );
    let duplicate = SmokeDiodeInstance::bind(
        KELVIN,
        &[
            ("$mfactor", Argument::from(2.0)),
            ("$mfactor", Argument::from(3.0)),
        ],
    )
    .unwrap_err();
    assert_eq!(duplicate, BindError::duplicate("smoke_diode", "$mfactor"));
    // The column of the multiplier is checked like the others.
    let mut columns = SmokeDiodeColumns {
        is: vec![1.0e-14],
        n: vec![1.0],
        temperature: vec![KELVIN],
        mfactor: vec![1.0, 1.0],
    };
    assert_eq!(
        SmokeDiode::new(columns).unwrap_err(),
        BindError::length("smoke_diode", "$mfactor", 1, 2)
    );
    // Two instances in parallel draw twice the current of one, with twice
    // the conductance, at the default inputs otherwise.
    let one =
        SmokeDiode::from_instances(&[SmokeDiodeInstance::bind(KELVIN, &[]).unwrap()]).unwrap();
    columns = SmokeDiodeColumns {
        is: vec![1.0e-14],
        n: vec![1.0],
        temperature: vec![KELVIN],
        mfactor: vec![2.0],
    };
    let two = SmokeDiode::new(columns).unwrap();
    let a = common::evaluate(&one, 1, |_, _| 0.6, 0.0);
    let b = common::evaluate(&two, 1, |_, _| 0.6, 0.0);
    assert_eq!(b.current(0, 0), 2.0 * a.current(0, 0));
    assert_eq!(b.conductance(0, 0, 0), 2.0 * a.conductance(0, 0, 0));
    // With gmin, the shunt scales as the current does.
    let a = common::evaluate(&one, 1, |_, _| 0.6, 1.0e-3);
    let b = common::evaluate(&two, 1, |_, _| 0.6, 1.0e-3);
    assert_eq!(b.current(1, 0), 2.0 * a.current(1, 0));
}

/// The simulation parameters a block carries are the ones `$simparam`
/// reads (LRM 9.15): a supplied value, else the fallback, else NaN with
/// the lane invalid; and the multiplier names pass `check_names`.
#[test]
fn simulation_parameters_and_multiplier_names_bind() {
    use capsaicin_verilog_a_devices::support::{self, Simparam};
    let simparams = |name: &str, value: f64| Simparam {
        name: name.to_owned(),
        value,
    };
    let found = [simparams("gmin", 1.0e-12)];
    assert_eq!(support::simparameter(&found, "gmin", Some(1.0)), 1.0e-12);
    assert_eq!(support::simparameter(&found, "gmin", None), 1.0e-12);
    assert_eq!(support::simparameter(&found, "other", Some(1.0)), 1.0);
    assert!(support::simparameter(&found, "other", None).is_nan());
    assert!(support::has_simparameter(&found, "gmin"));
    assert!(!support::has_simparameter(&found, "other"));
    assert_eq!(support::simparameter_slope(&found, "gmin", 7.0), 0.0);
    assert_eq!(support::simparameter_slope(&found, "other", 7.0), 7.0);
    // An empty block carries none.
    let block =
        SmokeDiode::from_instances(&[SmokeDiodeInstance::bind(KELVIN, &[]).unwrap()]).unwrap();
    assert!(block.simparams.is_empty());
    // The multiplier names are accepted beside the parameters, and refused
    // when they are not among them.
    let overrides = [
        ("$mfactor", Argument::from(2.0)),
        ("is", Argument::from(1.0)),
    ];
    assert_eq!(
        support::check_names(
            "smoke_diode",
            &overrides,
            &SmokeDiode::PARAMETERS,
            &SmokeDiode::NOT_OVERRIDABLE,
            &SmokeDiode::MULTIPLIER_NAMES,
        ),
        Ok(())
    );
    assert_eq!(
        support::check_names(
            "smoke_diode",
            &overrides,
            &SmokeDiode::PARAMETERS,
            &SmokeDiode::NOT_OVERRIDABLE,
            &[],
        ),
        Err(BindError::unknown("smoke_diode", "$mfactor"))
    );
    assert_eq!(SmokeDiode::MULTIPLIER_NAMES, ["$mfactor"]);
}
