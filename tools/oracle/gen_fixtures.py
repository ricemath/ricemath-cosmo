"""Write the fixtures of tests/fixtures/, their MANIFEST and src/generated/gauss.rs.

Run from the repository root (needs mpmath, numpy and scipy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

--density K (integer, default 1) writes K times as many redshift, pair and inverse samples.
K = 1 is the command above. K > 1 requires --out DIR and never writes tests/fixtures/.

Route O: mpmath.quad of the defining integrals at DPS digits, in x = ln(1 + z) (models.py).
Route S: the same integrals over the scale factor a with a different split; closed forms
(2F1, asinh) where a model has them. The run fails when O and S differ.
Route X: scipy.integrate.quad in float64 on the integrals over z, a coarse check.
The tolerance factor k of each row comes from the float mirror of the methods (mirror.py).
Nothing here calls the crate. There is no independent cosmology package in this generator.
"""

import argparse
import hashlib
import importlib
import math
import os
import pathlib
import re
import sys
import time
import warnings
from itertools import pairwise


def refresh_source_hashes():
    """Refresh source metadata only, after checking every existing fixture and node hash.

    Use --refresh-source-hashes for non-numerical source cleanup. No fixture or node
    bytes are written; a changed data file must go through full oracle generation.
    """
    from pathlib import Path

    root = Path(__file__).resolve().parents[2]
    manifest = root / "tests/fixtures/MANIFEST"
    lines = manifest.read_text(encoding="utf-8").splitlines(keepends=True)
    sources = {"tools/oracle/models.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"}
    updated = []
    for line in lines:
        if line.startswith("#") or not line.strip():
            updated.append(line)
            continue
        digest, rows, relative = line.split()
        actual = hashlib.sha256((root / relative).read_bytes()).hexdigest()
        if relative in sources:
            updated.append(f"{actual}  {rows}  {relative}\n")
        elif actual != digest:
            raise SystemExit(f"refusing metadata refresh: {relative} differs from MANIFEST")
        else:
            updated.append(line)
    manifest.write_text("".join(updated), encoding="utf-8")
    print("fixture source hashes refreshed; fixture and node bytes unchanged")


def refuse_fixture_dir(root, out):
    """Stop a dense run whose --out is tests/fixtures/ or a directory inside it."""
    fix = os.path.abspath(os.path.join(root, "tests", "fixtures"))
    dest = os.path.abspath(out)
    if dest == fix or dest.startswith(fix + os.sep):
        msg = "refusing to write a dense grid over tests/fixtures/"
        raise SystemExit(msg)


def _flag(argv, name):
    """The last text after --name or --name=, or None when that flag is absent."""
    found = None
    i = 1
    flag = "--" + name
    prefix = flag + "="
    while i < len(argv):
        arg = argv[i]
        if arg == flag and i + 1 < len(argv):
            found = argv[i + 1]
            i += 2
            continue
        if arg.startswith(prefix):
            found = arg.split("=", 1)[1]
            i += 1
            continue
        i += 1
    return found


def early_density_guard(argv):
    """Reject a dense run with no --out, or with --out over the committed fixtures.

    This runs before the oracle imports, so a bad invocation needs only the standard library.
    A run with the default density (or with --density 1) returns without changing anything.
    """
    if "--help" in argv or "-h" in argv:
        return
    density = _flag(argv, "density")
    if density is None:
        return
    try:
        k = int(density)
    except ValueError:
        return
    if k <= 1:
        return
    out = _flag(argv, "out")
    if out is None:
        msg = "--out is required when --density is greater than 1"
        raise SystemExit(msg)
    root = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    refuse_fixture_dir(root, out)


if __name__ == "__main__" and sys.argv[1:] == ["--refresh-source-hashes"]:
    refresh_source_hashes()
    raise SystemExit(0)

if __name__ == "__main__":
    early_density_guard(sys.argv)

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import mirror as M
import models as O
import mpmath
import numpy as np
from mpmath import mp, mpf

# A full run needs scipy. Import by name: the type checker has no scipy install.
scipy = importlib.import_module("scipy")
si = importlib.import_module("scipy.integrate")

GENERATOR_VERSION = "1.0"
DPS = 60
OS_TOL = mpf(10) ** -40          # routes O and S must agree within this (relative)
X_DROP = 1e-9                    # an x value farther than this (relative to scale) is dropped
K_FLOOR, K_INVERSE = 16, 256
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
DT = {"f64": np.float64, "f32": np.float32}
RANGE = {"f64": (1e-290, 1e290), "f32": (1e-30, 1e30)}

POINT = ["e_function", "inv_e_function", "hubble_parameter", "omega_matter", "omega_dark_energy",
         "omega_photon", "omega_neutrino", "omega_curvature", "critical_density",
         "dark_energy_density_scale", "dark_energy_w"]
