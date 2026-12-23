//! Shared code of `plain_api_unchanged.rs` and `plain_api_write.rs`: it reads the public Rust
//! signatures and the C header from the sources, and it computes the result bits of the public
//! scalar functions at several normal points.
#![allow(
    dead_code,
    reason = "each test crate that includes this module uses a part of it"
)]
use ricemath_cosmo::density::{growth_factor, growth_rate};
use ricemath_cosmo::power_spectrum::{
    amplitude_from_sigma8, power_spectrum_eh98, sigma8_from_amplitude,
};
use ricemath_cosmo::recombination::{drag_redshift_eh98, recombination_redshift_hs96};
use ricemath_cosmo::transfer_eh98::{transfer_eh98, transfer_eh98_nowiggle};
use ricemath_cosmo::transverse::{particle_horizon, sound_horizon};
use ricemath_cosmo::volume::comoving_volume_between;
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Float, Radiation, age, angular_diameter_distance,
    angular_diameter_distance_between, comoving_distance, comoving_distance_between,
    comoving_kpc_per_arcmin, comoving_volume, critical_density, dark_energy_density_scale,
    dark_energy_w, differential_comoving_volume, distance_modulus, e_function, hubble_distance,
    hubble_parameter, hubble_time, inv_e_function, lookback_time, luminosity_distance,
    omega_curvature, omega_dark_energy, omega_matter, omega_neutrino, omega_photon,
    proper_kpc_per_arcmin, redshift_at_age, redshift_at_comoving_distance,
    redshift_at_distance_modulus, redshift_at_lookback_time, redshift_at_luminosity_distance,
    transverse_comoving_distance,
};
use std::fs;
use std::path::Path;

type Res<T> = Result<T, Box<dyn core::error::Error>>;

/// The source files whose public functions are pinned (the batch and SIMD code is not scalar API).
const SOURCES: [&str; 14] = [
    "constants",
    "density",
    "distance",
    "hubble",
    "inverse",
    "inverse_time",
    "model",
    "power_spectrum",
    "recombination",
    "scale",
    "time",
    "transfer_eh98",
    "transverse",
    "volume",
];

/// One normalised line per public function of `src/`: `src/<file>.rs <signature>`.
pub(crate) fn rust_signatures(root: &Path) -> Res<Vec<String>> {
    let mut out = Vec::new();
    for name in SOURCES {
        let path = format!("src/{name}.rs");
        let text = fs::read_to_string(root.join(&path))?;
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            let t = line.trim_start();
            if !(t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                continue;
            }
            let mut sig = t.to_string();
            while !sig.contains('{') {
                match lines.next() {
                    Some(next) => {
                        sig.push(' ');
                        sig.push_str(next.trim());
                    }
                    None => break,
                }
            }
            let head = sig.split('{').next().unwrap_or("");
            let words: Vec<&str> = head.split_whitespace().collect();
            out.push(format!(
                "{path} {}",
                words.join(" ").replace("( ", "(").replace(", )", ")")
            ));
        }
    }
    Ok(out)
}

/// One normalised line per function of the C header.
pub(crate) fn c_signatures(root: &Path) -> Res<Vec<String>> {
    let text = fs::read_to_string(root.join("capi/include/ricemath_cosmo.h"))?;
    let mut out = Vec::new();
    let mut buf = String::new();
    for line in text.lines() {
        let t = line.trim();
        if buf.is_empty() && !(t.contains("rm_cosmo_") && t.contains('(')) {
            continue;
        }
        if buf.is_empty()
            && (t.starts_with("typedef")
                || t.starts_with('#')
                || t.starts_with("//")
                || t.starts_with('*')
                || t.starts_with("/*"))
        {
            continue;
        }
        buf.push(' ');
        buf.push_str(t);
        if t.ends_with(';') {
            out.push(format!(
                "capi {}",
                buf.split_whitespace().collect::<Vec<_>>().join(" ")
            ));
            buf.clear();
        }
    }
    Ok(out)
}

/// The bits of a result, in hex.
pub(crate) trait Bits: Float {
    const NAME: &'static str;
    fn hex(self) -> String;
}
impl Bits for f64 {
    const NAME: &'static str = "f64";
    fn hex(self) -> String {
        format!("{:x}", self.to_bits())
    }
}
impl Bits for f32 {
    const NAME: &'static str = "f32";
    fn hex(self) -> String {
        format!("{:x}", self.to_bits())
    }
}

