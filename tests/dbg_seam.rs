use ricemath_cosmo::transfer_eh98::transfer_eh98_propagate;
#[test]
fn dbg() {
    let p = transfer_eh98_propagate([1e-8, 0.3, 0.05, 0.7, 2.7255], [1e-9, 0.0, 0.0, 0.0, 0.0], None);
    std::println!("{:?}", p);
}
