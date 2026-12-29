//! Tests of the module `counting_alloc`.

use super::*;

/// One test only: counting is global, two tests in parallel would disturb each other.
#[test]
fn counts_only_while_active() {
    start();
    let data: Vec<Vec<u8>> = (0..10).map(|i| vec![0; 100 + i]).collect();
    let (count, bytes) = stop();
    std::hint::black_box(&data);
    assert!(count >= 10, "{count}");
    assert!(bytes >= 1000, "{bytes}");

    let before = counters();
    let more: Vec<Vec<u8>> = (0..10).map(|i| vec![0; 100 + i]).collect();
    std::hint::black_box(&more);
    assert_eq!(counters(), before);
}