INTEGRAL = ["comoving_distance", "transverse_comoving_distance", "luminosity_distance",
            "angular_diameter_distance", "lookback_time", "age", "comoving_volume",
            "differential_comoving_volume", "distance_modulus", "proper_kpc_per_arcmin",
            "comoving_kpc_per_arcmin"]
NO_Z = ["hubble_distance", "hubble_time"]
BETWEEN = ["comoving_distance_between", "angular_diameter_distance_between"]
INVERSE = ["redshift_at_comoving_distance", "redshift_at_luminosity_distance",
           "redshift_at_distance_modulus", "redshift_at_lookback_time", "redshift_at_age"]
INVERSE_OF = {"redshift_at_comoving_distance": "comoving_distance",
              "redshift_at_luminosity_distance": "luminosity_distance",
              "redshift_at_distance_modulus": "distance_modulus",
              "redshift_at_lookback_time": "lookback_time", "redshift_at_age": "age"}


def _linspace_ints(lo, hi, count):
    """Rising integers from lo to hi inclusive. The ends are lo and hi when count > 1."""
    room = hi - lo + 1
    if count >= room:
        return list(range(lo, hi + 1))
    if count <= 1:
        return [lo]
    span = hi - lo
    return [lo + span * s // (count - 1) for s in range(count)]


def _pick(lo, hi, count, must):
    """Indices in lo..hi inclusive that include every index in must that lies in range."""
    required = sorted({m for m in must if lo <= m <= hi})
    if count >= hi - lo + 1:
        return list(range(lo, hi + 1))
    chosen = _linspace_ints(lo, hi, count)
    for m in required:
        if m in chosen:
            continue
        best, best_d = None, None
        for i, v in enumerate(chosen):
            if v in required:
                continue
            d = abs(v - m)
            if best is None or d < best_d:
                best, best_d = i, d
        if best is not None:
            chosen[best] = m
    chosen = sorted(set(chosen))
    cursor = lo
    while len(chosen) < count and cursor <= hi:
        if cursor not in chosen:
            chosen.append(cursor)
            chosen.sort()
        cursor += 1
    return chosen


def _mids(z0, z1, m, rnd, T):
    """Values of type T strictly between z0 and z1, spaced in ln(1 + z)."""
    if m <= 0:
        return []
    x0, x1 = math.log1p(z0), math.log1p(z1)
    out, prev = [], z0
    for j in range(1, m + 1):
        r = rnd(math.expm1(x0 + (x1 - x0) * j / (m + 1)))
        if r <= prev:
            r = float(np.nextafter(T(prev), T(np.inf)))
        if r <= prev or r >= z1:
            break
        out.append(r)
        prev = r
    while len(out) < m:
        prev = out[-1] if out else z0
        r = float(np.nextafter(T(prev), T(z1)))
        if r <= prev or r >= z1:
            break
        out.append(r)
    return out


def dense_redshift_grid(kind, density, rnd):
    """K times the redshifts of this fixture file. Today's redshifts stay, in the same order.

    New redshifts lie strictly between today's points. The f32 file ends at Z_TOP_F32, as it
    does for density 1, so no new point sits above that end.
    """
    raw = list(O.Z_GRID) if kind == "f64" else list(O.Z_GRID[:-1]) + [O.Z_TOP_F32]
    anchors = [rnd(z) for z in raw]
    n = len(anchors)
    extra = n * (density - 1)
    per, rem = divmod(extra, n - 1)
    dense, index_of = [], []
    T = DT[kind]
    for i, z0 in enumerate(anchors):
        if i:
            m = per + (1 if (i - 1) < rem else 0)
            mids = _mids(anchors[i - 1], z0, m, rnd, T)
            if len(mids) != m:
                raise SystemExit(
                    f"{kind} density {density}: interval {i} holds {len(mids)} of {m} redshifts")
            dense.extend(mids)
        dense.append(z0)
        index_of.append(len(dense) - 1)
    need = n * density
    if len(dense) != need:
        raise SystemExit(f"{kind} density {density}: {len(dense)} redshifts, need {need}")
    return dense, index_of


def _pair_adder(last):
    """Unique in-range pairs, in the order they were accepted."""
    out, seen = [], set()

    def _add(a, b):
        if a > b:
            a, b = b, a
        if (a, b) in seen or not 0 <= a <= b <= last:
            return False
        seen.add((a, b))
        out.append((a, b))
        return True

    return out, _add


def _fill_span(ni, nj, density, out, add):
    """Pairs strictly inside one of today's unequal redshift pairs, today's ends kept."""
    edges = _pick(ni, nj, min(density + 1, nj - ni + 1), (ni, nj))
    for left, right in pairwise(edges):
        add(left, right)
    width = 1
    span = nj - ni
    while width <= span and sum(1 for a, b in out if ni <= a <= b <= nj) < density:
        a = ni
        step = max(1, span // density)
        while a + width <= nj:
            add(a, a + width)
            a += step
        width += 1


def _pad_pairs(out, need, last, add, density):
    """Add further pairs until `need`, then stop. Same order as one growing scan."""
    step = 1
    while len(out) < need and step <= last:
        for a in range(last - step + 1):
            add(a, a + step)
            if len(out) >= need:
                break
        step += 1
    t = 0
    while len(out) < need and t <= last:
        add(t, t)
        t += 1
    if len(out) < need:
        raise SystemExit(f"density {density} needs {need} redshift pairs, got {len(out)}")


def dense_pairs(pairs, index_of, density, last):
    """K times today's redshift pairs. Each of today's pairs is kept (indices on the dense grid)."""
    out, add = _pair_adder(last)
    mapped = []
    for i, j in pairs:
        ni, nj = index_of[i], index_of[j]
        mapped.append((ni, nj))
        add(ni, nj)
    for ni, nj in mapped:
        if ni == nj:
            for t in _pick(0, last, density, (ni,)):
                add(t, t)
            continue
        _fill_span(ni, nj, density, out, add)
    need = density * len(pairs)
    _pad_pairs(out, need, last, add, density)
    return out[:need]


def dense_index_sample(indices, index_of, density, last):
    """K times today's inverse-sample indices, on the dense grid, today's indices included."""
    mapped = [index_of[i] for i in indices]
    need = density * len(indices)
    lo, hi = min(mapped), max(mapped)
    while hi - lo + 1 < need and (lo > 0 or hi < last):
        if lo > 0:
            lo -= 1
        if hi < last and hi - lo + 1 < need:
            hi += 1
    chosen = _pick(lo, hi, min(need, hi - lo + 1), mapped)
    missing = [m for m in mapped if m not in chosen]
    if missing:
        raise SystemExit(f"dense inverse sample dropped grid indices {missing}")
    return chosen


def fmt(v):
    if v is None:
        return "-"
    v = float(v)
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def dec(v):
    return "-" if v is None else mpmath.nstr(v, 30)


def pow2ceil(v):
    return 1 if v <= 1 else 2 ** math.ceil(math.log2(v))


def round_up_2(v):
    """V rounded up to 2 significant digits (0 stays 0)."""
    if v == 0:
        return 0.0
    e = math.floor(math.log10(v)) - 1
    return float(f"{math.ceil(v / 10**e) * 10**e:.1e}")


def rel(a, b):
    return abs(a - b) / abs(a) if a != 0 else abs(b)


class XMirror(M.Mirror):
    """The float64 mirror with its three integrals replaced by scipy.integrate.quad on the
    integrals over z (route X).
    """

    def _e(self, t):
        y = 1.0 + t
        p = float(self.p(np.float64(1.0 / y)))
        return y * y * math.sqrt(p) if p > 0 else math.nan

    def _quad(self, f, lo, hi):
        if lo == hi:
            return np.float64(0.0)
        v = si.quad(f, float(lo), float(hi), epsabs=0.0, epsrel=1e-13, limit=400)[0]
        if not math.isfinite(v):
            raise M.NoValue
        return np.float64(v)

    def chi(self, z):
        return self._quad(lambda t: 1.0 / self._e(t), 0.0, z)

    def chi_between(self, z1, z2):
        return self._quad(lambda t: 1.0 / self._e(t), z1, z2)

    def lookback_ratio(self, z):
        return self._quad(lambda t: 1.0 / ((1.0 + t) * self._e(t)), 0.0, z)

    def age_ratio(self, z):
        if not self.age_is_finite():
            raise M.NoValue
        return self._quad(lambda t: 1.0 / ((1.0 + t) * self._e(t)), z, math.inf)


def call(f, *args):
    """A mirror value, or None when the mirror gives no value."""
    try:
        with np.errstate(all="ignore"):
            v = f(*args)
    except (M.NoValue, M.NoConvergence):
        return None
    return None if v is None or not np.isfinite(v) else float(v)


def scale_of(name, o, orc, z):
    """The scale of the bound k * eps * scale of one row (the RULES text explains each)."""
    a = abs(o)
    if name == "distance_modulus":
        return max(a, mpf(1))
    if name == "omega_curvature" and orc.kind != "flat":
        y = 1 + z
        return max(a, (1 / y) ** 2 / orc.p(1 / y))
    if name == "omega_dark_energy" and orc.kind == "flat" and orc.ode0 > 0:
        return a * max(mpf(1), 1 / orc.ode0)
    if name in ("e_function", "inv_e_function", "hubble_parameter", "critical_density") \
            or name.startswith("omega_"):
        # cancellation in P(a): the sum of the sizes of its terms over P
        y = 1 + z
        b = 1 / y
        terms = orc.or0 + orc.om0 * b + abs(orc.ok0) * b * b
        if orc.ode0 != 0:
            terms += orc.ode0 * orc.de_term(b)
        return a * max(mpf(1), terms / orc.p(b))
    return a


def _sample_grid(kind, density, rnd):
    """Redshifts, pair indices and inverse indices. Density 1 is today's grid."""
    if density == 1:
        top = O.Z_GRID[-1] if kind == "f64" else O.Z_TOP_F32
        zs_f = [rnd(z) for z in O.Z_GRID[:-1]] + [rnd(top)]
        return zs_f, O.Z_PAIRS, O.INVERSE_Z
    zs_f, index_of = dense_redshift_grid(kind, density, rnd)
    last = len(zs_f) - 1
    pairs = dense_pairs(O.Z_PAIRS, index_of, density, last)
    sample = dense_index_sample(O.INVERSE_Z, index_of, density, last)
    return zs_f, pairs, sample


class _Sheet:
    """Rows of one fixture kind while they are built. Base integrals stay off Oracle."""

    def __init__(self, kind, density):
        """Constants, the redshift sample and empty row tables."""
        self.kind = kind
        self.T = DT[kind]
        self.eps = EPS[kind]
        self.lo, self.hi = RANGE[kind]
        self.params, self.oracles, self.values = {}, {}, {}
        self.order, self.kmax, self.worst, self.mono, self.bands, self.bases = {}, {}, {}, {}, {}, {}
        self.order = []
        self.dropped, self.x_dropped, self.os_max = 0, 0, mpf(0)
        self.consts = {k: float(v) for k, v in O.constants().items()}
        self.gl = tuple([float(v) for v in part] for part in O.gauss_legendre_8())
        self.zs_f, self.z_pairs, self.inverse_z = _sample_grid(kind, density, self._rnd)
        self.zs = [mpf(z) for z in self.zs_f]

    def _rnd(self, v):
        """v rounded to this file's float type, or None."""
        return None if v is None else float(self.T(float(v)))


def _check_os(sheet, mid, base_o, base_s):
    """Routes O and S must agree on validity and on the value, within OS_TOL."""
    chi, look, age, segs = base_o
    chi_s, look_s, age_s, segs_s = base_s
    seg_pairs = [(None if u is None else u[n], None if v is None else v[n])
                 for n in (0, 1) for u, v in zip(segs[1:], segs_s[1:])]
    series = (("chi", chi, chi_s), ("lookback", look, look_s), ("age", age, age_s),
              ("segment", [u for u, _ in seg_pairs], [v for _, v in seg_pairs]))
    os_max = sheet.os_max
    for name, a, b in series:
        for i, (u, v) in enumerate(zip(a, b)):
            if (u is None) != (v is None):
                raise SystemExit(f"{sheet.kind} {mid} {name} {i}: O and S differ in validity")
            if u is not None:
                d = rel(u, v)
                os_max = max(os_max, d)
                if d > OS_TOL:
                    raise SystemExit(f"{sheet.kind} {mid} {name} {i}: O and S differ by {d}")
    sheet.os_max = os_max


def _check_closed(sheet, mid, orc, chi, look, age):
    """A closed form, when the model has one, must match route O."""
    for i, z in enumerate(sheet.zs):
        cf = orc.closed_forms(z)
        if cf is None:
            continue
        triples = (("chi", chi[i], cf[0]), ("lookback", look[i], cf[1]), ("age", age[i], cf[2]))
        for name, u, v in triples:
            if v is None or u is None:
                if (v is None) != (u is None):
                    raise SystemExit(f"{sheet.kind} {mid} {name}: closed form validity differs")
                continue
            d = abs(u - v) / max(abs(v), mpf(10) ** -30 * (1 + abs(z)))
            if d > mpf(10) ** -35:
                raise SystemExit(f"{sheet.kind} {mid} {name} z={sheet.zs_f[i]}: closed form differs by {d}")


def _adder(sheet, mf, xf, mid):
    """Record one row unless its oracle value is outside the range of this file."""

    def _add(name, zi, z2i, o, sc):
        if o is not None and o != 0 and not sheet.lo < abs(o) < sheet.hi:
            return False
        args = [sheet.T(sheet.zs_f[j]) for j in (zi, z2i) if j is not None]
        xargs = [np.float64(sheet.zs_f[j]) for j in (zi, z2i) if j is not None]
        sheet.values[(name, mid, zi, z2i)] = {
            "o": o, "scale": sc, "y": call(mf[name], *args), "x": call(xf[name], *xargs)}
        sheet.order.append((name, mid, zi, z2i))
        return True

    return _add


def _chi_between(segs, i, j):
    """Sum of chi on (i, j], or None when a piece has no value. Empty span is 0."""
    total = mpf(0)
    for n in range(i + 1, j + 1):
        seg = segs[n]
        if seg is None:
            return None
        total += seg[0]
    return total


def _add_forward(sheet, orc, chi, look, age, segs, add):
    """Point, integral, Hubble and between-redshift rows, in that order."""
    for i, z in enumerate(sheet.zs):
        pv = orc.point_values(z)
        iv = orc.integral_values(z, chi[i], look[i], age[i])
        for name in POINT + INTEGRAL:
            o = pv[name] if name in pv else iv[name]
            sc = None if o is None else scale_of(name, o, orc, z)
            if not add(name, i, None, o, sc):
                sheet.dropped += 1
    add("hubble_distance", None, None, orc.dh, orc.dh)
    add("hubble_time", None, None, orc.th, orc.th)
    for i, j in sheet.z_pairs:
        chi12 = _chi_between(segs, i, j)
        bv = orc.between_values(sheet.zs[j], chi12)
        x1, x2 = mp.log1p(sheet.zs[i]), mp.log1p(sheet.zs[j])
        for name in BETWEEN:
            o = bv[name]
            sc = None if o is None else (abs(o) * (x1 + x2) / (x2 - x1) if j != i else mpf(0))
            if not add(name, i, j, o, sc):
                sheet.dropped += 1


def _build_models(sheet):
    """One pass over the models: routes O and S, then the forward rows."""
    for mid, mkind, h0, om0, ode0, t_cmb0, n_eff, de, w0, wa, _twin in O.MODELS:
        p = (mkind, sheet._rnd(h0), sheet._rnd(om0), sheet._rnd(ode0), sheet._rnd(t_cmb0),
             sheet._rnd(n_eff), de, sheet._rnd(w0), sheet._rnd(wa))
        sheet.params[mid] = p
        orc = O.Oracle(*p)
        sheet.oracles[mid] = orc
        mir = M.Mirror(sheet.T, sheet.consts, sheet.gl, *p)
        xm = XMirror(np.float64, sheet.consts, sheet.gl, *p)
        base_o = orc.base_o(sheet.zs)
        base_s = orc.base_s(sheet.zs)
        chi, look, age, segs = base_o
        _check_os(sheet, mid, base_o, base_s)
        _check_closed(sheet, mid, orc, chi, look, age)
        add = _adder(sheet, mir.functions(), xm.functions(), mid)
        _add_forward(sheet, orc, chi, look, age, segs, add)
        sheet.bases[mid] = (chi, look, age)


def _score_mirror(sheet):
    """Mirror error, the factor k inputs, and route X values that are too far from O."""
    for key in sheet.order:
        v = sheet.values[key]
        o, y = v["o"], v["y"]
        if (o is None) != (y is None):
            raise SystemExit(f"{sheet.kind} {key}: oracle {o} but the float mirror gives {y}")
        if o is None:
            v["x"] = None
            continue
        sc = v["scale"]
        if sc == 0:
            if y != 0:
                raise SystemExit(f"{sheet.kind} {key}: the oracle is 0 but the mirror gives {y}")
            err = 0.0
        else:
            err = float(abs(mpf(y) - o) / (sheet.eps * sc))
        v["err"] = err
        name, mid = key[0], key[1]
        sheet.kmax[(name, mid)] = max(sheet.kmax.get((name, mid), 0.0), err)
        limit = X_DROP * (sc if sc != 0 else 1)
        if v["x"] is not None and abs(mpf(v["x"]) - o) > limit:
            v["x"] = None
            sheet.x_dropped += 1
    for (name, mid), err in sheet.kmax.items():
        if err > sheet.worst.get(name, (0.0, ""))[0]:
            sheet.worst[name] = (err, mid)


def _score_mono(sheet):
    """up or down when the oracle moves strictly with z. Uses pairwise successors."""
    for name in POINT + INTEGRAL:
        for mid in sheet.oracles:
            seq = [sheet.values[(name, mid, i, None)]["o"] for i in range(len(sheet.zs))
                   if (name, mid, i, None) in sheet.values]
            seq = [s for s in seq if s is not None]
            if len(seq) >= 3 and all(b > a for a, b in pairwise(seq)):
                sheet.mono[(name, mid)] = "up"
            elif len(seq) >= 3 and all(b < a for a, b in pairwise(seq)):
                sheet.mono[(name, mid)] = "down"


def _twin_band(sheet, mid, twin):
    """0 for an exact twin, else 1.5 times the largest oracle difference, two digits."""
    worst_d = mpf(0)
    for key in sheet.order:
        if key[1] != mid:
            continue
        a = sheet.values[key]
        b = sheet.values.get((key[0], twin) + key[2:])
        if b is None or a["o"] is None or b["o"] is None:
            continue
        d = abs(a["o"] - b["o"])
        if a["scale"] == 0:
            if d != 0:
                raise SystemExit(f"{sheet.kind} {key}: twin differs at scale 0")
            continue
        worst_d = max(worst_d, d / a["scale"])
    if mid in O.EXACT_TWINS:
        if worst_d > mpf(10) ** -45:
            raise SystemExit(f"{sheet.kind} {mid}: exact twin differs by {worst_d}")
        return 0.0
    return round_up_2(float(worst_d) * 1.5)


def _score_twins(sheet):
    """Twin band of each model that names a twin."""
    for mid, *_rest, twin in O.MODELS:
        if twin is None:
            continue
        sheet.bands[mid] = _twin_band(sheet, mid, twin)


def _model_table(sheet):
    """Model rows, then the bad constructor rows."""
    mrows = []
    for mid, *_rest, twin in O.MODELS:
        p, orc = sheet.params[mid], sheet.oracles[mid]
        mrows.append([mid, p[0]] + [fmt(v) for v in p[1:6]] + [p[6], fmt(p[7]), fmt(p[8]),
                     fmt(orc.ogamma0), fmt(orc.onu0), fmt(orc.ode0), fmt(orc.ok0), str(K_FLOOR),
                     twin or "-", fmt(sheet.bands[mid]) if twin else "-", "-"])
    for n, bad in enumerate(O.BAD_MODELS):
        p = ((bad[0],) + tuple(sheet._rnd(v) for v in bad[1:6])
             + (bad[6], sheet._rnd(bad[7]), sheet._rnd(bad[8])))
        mrows.append([f"bad_{n:02d}", p[0]] + [fmt(v) for v in p[1:6]] + [p[6], fmt(p[7]), fmt(p[8])]
                     + ["-"] * 4 + [str(K_FLOOR), "-", "-", bad[9]])
    return mrows


def _value_table(sheet):
    """Value rows in the order they were recorded."""
    vrows = []
    for key in sheet.order:
        name, mid, zi, z2i = key
        v = sheet.values[key]
        k = max(K_FLOOR, pow2ceil(4 * sheet.kmax.get((name, mid), 0.0)))
        vrows.append([name, mid, fmt(None if zi is None else sheet.zs_f[zi]),
                      fmt(None if z2i is None else sheet.zs_f[z2i]), fmt(v["o"]), dec(v["o"]),
                      fmt(v["scale"]), str(k), fmt(v["x"]), sheet.mono.get((name, mid), "-")])
    return vrows


def _inverse_table(sheet):
    """Inverse rows: grid samples, the zero rows, then the three values with no redshift."""
    irows = []
    for mid in O.INVERSE_MODELS:
        orc = sheet.oracles[mid]
        chi, look, age = sheet.bases[mid]
        for i in sheet.inverse_z:
            z = sheet.zs[i]
            pv = orc.integral_values(z, chi[i], look[i], age[i])
            dv = orc.derivatives(z, chi[i])
            for name in INVERSE:
                exact = pv[INVERSE_OF[name]]
                v = mpf(sheet._rnd(exact))
                dz = (v - exact) / dv[name]
                z_o = z + dz
                sc = abs(z_o) + abs(v / dv[name])
                irows.append([name, mid, fmt(v), fmt(z_o), dec(z_o), fmt(sc), str(K_INVERSE)])
        zero = [name for name in INVERSE if name not in ("redshift_at_distance_modulus",
                                                         "redshift_at_age")]
        for name in zero:
            irows.append([name, mid, "0.0", "0.0", "0.0", "0.0", str(K_INVERSE)])
        chi_inf = orc.chi_infinity_s(sheet.zs[-1], chi[-1])
        age0 = orc.th * age[0]
        for name, v in (("redshift_at_comoving_distance", 1.5 * orc.dh * chi_inf),
                        ("redshift_at_lookback_time", 1.25 * age0),
                        ("redshift_at_age", 1.25 * age0)):
            irows.append([name, mid, fmt(sheet._rnd(v)), "-", "-", "-", str(K_INVERSE)])
    return irows


def model_rows(kind, notes, density=1):
    """All rows of one kind: (model rows, value rows, inverse rows)."""
    sheet = _Sheet(kind, density)
    _build_models(sheet)
    _score_mirror(sheet)
    _score_mono(sheet)
    _score_twins(sheet)
    mrows, vrows, irows = _model_table(sheet), _value_table(sheet), _inverse_table(sheet)
    notes.append(f"largest relative difference of routes O and S (base integrals): {mpmath.nstr(sheet.os_max, 3)}")
    notes.append("largest error of the float mirror per function (units of eps * scale; model): "
                 + ", ".join(f"{n} {e:.1f} ({m})" for n, (e, m) in sorted(sheet.worst.items())))
    notes.append(f"rows not written because the value is outside the range of the file: {sheet.dropped}; "
                 f"x values dropped (more than {X_DROP} from o): {sheet.x_dropped}")
    return mrows, vrows, irows


def write(path, versions, title, columns, rows, rules, notes, density=1):
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
        # Density 1 stays byte for byte the fixtures of today, so the density line is not written then.
        if density != 1:
            fh.write(f"# density: {density}\n")
        fh.write(f"# file: {title}; {len(rows)} rows\n")
        fh.writelines(f"# {line}\n" for line in rules + notes)
        fh.write("\t".join(columns) + "\n")
        for r in rows:
            assert len(r) == len(columns), (path, r)
            fh.write("\t".join(r) + "\n")
    return path, len(rows)


COMMON = ("eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 file are rounded to f32 and "
          "the oracle is computed at the rounded inputs; an oracle value is the nearest binary64 value; "
          f"route O: mpmath {mpmath.__version__} at {DPS} digits")
MODEL_RULES = [
    COMMON,
    "one row per model: kind flat (ode0 is '-': derived) or curved; de lambda, w (w0 is w) or w0wa; h0 in "
    "km/s/Mpc, t_cmb0 in K",
    "ogamma0, onu0, ode0_o, ok0_o: the oracle values of the derived parameters; checks: "
    "|y - ogamma0| <= k eps ogamma0, the same for onu0, |y - ode0_o| <= k eps (1 + om0 + or0), "
    "|y - ok0_o| <= k eps (1 + om0 + ode0 + or0)",
    "twin, twin_band (route P): the model that gives nearly the same values, and the bound: "
    "|y - y_twin| <= twin_band * scale + 2 k eps scale for each row of values (k, scale of that row); "
    "twin_band is 0 for a model that is the same model in another form (w = -1; wa = 0), else 1.5 times "
    "the largest oracle difference over the rows",
    "error: '-' or the name of the bad input: the constructor must return InvalidInput with that name",
]
VALUE_RULES = [
    COMMON,
    "function model z z2: z2 only for a function of two redshifts; z is '-' for a function of the model only; "
    "o: the oracle value ('-': the function must return the error NoValue); o_dec: 30 digits",
    "units: distances Mpc, times Gyr, critical_density kg/m^3, hubble_parameter km/s/Mpc, comoving_volume "
    "Mpc^3 (whole sky), differential_comoving_volume Mpc^3 per unit z per steradian, kpc per arcmin",
    "route O check: |y - o| <= k * eps * scale. scale is |o|, except: distance_modulus max(|o|, 1); "
    "the functions of E and the omega functions |o| * max(1, (sum of the sizes of the terms of P(a)) / P(a)) "
    "(cancellation in a closed model); omega_curvature of a curved model at least a^2 / P(a) and "
    "omega_dark_energy of a flat model |o| * max(1, 1 / ode0) (the rounding of the derived parameter); "
    "the functions of two redshifts |o| * (x1 + x2) / (x2 - x1), x = ln(1 + z) (the rounding of the limits)",
    "k (per function and model): the smallest power of two >= 4 * (largest error of the float mirror of the "
    f"stable method in this type, tools/oracle/mirror.py, in units of eps * scale), at least {K_FLOOR}",
    "x (route X): scipy.integrate.quad (float64) of the integral over z, and the formula in numpy float64 "
    "('-': none, or dropped); check |y - x| <= k * eps * scale + |x - o|",
    "mono (route P): up or down when the oracle rises or falls strictly with z over the rows of the model; "
    "check: no step against it larger than 2 * k * eps * scale",
]
INVERSE_RULES = [
    COMMON,
    "function model value: the function must return the redshift z at which the forward function has this "
    "value (z '-': no redshift at or above 0 has it: NoValue)",
    "z: the oracle (the forward oracle at a grid redshift, the value rounded to the type, one Newton "
    "correction with the exact derivative); scale = |z| + |value / (d value / d z)|: a relative rounding of "
    f"the value moves z by that much; check |y - z| <= k * eps * scale, k = {K_INVERSE} for every row "
    "(not measured by a float mirror)",
]
CONSTANT_RULES = [
    f"route O: the definitions of tools/oracle/models.py in mpmath at {DPS} digits; value: the nearest "
    "binary64 value; check: the constant of src/constants.rs has exactly these bits",
]


def write_gauss(path, versions):
    xs, ws = O.gauss_legendre_8()
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("//! The nodes and weights of the 8-point Gauss-Legendre rule.\n//!\n")
        fh.write(f"//! Generated by tools/oracle/gen_fixtures.py {GENERATOR_VERSION} "
                 f"(tools/oracle/models.py); {versions}; {DPS} digits.\n")
        fh.write("//! Zeros of the Legendre polynomial P_8 by Newton iteration; weights\n"
                 "//! `2 / ((1 - x^2) P_8'(x)^2)`; checked exact for the even powers to x^14.\n//!\n"
                 "//! Do not edit this file: `tests/fixtures/MANIFEST` holds its sha256 and the gate checks it.\n"
                 "//! The values are the nearest binary64 values. The f32 rule uses `Float::from_f64` of them.\n\n")
        fh.write("/// The positive nodes on [-1, 1], rising. The rule also uses their negatives.\n")
        fh.write("pub(crate) const GL8_X: [f64; 4] = [\n")
        fh.writelines(f"    {float(x)!r},\n" for x in xs)
        fh.write("];\n\n/// The weights of the nodes of `GL8_X`.\n")
        fh.write("pub(crate) const GL8_W: [f64; 4] = [\n")
        fh.writelines(f"    {float(w)!r},\n" for w in ws)
        fh.write("];\n")
    return path, 0


def check_constants(root):
    """src/constants.rs must hold the nearest binary64 value of each oracle constant."""
    text = open(os.path.join(root, "src", "constants.rs"), encoding="utf-8").read()
    found = {n: float(v.replace("_", "")) for n, v in
             re.findall(r"^pub const (\w+): f64 = ([^;]+);", text, re.MULTILINE)}
    want = {n: float(v) for n, v in O.constants().items()}
    if found != want:
        raise SystemExit(f"src/constants.rs differs from the oracle: {sorted(set(found.items()) ^ set(want.items()))}")


def sha256(path):
    with open(path, "rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default=None)
    ap.add_argument("--gauss", default="src/generated/gauss.rs")
    ap.add_argument("--density", type=int, default=1)
    args = ap.parse_args()
    if args.density < 1:
        msg = "--density must be an integer >= 1"
        raise SystemExit(msg)
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.abspath(os.path.join(here, "..", ".."))
    if args.density > 1:
        if args.out is None:
            msg = "--out is required when --density is greater than 1"
            raise SystemExit(msg)
        refuse_fixture_dir(root, args.out)
        pathlib.Path(args.out).mkdir(parents=True, exist_ok=True)
    elif args.out is None:
        args.out = "tests/fixtures"
    warnings.simplefilter("ignore")
    mp.dps = DPS
    t0 = time.time()
    check_constants(root)
    versions = (f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
                f"scipy {scipy.__version__}; date {args.date}")
    files = [write(os.path.join(args.out, "constants.tsv"), versions, "the constants of src/constants.rs",
                   ["name", "value", "value_dec"],
                   [[n, fmt(v), dec(v)] for n, v in O.constants().items()], CONSTANT_RULES, [],
                   args.density)]
    for kind in ("f64", "f32"):
        suf = "" if kind == "f64" else "_f32"
        notes = []
        mrows, vrows, irows = model_rows(kind, notes, args.density)
        files.append(write(os.path.join(args.out, f"models{suf}.tsv"), versions, f"{kind} models",
                           ["id", "kind", "h0", "om0", "ode0", "t_cmb0", "n_eff", "de", "w0", "wa",
                            "ogamma0", "onu0", "ode0_o", "ok0_o", "k", "twin", "twin_band", "error"],
                           mrows, MODEL_RULES, [], args.density))
        files.append(write(os.path.join(args.out, f"values{suf}.tsv"), versions, f"{kind} function values",
                           ["function", "model", "z", "z2", "o", "o_dec", "scale", "k", "x", "mono"],
                           vrows, VALUE_RULES, notes, args.density))
        files.append(write(os.path.join(args.out, f"inverse{suf}.tsv"), versions,
                           f"{kind} redshift from a value",
                           ["function", "model", "value", "z", "z_dec", "scale", "k"],
                           irows, INVERSE_RULES, [], args.density))
        print(f"{kind}: {time.time() - t0:.1f} s; " + "; ".join(notes[1:]), flush=True)
    # The node table does not depend on the redshift grid. A dense run must not rewrite src/.
    tracked = list(files)
    if args.density == 1:
        tracked.append(write_gauss(args.gauss, versions))
        tracked += [(os.path.join(here, n), 0) for n in ("models.py", "mirror.py", "gen_fixtures.py")]
    with open(os.path.join(args.out, "MANIFEST"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("# sha256 of each fixture file, of the generated node table and of the generator sources; "
                 "rows = data rows (0 for a source file). Written by tools/oracle/gen_fixtures.py; checked "
                 "by tools/check_fixtures.py.\n")
        if args.density != 1:
            fh.write(f"# density: {args.density}\n")
        fh.writelines(f"{sha256(path)}  {n}  {os.path.relpath(os.path.abspath(path), root)}\n" for path, n in tracked)


if __name__ == "__main__":
    main()
