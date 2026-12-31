//! Exercise emitted Rust through the same CLI and Block API as a consumer.
//! The test crate lives beside this test's build artifacts, so several test
//! processes can compile different model sets without modifying the checkout.
mod common;

use std::fs;
use std::process::Command;

fn run(command: &mut Command) -> Vec<u8> {
    let output = command.output().expect("start Cargo");
    assert!(
        output.status.success(),
        "{command:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

#[test]
fn execute_freshly_emitted_devices() {
    let root = common::repo_root();
    let build = std::env::current_exe().unwrap();
    let project = build
        .parent()
        .unwrap()
        .join(format!("emitted-models-{}", std::process::id()));
    let src = project.join("src");
    let fixtures = project.join("fixtures");
    fs::create_dir_all(&src).unwrap();
    fs::create_dir_all(&fixtures).unwrap();
    fs::write(
        fixtures.join("models.va"),
        include_str!("compiled/models.va"),
    )
    .unwrap();
    fs::copy(
        root.join("capsaicin-verilog-a/tests/fixtures/smoke/disciplines.va"),
        fixtures.join("disciplines.va"),
    )
    .unwrap();
    for (name, contents) in [
        ("flow_reads.va", include_str!("compiled/flow_reads.va")),
        (
            "flow_reads.expected",
            include_str!("compiled/flow_reads.expected"),
        ),
        ("loop_flow.va", include_str!("compiled/loop_flow.va")),
        (
            "function_initializers.va",
            include_str!("compiled/function_initializers.va"),
        ),
        ("functions.va", include_str!("compiled/functions.va")),
        (
            "functions.expected",
            include_str!("compiled/functions.expected"),
        ),
        ("probe_guards.va", include_str!("compiled/probe_guards.va")),
        ("retention.va", include_str!("compiled/retention.va")),
        (
            "retention.expected",
            include_str!("compiled/retention.expected"),
        ),
        (
            "simparam_defaults.va",
            include_str!("compiled/simparam_defaults.va"),
        ),
        (
            "simparam_defaults.expected",
            include_str!("compiled/simparam_defaults.expected"),
        ),
    ] {
        fs::write(fixtures.join(name), contents).unwrap();
    }
    // A module long enough to be split, whose device type is named `Box` as
    // the standard library's is.
    fs::write(
        fixtures.join("box.va"),
        format!(
            "module box(p, n);
               inout p, n;
               electrical p, n;
               analog begin : evaluate
                 real x;
                 x = V(p, n);
                 {}
                 I(p, n) <+ x + ddt(x);
               end
             endmodule\n",
            "x = x + 1.0;\n".repeat(2048)
        ),
    )
    .unwrap();
    // Both the include path and define are required to read these modules.
    let source = "test's\nmodels.va";
    fs::write(
        project.join(source),
        "`ifdef TEST_MODELS\n`include \"models.va\"\n`include \"box.va\"\n`endif\n",
    )
    .unwrap();

    let cargo = || {
        let mut command = Command::new(env!("CARGO"));
        command
            .current_dir(&project)
            .env("CARGO_TARGET_DIR", project.join("target"));
        command
    };
    let manifest = root.join("capsaicin-verilog-a/Cargo.toml");
    for (module, file) in [
        ("transfer{probe}", "transfer"),
        ("junction", "junction"),
        ("given", "given"),
        ("multiplied", "multiplied"),
        ("parallel", "parallel"),
        ("simulated", "simulated"),
        ("noisy", "noisy"),
        ("noise_first", "noise_first"),
        ("fallbacks", "fallbacks"),
        ("required", "required"),
        ("case_search", "case_search"),
        ("collide", "collide"),
        ("guarded", "guarded"),
        ("binding", "binding"),
        ("varactor", "varactor"),
        ("conditional", "conditional"),
        ("divided", "divided"),
        ("charges", "charges"),
        ("radial", "radial"),
        ("angle", "angle"),
        ("normalized", "normalized"),
        ("product", "product"),
        ("powerlaw", "powerlaw"),
        ("zero_power", "zero_power"),
        ("power_at_origin", "power_at_origin"),
        ("zero_power_ddx", "zero_power_ddx"),
        ("logarithm", "logarithm"),
        ("bypass", "bypass"),
        ("switch_back", "switch_back"),
        ("local_short", "local_short"),
        ("off_short", "off_short"),
        ("checked_short", "checked_short"),
        ("guarded_check", "guarded_check"),
        ("mixed_check", "mixed_check"),
        ("loop_check", "loop_check"),
        ("thermal_probe", "thermal_probe"),
        ("count_check", "count_check"),
        ("carried_probe", "carried_probe"),
        ("discarded_sum", "discarded_sum"),
        ("body_only", "body_only"),
        ("discarded_loop_read", "discarded_loop_read"),
        ("discarded_read", "discarded_read"),
        ("flow_reads", "flow_reads"),
        ("loop_flow", "loop_flow"),
        ("declared_loop_flow", "declared_loop_flow"),
        ("series", "series"),
        ("sense", "sense"),
        ("loop_inputs", "loop_inputs"),
        ("summer", "summer"),
        ("halver", "halver"),
        ("nested", "nested"),
        ("hoisted", "hoisted"),
        ("charged", "charged"),
        ("derivative", "derivative"),
        ("transconductance", "transconductance"),
        ("charged_slope", "charged_slope"),
        ("slopes", "slopes"),
        ("called", "called"),
        ("formal_initializer", "formal_initializer"),
        ("local_lifetime", "local_lifetime"),
        ("predicate_check", "predicate_check"),
        ("eager_check", "eager_check"),
        ("local_check", "local_check"),
        ("scaled_slope", "scaled_slope"),
        ("connected", "connected"),
        ("controlled", "controlled"),
        ("retention", "retention"),
        ("simparam_defaults", "simparam_defaults"),
        ("simparam_required", "simparam_required"),
        ("simparam_named", "simparam_named"),
        ("simparam_edited", "simparam_edited"),
        ("box", "boxed"),
    ] {
        let mut command = cargo();
        command
            .args(["run", "--offline", "--quiet", "--manifest-path"])
            .arg(&manifest)
            .args(["--example", "emit", "--", "--module", module]);
        if file == "transfer" {
            command.args(["-I", "fixtures", "-D", "TEST_MODELS"]);
        } else {
            command.args(["-Ifixtures", "-DTEST_MODELS"]);
        }
        let code = String::from_utf8(run(command.arg(source))).unwrap();
        if module == "box" {
            // The allocation test must exercise both sets of part methods.
            assert!(code.contains("fn evaluate_part1("));
            assert!(code.contains("fn evaluate_charge_part1("));
        }
        let invocation = code
            .lines()
            .find(|line| line.starts_with("//! cargo run "))
            .unwrap();
        assert!(invocation.contains("-Ifixtures -DTEST_MODELS"));
        assert!(invocation.contains(r"$'test\'s\x0amodels.va'"));
        fs::write(src.join(format!("{file}.rs")), code).unwrap();
    }
    let manifest = format!(
        r#"[workspace]
[package]
name = "emitted-model-tests"
version = "0.0.0"
edition = "2021"
[dependencies]
capsaicin = {{ path = {:?} }}
capsaicin-verilog-a = {{ path = {:?} }}
capsaicin-verilog-a-devices = {{ path = {:?} }}
"#,
        root.join("capsaicin"),
        root.join("capsaicin-verilog-a"),
        root.join("capsaicin-verilog-a-devices")
    );
    fs::write(project.join("Cargo.toml"), manifest).unwrap();
    fs::copy(root.join("Cargo.lock"), project.join("Cargo.lock")).unwrap();
    fs::copy(
        root.join("capsaicin/tests/counting/mod.rs"),
        src.join("counting.rs"),
    )
    .unwrap();
    fs::write(src.join("lib.rs"), include_str!("compiled/checks.rs")).unwrap();
    run(cargo().args(["test", "--offline", "--lib"]));
    fs::remove_dir_all(project).unwrap();
}
