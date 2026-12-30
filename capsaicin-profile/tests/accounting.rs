use capsaicin_profile::accounting::{scan, Marker};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn parses_the_transient_accounting_block() {
    let text = fixture("rc_tiny.log");
    let log = scan(&text);
    let acct = log.accounting.expect("accounting block");

    assert_eq!(acct.elapsed_s, 0.002);
    assert_eq!(acct.netlist_loading_s, 0.000185794);
    assert_eq!(acct.netlist_prep_s, 5.5895e-05);
    assert_eq!(acct.netlist_parsing_s, 3.9254e-05);
    assert_eq!(acct.total_analysis_s, 0.000530801);
    assert_eq!(acct.transient_analysis_s, 0.000452687);
    assert_eq!(acct.matrix_load_s, 8.92853e-05);
    assert_eq!(acct.matrix_sync_s, 0.0);
    assert_eq!(acct.matrix_reorder_s, 3.42296e-06);
    assert_eq!(acct.matrix_factor_s, 2.76222e-05);
    assert_eq!(acct.matrix_solve_s, 2.67143e-05);
    assert_eq!(acct.transient_load_s, 8.72364e-05);
    assert_eq!(acct.transient_factor_s, 2.70722e-05);
    assert_eq!(acct.transient_solve_s, 2.61881e-05);
    assert_eq!(acct.transient_trunc_s, 6.41516e-05);
    assert_eq!(acct.ac_analysis_s, 0.0);
    assert_eq!(acct.total_iterations, 497);
    assert_eq!(acct.transient_iterations, 494);
    assert_eq!(acct.transient_last_point_iterations, 0);
    assert_eq!(acct.equations, 5);
    assert_eq!(acct.original_nonzeros, 9);
    assert_eq!(acct.fillin_nonzeros, 0);
    assert_eq!(acct.transient_timepoints, 248);
    assert_eq!(acct.accepted_timepoints, 246);
    assert_eq!(acct.rejected_timepoints, 2);
    assert_eq!(acct.deck_lines, 12);
    assert_eq!(acct.nominal_temp_c, 27.0);
    assert_eq!(acct.operating_temp_c, 27.0);
    assert_eq!(
        acct.raw.get("Matrix load time").map(String::as_str),
        Some("8.92853E-05")
    );
}

#[test]
fn parses_an_operating_point_run_without_transient() {
    let text = fixture("op_only.log");
    let log = scan(&text);
    let acct = log.accounting.expect("accounting block");

    assert_eq!(acct.total_iterations, 8);
    assert_eq!(acct.equations, 6);
    assert_eq!(acct.transient_analysis_s, 0.0);
    assert_eq!(acct.transient_timepoints, 0);
    assert_eq!(acct.total_analysis_s, 7.945e-05);
}

#[test]
fn a_log_without_the_block_has_no_accounting() {
    for name in [
        "tran_only_plain.log",
        "control_section_plain.log",
        "control_quit_rawfile.log",
        "bad_device.log",
    ] {
        let log = scan(&fixture(name));
        assert!(log.accounting.is_none(), "{name}");
    }
}

#[test]
fn a_partial_block_is_not_accounting() {
    let log = scan("Circuit: x\nDoing analysis at TEMP = 27 and TNOM = 27\nTotal analysis time (seconds) = 1\n");
    assert!(log.accounting.is_none());

    let log =
        scan("Circuit: x\nTotal elapsed time (seconds) = 1\nTotal analysis time (seconds) = 1\n");
    assert!(log.accounting.is_none());
}

#[test]
fn finds_the_markers_of_a_transient_run() {
    let text = fixture("rc_tiny.log");
    let log = scan(&text);

    let circuit = log.spans(Marker::Circuit).next().expect("circuit marker");
    assert!(text[circuit.0..circuit.1].starts_with("Circuit: "));
    assert_eq!(log.count(Marker::DoingAnalysis), 1);
    assert_eq!(log.solver_name(), Some("SPARSE 1.3"));
    assert_eq!(log.count(Marker::TransientStart), 1);
    assert_eq!(log.data_rows(), vec![246]);
    assert!(!log.has(Marker::ControlSection));
    assert!(!log.has(Marker::NoSimulations));
    assert!(!log.has(Marker::ParseError));
    assert!(!log.has(Marker::RawFile));
    assert_eq!(log.error_lines.clone(), Vec::<String>::new());
}

