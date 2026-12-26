#[test]
fn this_hosts_proc_is_read_without_panic() {
    // Linux has /proc; another OS has not, and the readers answer None.
    let _ = capsaicin_criterion::host::hardware();
}
