//! A PDK wrapper resolved by the model-card reader, as the card and instance
//! the BSIM4 core takes. The BSIM4 device harness and the circuit harness
//! share it.

use capsaicin::bsim4::{Instance, Params, Polarity};
use capsaicin_modelcard::{ResolvedInstance, SeriesResistance};

/// The series resistors a wrapper puts at its ports.
pub type Series = [Option<SeriesResistance>; 4];

/// The DC core's card and instance of one MOSFET the reader resolved.
pub fn resolved(
    deck_name: &str,
    name: &str,
    temp: f64,
    fet: ResolvedInstance,
) -> (Params, Polarity, Instance, String, Series) {
    assert_eq!(fet.level, Some(54.0), "{deck_name}: level");
    assert!(!fet.statistical, "{deck_name}: {name} is statistical");
    let polarity = match fet.kind.as_str() {
        "nmos" => Polarity::Nmos,
        "pmos" => Polarity::Pmos,
        other => panic!("{deck_name}: model type {other}"),
    };
    let mut params = Params::with_polarity(polarity);
    // The oracle runs the 4.5.0 code for `version = 4.5` and its 4.6.5
    // code for every release of the 4.6 line; without `version` it runs
    // 4.8.3, a model the DC core does not build (`docs/bsim4.md`). The
    // release is set first, so an omitted `ud` takes its default.
    let version = fet
        .param("version")
        .unwrap_or_else(|| panic!("{deck_name}: the card declares no version"));
    assert!(
        params.set("version", version),
        "{deck_name}: version {version} is outside the DC core"
    );
    // A PDK card carries the capacitance, noise, junction and tunnelling
    // parameters too; the DC core reads what it implements and the rest
    // does not reach the channel current.
    for (name, value) in &fet.params {
        if !params.set(name, *value) && *value != 0.0 {
            if let Some(base) = name.strip_prefix(['l', 'w', 'p']) {
                assert!(
                    !Params::names().any(|param| param == base),
                    "{deck_name}: unhandled geometry coefficient {name}"
                );
            }
        }
    }
    let mut instance = Instance {
        temp,
        ..Instance::default()
    };
    for (name, value) in &fet.instance_params {
        assert!(
            instance.set(name, *value),
            "{deck_name}: {name} is outside the DC core"
        );
    }
    instance.w = fet.w;
    instance.l = fet.l;
    (
        params,
        polarity,
        instance,
        fet.ngspice_name(name),
        fet.series,
    )
}