struct Out<'a, T> {
    lines: &'a mut Vec<String>,
    t: core::marker::PhantomData<T>,
}

impl<T: Bits> Out<'_, T> {
    fn put(&mut self, func: &str, point: &str, r: Result<T, Error>) {
        let value = match r {
            Ok(v) => v.hex(),
            Err(e) => format!("err:{e:?}").replace(' ', "_"),
        };
        self.lines
            .push(format!("bits {} {func} {point} {value}", T::NAME));
    }
}

fn f<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

fn z_points<T: Bits>(o: &mut Out<'_, T>, c: &Cosmology<T>) {
    for z in [0.1, 0.5, 1.0, 3.0] {
        let p = format!("z={z}");
        let zz = f::<T>(z);
        o.put("e_function", &p, e_function(c, zz));
        o.put("inv_e_function", &p, inv_e_function(c, zz));
        o.put("hubble_parameter", &p, hubble_parameter(c, zz));
        o.put("comoving_distance", &p, comoving_distance(c, zz));
        o.put("luminosity_distance", &p, luminosity_distance(c, zz));
        o.put(
            "angular_diameter_distance",
            &p,
            angular_diameter_distance(c, zz),
        );
        o.put("omega_matter", &p, omega_matter(c, zz));
        o.put("omega_dark_energy", &p, omega_dark_energy(c, zz));
        o.put("omega_photon", &p, omega_photon(c, zz));
        o.put("omega_neutrino", &p, omega_neutrino(c, zz));
        o.put("omega_curvature", &p, omega_curvature(c, zz));
        o.put("critical_density", &p, critical_density(c, zz));
        o.put(
            "dark_energy_density_scale",
            &p,
            dark_energy_density_scale(c, zz),
        );
        o.put("dark_energy_w", &p, dark_energy_w(c, zz));
        o.put("lookback_time", &p, lookback_time(c, zz));
        o.put("age", &p, age(c, zz));
        o.put(
            "transverse_comoving_distance",
            &p,
            transverse_comoving_distance(c, zz),
        );
        o.put("particle_horizon", &p, particle_horizon(c, zz));
        o.put("sound_horizon", &p, sound_horizon(c, f(0.045), zz));
        o.put("comoving_volume", &p, comoving_volume(c, zz));
        o.put(
            "differential_comoving_volume",
            &p,
            differential_comoving_volume(c, zz),
        );
        o.put("distance_modulus", &p, distance_modulus(c, zz));
        o.put("proper_kpc_per_arcmin", &p, proper_kpc_per_arcmin(c, zz));
        o.put(
            "comoving_kpc_per_arcmin",
            &p,
            comoving_kpc_per_arcmin(c, zz),
        );
    }
}

fn pair_and_inverse_points<T: Bits>(o: &mut Out<'_, T>, c: &Cosmology<T>) {
    for (z1, z2) in [(0.2, 1.0), (0.5, 2.0), (1.0, 3.0)] {
        let p = format!("z1={z1},z2={z2}");
        let (a, b) = (f::<T>(z1), f::<T>(z2));
        o.put(
            "comoving_distance_between",
            &p,
            comoving_distance_between(c, a, b),
        );
        o.put(
            "angular_diameter_distance_between",
            &p,
            angular_diameter_distance_between(c, a, b),
        );
        o.put(
            "comoving_volume_between",
            &p,
            comoving_volume_between(c, a, b),
        );
    }
    for v in [500.0, 3000.0, 8000.0] {
        let p = format!("value={v}");
        o.put(
            "redshift_at_comoving_distance",
            &p,
            redshift_at_comoving_distance(c, f(v)),
        );
        o.put(
            "redshift_at_luminosity_distance",
            &p,
            redshift_at_luminosity_distance(c, f(v)),
        );
    }
    for v in [38.0, 43.0, 46.0] {
        o.put(
            "redshift_at_distance_modulus",
            &format!("value={v}"),
            redshift_at_distance_modulus(c, f(v)),
        );
    }
    for v in [1.0, 5.0, 10.0] {
        let p = format!("value={v}");
        o.put(
            "redshift_at_lookback_time",
            &p,
            redshift_at_lookback_time(c, f(v)),
        );
        o.put("redshift_at_age", &p, redshift_at_age(c, f(v)));
    }
}

