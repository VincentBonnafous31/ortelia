//! Tests of the module `memory`.

use super::*;

#[test]
fn parses_a_status_field() {
    let status = "Name:\ts1\nVmPeak:\t  20000 kB\nVmHWM:\t   1536 kB\nVmRSS:\t   1024 kB\n";
    assert_eq!(parse_status(status, "VmHWM:"), Some(1536));
    assert_eq!(parse_status(status, "VmRSS:"), Some(1024));
    assert_eq!(parse_status(status, "VmSwap:"), None);
}

#[cfg(target_os = "linux")]
#[test]
fn reads_the_memory_of_this_process() {
    let peak = peak_mib().expect("VmHWM");
    let resident = resident_mib().expect("VmRSS");
    assert!(peak > 0.0 && resident > 0.0 && peak >= resident * 0.5);
}
