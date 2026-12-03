//! probe
use ricemath_cosmo::*;
#[test]
fn probe() {
    for flat in [true, false] {
        let r = Radiation::new(2.725, 3.046);
        let c = if flat {
            Cosmology::flat(70.0, f64::MAX, DarkEnergy::Lambda, r)
        } else {
            Cosmology::new(70.0, f64::MAX, 0.7, DarkEnergy::Lambda, r)
        };
        let Ok(c) = c else {
            println!("{flat} err");
            continue;
        };
        let t = std::time::Instant::now();
        let a = age(&c, 0.0); println!("age0 {a:?}"); let a = age(&c, 0.5);
        println!("{flat} age {a:?} {:?}", t.elapsed());
        let t = std::time::Instant::now();
        let r = redshift_at_age(&c, 0.5);
        println!("{flat} rz {r:?} {:?}", t.elapsed());
    }
}
