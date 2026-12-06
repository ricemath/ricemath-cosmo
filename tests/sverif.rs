//! Independent SVERIF oracle replay; generated data never calls the crate.
mod common;
use ricemath_cosmo::*;
#[test]
fn fresh_points_have_generator() {
    assert!(include_str!("sverif/generated/fresh_points.tsv").starts_with("# generator: tools/sverif/fresh_points.py"));
}
