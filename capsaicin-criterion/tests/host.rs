use capsaicin_criterion::host::{cpu_model, logical_cpus, memory_kib};

const X86: &str = "processor\t: 0
vendor_id\t: GenuineIntel
cpu family\t: 6
model\t\t: 85
model name\t: Intel(R) Xeon(R) Platinum 8488C
stepping\t: 7
cpu cores\t: 16

processor\t: 1
vendor_id\t: GenuineIntel
cpu family\t: 6
model\t\t: 85
model name\t: Intel(R) Xeon(R) Platinum 8488C
stepping\t: 7
cpu cores\t: 16
";

const ARM64: &str = "processor\t: 0
BogoMIPS\t: 50.00
Features\t: fp asimd evtstrm aes pmull sha1 sha2 crc32
CPU implementer\t: 0x41
CPU architecture: 8
CPU variant\t: 0x1
CPU part\t: 0xd4c
CPU revision\t: 0

processor\t: 1
BogoMIPS\t: 50.00
Features\t: fp asimd
CPU implementer\t: 0x41
CPU architecture: 8
CPU variant\t: 0x1
CPU part\t: 0xd4c
CPU revision\t: 0
";

const MEMINFO: &str = "MemTotal:       32755640 kB
MemFree:         12345678 kB
MemAvailable:    23456789 kB
";

#[test]
fn the_x86_model_name_is_the_first_one_listed() {
    assert_eq!(
        cpu_model(X86).as_deref(),
        Some("Intel(R) Xeon(R) Platinum 8488C")
    );
}

#[test]
fn a_cpu_with_no_model_name_is_named_by_its_part() {
    assert_eq!(
        cpu_model(ARM64).as_deref(),
        Some("CPU part 0xd4c (implementer 0x41)")
    );
}

#[test]
fn a_cpuinfo_with_neither_has_no_model() {
    assert_eq!(cpu_model("processor\t: 0\n"), None);
    assert_eq!(cpu_model(""), None);
}

#[test]
fn logical_cpus_are_counted_once_per_processor() {
    assert_eq!(logical_cpus(X86), Some(2));
    assert_eq!(logical_cpus(ARM64), Some(2));
    assert_eq!(logical_cpus(""), None);
}

#[test]
fn memory_is_the_mem_total_in_kib() {
    assert_eq!(memory_kib(MEMINFO), Some(32_755_640));
    assert_eq!(memory_kib("MemFree: 1 kB\n"), None);
    assert_eq!(memory_kib(""), None);
}

#[test]
fn this_hosts_proc_is_read_without_panic() {
    // Linux has /proc; another OS has not, and the parsers answer None.
    let _ = capsaicin_criterion::host::hardware();
}
