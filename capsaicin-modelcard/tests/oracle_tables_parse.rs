//! The parser of ngspice's `showmod` and `show` tables on fixed printouts,
//! so it runs without the PDKs or ngspice.

mod oracle_tables;

use oracle_tables::{parse_show, parse_showmod};

const SHOWMOD: &str = "\
 BSIM4v5 models (Berkeley Short Channel IGFET Model-4)
      model           nfet_06v0.1

     capmod                     2
      tvoff                     0
    lintnoi <<NAN, error = 7>>
       wmin                 3e-07
       wmax           0.000100001

 BSIM4v5 models (Berkeley Short Channel IGFET Model-4)
      model x14:sky130_fd_pr__nfe x13:sky130_fd_pr__nfe x12:sky130_fd_pr__nfe

     capmod                     2                     2                     2
       lmin               1.8e-07               1.5e-07               1.5e-07
       lmax               2.5e-07               1.8e-07               1.8e-07
";

#[test]
fn showmod_tables() {
    let tables = parse_showmod(SHOWMOD);
    assert_eq!(tables.len(), 4);
    assert_eq!(tables[0].label, "nfet_06v0.1");
    assert_eq!(tables[0].params["capmod"], 2.0);
    assert_eq!(tables[0].params["wmin"], 3e-7);
    assert_eq!(tables[0].params["wmax"], 1.00001e-4);
    assert_eq!(tables[0].params["tvoff"], 0.0);
    assert!(
        !tables[0].params.contains_key("lintnoi"),
        "an unprintable value is absent"
    );
    assert_eq!(tables[1].label, "x14:sky130_fd_pr__nfe");
    assert_eq!(tables[1].params["lmin"], 1.8e-07);
    assert_eq!(tables[1].params["lmax"], 2.5e-07);
    assert_eq!(tables[2].params["lmax"], 1.8e-07);
    assert_eq!(tables[3].params["lmax"], 1.8e-07);
    assert!(parse_showmod("no tables here").is_empty());
}

#[test]
fn a_model_row_inside_a_show_table_is_not_a_header() {
    let text = format!("{SHOWMOD}\n{SHOW}");
    assert_eq!(parse_showmod(&text).len(), 4);
    assert_eq!(parse_show(&text).len(), 2);
}

const SHOW: &str = "\
 BSIM4v5: Berkeley Short Channel IGFET Model-4
     device               m.x2.m0               m.x1.m0
      model           nfet_06v0.1           nfet_06v0.0
          l                 7e-07                 1e-06
          w                 1e-06                 1e-06
          m                     1                     1
         nf                     1                     1
         sa                     0                     0
         sb                     0                     0
         sd                     0                     0
        sca                     0                     0
        scb                     0                     0
        scc                     0                     0
         sc                     0                     0
        min                     0                     0
         ad                     0                     0
         as                     0                     0
         pd                     0                     0
         ps                     0                     0
        nrd                     0                     0
        nrs                     0                     0
        off                     0                     0
       rbdb                    50                    50
       rbsb                    50                    50
       rbpb                    50                    50
       rbps                    50                    50
       rbpd                    50                    50
     delvto                    -0                    -0
      mulu0                     1                     1
        xgw                     0                     0
      ngcon                     1                     1
   trnqsmod                     0                     0
   acnqsmod                     0                     0
   rbodymod                     0                     0
   rgatemod                     0                     0
     geomod                     0                     0
    rgeomod                     0                     0
       gmbs           7.51055e-06           5.41591e-06
         gm           1.74806e-05           1.16472e-05
        gds           2.84752e-05           1.89235e-05
      vdsat              0.205421              0.217436
        vth              0.711081               0.71145
         id           4.11434e-06           2.68401e-06

something else
";

#[test]
fn show_tables() {
    let shown = parse_show(SHOW);
    assert_eq!(shown.len(), 2);
    assert_eq!(shown[0].label, "m.x2.m0");
    assert_eq!(shown[0].model, "nfet_06v0.1");
    assert_eq!(shown[0].params["l"], 7e-7);
    assert_eq!(shown[0].params["m"], 1.0);
    assert_eq!(shown[0].params["id"], 4.11434e-6);
    assert_eq!(shown[0].params["delvto"], 0.0);
    assert!(
        !shown[0].params.contains_key("model"),
        "the model row is not a number"
    );
    assert_eq!(shown[1].model, "nfet_06v0.0");
    assert_eq!(shown[1].params["l"], 1e-6);
}