fn spectrum_points<T: Bits>(o: &mut Out<'_, T>, c: &Cosmology<T>) {
    let (om, ob, h, t) = (f::<T>(0.31), f::<T>(0.045), f::<T>(0.675), f::<T>(2.725));
    for k in [0.01, 0.1, 1.0] {
        let p = format!("k={k}");
        let kk = f::<T>(k);
        o.put("transfer_eh98", &p, transfer_eh98(kk, om, ob, h, t));
        o.put(
            "transfer_eh98_nowiggle",
            &p,
            transfer_eh98_nowiggle(kk, om, ob, h, t),
        );
        o.put(
            "power_spectrum_eh98",
            &p,
            power_spectrum_eh98(c, kk, f(0.5), f(0.965), f(2.0e-9), ob, t),
        );
    }
    for ns in [0.9, 0.965, 1.0] {
        let p = format!("n_s={ns}");
        o.put(
            "sigma8_from_amplitude",
            &p,
            sigma8_from_amplitude(c, f(ns), f(2.0e-9), ob, t),
        );
        o.put(
            "amplitude_from_sigma8",
            &p,
            amplitude_from_sigma8(c, f(ns), f(0.8), ob, t),
        );
    }
    for z in [0.1, 0.5, 1.0, 3.0] {
        let p = format!("z={z}");
        o.put("growth_factor", &p, growth_factor(c, f(z)));
        o.put("growth_rate", &p, growth_rate(c, f(z)));
    }
    for (b, m) in [(0.0224, 0.14), (0.02, 0.12), (0.025, 0.15)] {
        let p = format!("baryon_h2={b},matter_h2={m}");
        o.put(
            "recombination_redshift_hs96",
            &p,
            recombination_redshift_hs96(f(b), f(m)),
        );
        o.put("drag_redshift_eh98", &p, drag_redshift_eh98(f(b), f(m)));
    }
}

fn model_points<T: Bits>(o: &mut Out<'_, T>) -> Result<(), Error> {
    let de = DarkEnergy::W0Wa {
        w0: f(-0.9),
        wa: f(0.2),
    };
    let rad = Radiation::new(f(2.725), f(3.046));
    for h0 in [60.0, 67.5, 75.0] {
        let p = format!("h0={h0}");
        let m = Cosmology::flat(f(h0), f(0.3), de, rad)?;
        o.put("hubble_time", &p, Ok(hubble_time(&m)));
        o.put("hubble_distance", &p, Ok(hubble_distance(&m)));
        o.put("h0", &p, Ok(m.h0()));
        o.put("om0", &p, Ok(m.om0()));
        o.put("ode0", &p, Ok(m.ode0()));
        o.put("ogamma0", &p, Ok(m.ogamma0()));
        o.put("onu0", &p, Ok(m.onu0()));
        o.put("or0", &p, Ok(m.or0()));
        o.put("ok0", &p, Ok(m.ok0()));
    }
    Ok(())
}

/// Lines `bits <type> <function> <point> <hex or error>` for one float type.
pub(crate) fn results<T: Bits>(lines: &mut Vec<String>) -> Res<()> {
    let mut o = Out::<T> {
        lines,
        t: core::marker::PhantomData,
    };
    let de = DarkEnergy::W0Wa {
        w0: f(-0.9),
        wa: f(0.2),
    };
    let rad = Radiation::new(f(2.725), f(3.046));
    let c = Cosmology::flat(f(67.5), f(0.31), de, rad)?;
    z_points(&mut o, &c);
    pair_and_inverse_points(&mut o, &c);
    // The growth and spectrum functions need a Lambda model without radiation.
    let g = Cosmology::flat(
        f(67.5),
        f(0.31),
        DarkEnergy::Lambda,
        Radiation::new(f(0.0), f(0.0)),
    )?;
    spectrum_points(&mut o, &g);
    model_points(&mut o)?;
    Ok(())
}

/// The whole data file, as the writer saves it and as the test expects it.
pub(crate) fn build(root: &Path) -> Res<Vec<String>> {
    let mut lines = Vec::new();
    for s in rust_signatures(root)? {
        lines.push(format!("sig {s}"));
    }
    lines.extend(c_signatures(root)?);
    results::<f64>(&mut lines)?;
    results::<f32>(&mut lines)?;
    Ok(lines)
}
