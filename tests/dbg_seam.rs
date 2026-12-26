//! A corner at k = 1e-8: the result is available and carries the near-limit warning.
use ricemath_cosmo::transfer_eh98::transfer_eh98_propagate;

#[test]
fn corner_at_the_seam_warns_and_stays_available() {
    let p = transfer_eh98_propagate(
        [1e-8, 0.3, 0.05, 0.7, 2.7255],
        [1e-9, 0.0, 0.0, 0.0, 0.0],
        None,
    )
    .expect("propagate");
    assert!(p.output.warning.is_some());
    assert!(p.output.std_dev > 0.0);
}
