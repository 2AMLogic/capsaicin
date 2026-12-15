use capsaicin_bench::job::{self, Axis, Job};

fn parse(text: &str) -> Job {
    job::parse(text).unwrap_or_else(|error| panic!("{error}"))
}

fn ids(job: &Job) -> Vec<usize> {
    job.variants().iter().map(|variant| variant.id).collect()
}

#[test]
fn a_comment_only_file_is_an_empty_job_with_one_variant() {
    let job = parse("* nothing to sweep\n\n");
    assert!(job.axes.is_empty());
    assert_eq!(job.count(), 1);
    assert_eq!(ids(&job), [0]);
    assert!(!job.is_monte_carlo());
    assert!(job.lib_file().is_none());
}

#[test]
fn every_axis_kind_parses() {
    let job = parse(
        "* corners\n\
         .sweep lib=sky130.lib.spice:tt,ss,ff\n\
         .sweep temp=-40,27,125\n\
         .sweep param=vdd 1.6 1.8 2.0\n\
         .sweep param=vss from=0 to=0.2 step=0.1\n\
         .sweep monte_carlo count=1000 seed=1 variation=all\n",
    );
    assert_eq!(job.lib_file(), Some("sky130.lib.spice"));
    assert!(job.is_monte_carlo());
    assert_eq!(
        job.axes,
        vec![
            Axis::Lib {
                file: "sky130.lib.spice".to_owned(),
                sections: vec!["tt".to_owned(), "ss".to_owned(), "ff".to_owned()],
            },
            Axis::Temp(vec!["-40".to_owned(), "27".to_owned(), "125".to_owned()]),
            Axis::Param {
                name: "vdd".to_owned(),
                values: vec!["1.6".to_owned(), "1.8".to_owned(), "2.0".to_owned()],
            },
            Axis::Param {
                name: "vss".to_owned(),
                values: vec!["0.0".to_owned(), "0.1".to_owned(), "0.2".to_owned()],
            },
            Axis::MonteCarlo {
                count: 1000,
                seed: 1,
                variation: "all".to_owned(),
            },
        ]
    );
    assert_eq!(job.count(), 3 * 3 * 3 * 3 * 1000);
}

#[test]
fn a_range_axis_stops_at_its_end_and_keeps_the_written_precision() {
    let job = parse(".sweep param=vdd from=1.60 to=2.00 step=0.20\n");
    let Axis::Param { values, .. } = &job.axes[0] else {
        panic!("expected a parameter axis");
    };
    assert_eq!(values, &["1.60", "1.80", "2.00"]);
    assert_eq!(job.count(), 3);
}

#[test]
fn a_range_whose_step_does_not_divide_the_span_stops_before_the_end() {
    let job = parse(".sweep param=x from=0 to=1 step=0.4\n");
    let Axis::Param { values, .. } = &job.axes[0] else {
        panic!("expected a parameter axis");
    };
    assert_eq!(values, &["0.0", "0.4", "0.8"]);
}

#[test]
fn a_range_axis_prints_every_value_with_the_widest_precision_of_its_three_numbers() {
    let job = parse(".sweep param=x from=0 to=2 step=1\n");
    let Axis::Param { values, .. } = &job.axes[0] else {
        panic!("expected a parameter axis");
    };
    assert_eq!(values, &["0", "1", "2"]);
}

#[test]
fn monte_carlo_defaults_its_seed_and_variation() {
    let job = parse(".sweep monte_carlo count=10\n");
    assert_eq!(
        job.axes,
        vec![Axis::MonteCarlo {
            count: 10,
            seed: 1,
            variation: "all".to_owned(),
        }]
    );
    assert_eq!(job.count(), 10);
}

#[test]
fn variants_are_the_cartesian_product_with_the_samples_last() {
    let job = parse(
        ".sweep lib=lib.spice:tt,ss\n\
         .sweep temp=-40,27\n\
         .sweep monte_carlo count=3 seed=100\n",
    );
    let variants = job.variants();
    assert_eq!(ids(&job), (0..12).collect::<Vec<_>>());
    // Sample k at corner c is variant c * count + k.
    let sections = ["tt", "ss"];
    let temperatures = ["-40", "27"];
    for c in 0..4 {
        for k in 0..3 {
            let variant = &variants[c * 3 + k];
            assert_eq!(variant.corner.as_deref(), Some(sections[c / 2]));
            assert_eq!(variant.temp.as_deref(), Some(temperatures[c % 2]));
            assert_eq!(variant.seed, Some(100 + k as u64));
            assert!(variant.params.is_empty());
        }
    }
}

#[test]
fn parameter_variants_carry_their_values() {
    let job = parse(".sweep param=vdd 1.6 1.8\n.sweep param=cl 5f 10f\n");
    let variants = job.variants();
    assert_eq!(variants.len(), 4);
    assert_eq!(
        variants[3].params,
        vec![
            ("vdd".to_owned(), "1.8".to_owned()),
            ("cl".to_owned(), "10f".to_owned())
        ]
    );
    assert_eq!(variants[0].params[1], ("cl".to_owned(), "5f".to_owned()));
}

#[test]
fn a_bad_line_names_its_line_and_what_is_wrong() {
    let errors = [
        (".sweep lib=a.spice\n", "line 1"),
        (".sweep temp\n", "line 1"),
        (".sweep param=v\n", "line 1"),
        (".sweep param=v from=0 to=1\n", "line 1"),
        (".sweep param=v from=1 to=0 step=1\n", "line 1"),
        (".sweep param=v from=0 to=1 step=0\n", "line 1"),
        (".sweep monte_carlo\n", "line 1"),
        (".sweep monte_carlo count=0\n", "line 1"),
        (".sweep monte_carlo count=5 variation=both\n", "line 1"),
        (".sweep bogus=1\n", "line 1"),
        (".tran 1n 10n\n", "line 1"),
        ("* ok\n.sweep temp=27\n.sweep temp=125\n", "line 3"),
        ("* ok\n.sweep lib=a:tt\n.sweep lib=b:ss\n", "line 3"),
        (".sweep monte_carlo count=2\n.sweep temp=27\n", "line 2"),
        (
            ".sweep monte_carlo count=2\n.sweep monte_carlo count=3\n",
            "line 2",
        ),
    ];
    for (text, expected) in errors {
        let error = job::parse(text).expect_err(text);
        assert!(error.contains(expected), "{text:?}: {error}");
    }
}
