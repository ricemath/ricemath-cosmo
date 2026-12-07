//! The constructors of `Cosmology` against `tests/fixtures/models.tsv` (the derived
//! parameters and the input checks; see `tests/common/mod.rs`).

/// The parts of `tests/common/` that this file uses.
mod common {
    #[path = "../common/fail.rs"]
    mod fail;
    #[path = "../common/models.rs"]
    mod models;
    #[path = "../common/num.rs"]
    mod num;
    #[path = "../common/read.rs"]
    mod read;
    #[path = "../common/replay_models.rs"]
    mod replay_models;
    #[path = "../common/report.rs"]
    mod report;
    #[path = "../common/table.rs"]
    mod table;

    use models::fld;
    use num::num;
    use report::{Report, eps, finish, within};
    use table::Table;

    pub(crate) use models::{build, models};
    pub(crate) use replay_models::replay_models;
}

use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation};

#[test]
fn constructors_replay_the_fixtures() {
    let r = common::replay_models::<f64, _>(common::build);
    assert_eq!((r.rows, r.error_rows), (44, 20));
    let r = common::replay_models::<f32, _>(common::build);
    assert_eq!((r.rows, r.error_rows), (44, 20));
}

/// The parameters obey `om0 + ode0 + ogamma0 + onu0 + ok0 = 1` within 4 eps of the largest term.
#[test]
fn the_density_parameters_add_to_one() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        let sum = c.om0() + c.ode0() + c.or0() + c.ok0();
        let size = 1.0 + c.om0() + c.ode0() + c.or0();
        assert!(
            (sum - 1.0).abs() <= 4.0 * f64::EPSILON * size,
            "{}: {sum}",
            m.id
        );
    }
}

#[test]
fn the_error_has_a_message_and_is_an_error_type() {
    let e = Cosmology::flat(0.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap_err();
    assert_eq!(
        e.to_string(),
        "invalid input h0: must be finite and greater than 0"
    );
    assert!(core::error::Error::source(&e).is_none());
    assert!(matches!(e, Error::InvalidInput { name: "h0", .. }));
}
