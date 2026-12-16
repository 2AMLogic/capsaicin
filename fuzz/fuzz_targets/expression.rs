#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    capsaicin_netlist::fuzz_check::check_expression(data);
});