#[test]
fn an_operating_point_run_has_no_transient_start() {
    let log = scan(&fixture("op_only.log"));

    assert_eq!(log.count(Marker::TransientStart), 0);
    assert_eq!(log.data_rows(), vec![1]);
}

#[test]
fn recognises_a_control_section_run_without_print_lines() {
    let log = scan(&fixture("control_section_plain.log"));

    assert!(log.has(Marker::ControlSection));
    assert_eq!(log.count(Marker::DoingAnalysis), 1);
    assert_eq!(log.data_rows(), vec![21]);
    assert!(log.accounting.is_none());
}

#[test]
fn recognises_the_rawfile_rerun_of_a_control_section_deck() {
    let log = scan(&fixture("control_section_rawfile.log"));

    assert!(log.has(Marker::RawFile));
    assert_eq!(log.count(Marker::DoingAnalysis), 2);
    assert!(!log.has(Marker::ControlSection));
    assert_eq!(log.data_rows(), vec![21]);
    assert!(log.accounting.is_some());
}

#[test]
fn recognises_a_deck_batch_mode_refuses_to_run() {
    let log = scan(&fixture("tran_only_plain.log"));

    assert!(log.has(Marker::NoSimulations));
    assert!(!log.has(Marker::ParseError));
    assert!(!log.has(Marker::ControlSection));
}

#[test]
fn recognises_a_parse_error_and_never_treats_it_as_a_rerun_candidate() {
    let log = scan(&fixture("bad_device.log"));

    assert!(log.has(Marker::NoSimulations));
    assert!(log.has(Marker::ParseError));
    assert_eq!(log.error_lines.clone().len(), 2);
    assert!(log.error_lines.clone()[0].contains("unknown subckt"));
}

#[test]
fn the_rawfile_rerun_keeps_the_transient_marker() {
    let log = scan(&fixture("tran_only_rawfile.log"));

    assert!(log.has(Marker::RawFile));
    assert_eq!(log.count(Marker::TransientStart), 1);
    assert_eq!(log.data_rows(), vec![247]);
    assert_eq!(log.accounting.unwrap().equations, 4);
}

#[test]
fn a_uic_deck_marks_the_transient_start_with_its_own_line() {
    let log = scan("Doing analysis at TEMP = 27 and TNOM = 27\nOperating point simulation skipped by 'uic',\n  now using transient initial conditions.\nNo. of Data Rows : 3\n");

    assert_eq!(log.count(Marker::TransientStart), 1);
}

#[test]
fn marker_offsets_address_the_text() {
    let text = "Note: No compatibility mode selected!\nCircuit: rc tiny\nDoing analysis at TEMP = 27 and TNOM = 27\n";
    let log = scan(text);
    let lines = |marker| -> Vec<&str> {
        log.spans(marker)
            .map(|(start, end)| &text[start..end])
            .collect()
    };

    assert_eq!(lines(Marker::Circuit), ["Circuit: rc tiny\n"]);
    assert_eq!(
        lines(Marker::DoingAnalysis),
        ["Doing analysis at TEMP = 27 and TNOM = 27\n"]
    );
}

#[test]
fn equal_row_counts_keep_their_own_ranges() {
    let text = "No. of Data Rows : 3\r\nInitial Transient Solution\r\nNo. of Data Rows : 3";
    let log = scan(text);
    let rows: Vec<&str> = log
        .spans(Marker::DataRow(0))
        .map(|(start, end)| &text[start..end])
        .collect();

    assert_eq!(rows, ["No. of Data Rows : 3\r\n", "No. of Data Rows : 3"]);
    assert_eq!(log.data_rows(), vec![3, 3]);
}
