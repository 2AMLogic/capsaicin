use capsaicin_criterion::host::hardware;

#[cfg(target_os = "linux")]
#[test]
fn linux_hardware_uses_the_shared_cpu_and_memory_readers() {
    use capsaicin_profile::host;

    let hardware = hardware();
    assert_eq!(hardware.cpu, host::cpu_model());
    assert_eq!(hardware.cpus, host::logical_cpus());
    assert_eq!(hardware.memory_kib, host::memory_kb());
}

#[cfg(not(target_os = "linux"))]
#[test]
fn hardware_fields_are_unknown_outside_linux() {
    assert_eq!(hardware(), capsaicin_criterion::host::Hardware::default());
}
