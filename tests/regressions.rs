//! Regression inputs found by long property runs.
use ricemath_cosmo::*;

#[test]
fn probe() {
    let h0 = 93.09712990807186_f64;
    let om0 = 0.5160556375931808_f64;
    let w0 = -1.0891768304602838_f64;
    let wa = -0.2644754385195792_f64;
    let de = DarkEnergy::W0Wa { w0, wa };
    let c = Cosmology::flat(h0, om0, de, Radiation::new(2.7255, 3.046)).unwrap();
    let z = 7.4133792297606576_f64;
    let z1 = 1.4426539223533241_f64;
    let d = comoving_distance(&c, z).unwrap();
    let d1 = comoving_distance(&c, z1).unwrap();
    let b = comoving_distance_between(&c, z1, z).unwrap();
    println!("PROBE d={d:e} d1={d1:e} b={b:e} sum={:e}", d1 + b);
    for k in 1..=16 {
        let mut s = 0.0;
        let mut prev = 0.0;
        for i in 1..=k {
            let zi = z * (i as f64) / (k as f64);
            let di = comoving_distance(&c, zi).unwrap();
            s += di - prev;
            prev = di;
        }
        let mut t = 0.0;
        for i in 0..k {
            let a = z * (i as f64) / (k as f64);
            let bb = z * ((i + 1) as f64) / (k as f64);
            t += comoving_distance_between(&c, a, bb).unwrap();
        }
        println!("PROBE k={k} between-sum={t:e}");
        let _ = s;
    }
}
