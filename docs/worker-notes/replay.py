import ctypes, re
from pathlib import Path

LIB = ctypes.CDLL(str(Path("target/release/libricemath_cosmo_capi.so").resolve()))
KN = ["unknown_error", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"]


class Det(ctypes.Structure):
    _fields_ = [("code", ctypes.c_int32), ("set", ctypes.c_uint32), ("e", ctypes.c_uint64), ("f", ctypes.c_uint64),
                ("i", ctypes.c_uint64), ("ev", ctypes.c_double), ("fv", ctypes.c_double),
                ("field", ctypes.c_char * 32), ("reason", ctypes.c_char * 128)]


def mk(ft):
    class P(ctypes.Structure):
        _fields_ = [(k, ft) for k in ("h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa")] + [("kind", ctypes.c_int32), ("dark_energy", ctypes.c_int32)]

    class M(ctypes.Structure):
        _fields_ = [(k, ft) for k in ("h0", "om0", "ode0", "ogamma0", "onu0", "or0", "ok0")] + [("flat", ctypes.c_int32)]

    return P, M


def call(name, params, args, f32=False):
    ft = ctypes.c_float if f32 else ctypes.c_double
    P, M = mk(ft)
    p = P(**params)
    fn = getattr(LIB, "rm_cosmo_" + name + ("_f32" if f32 else ""))
    d = Det()
    if name == "model":
        out = M()
        fn.argtypes = [ctypes.POINTER(P), ctypes.POINTER(M), ctypes.POINTER(Det)]
        rc = fn(ctypes.byref(p), ctypes.byref(out), ctypes.byref(d))
    else:
        out = ft()
        fn.argtypes = [ctypes.POINTER(P)] + [ft] * len(args) + [ctypes.POINTER(ft), ctypes.POINTER(Det)]
        rc = fn(ctypes.byref(p), *args, ctypes.byref(out), ctypes.byref(d))
    return rc, out, d


def model_of(text):
    return {k: float(v) for k, v in re.findall(r"(\w+) => ([-\d.]+)", text)}


def replay(code):
    """Replay a Perl example block through the C library (no FFI::Platypus on this machine)."""
    out, params, mv = [], {"h0": 70.0, "om0": 0.3}, None
    text = code
    m = re.search(r"my \$ok = eval \{ (\w+)\( (\{[^}]*\}), ([-\d.]+) \); 1 \};", text)
    if m:
        rc, o, d = call(m.group(1), model_of(m.group(2)), [float(m.group(3))])
        kind = d.code & 255
        if "printf" in text:
            return "%s: field %s: %s" % (KN[kind], d.field.decode(), d.reason.decode())
        return "no value" if kind == 2 else "other"
    for line in text.split("\n"):
        r = re.match(r"my \$r = (\{[^}]*\});", line)
        if r:
            params = model_of(r.group(1))
            continue
        if line.startswith("my $m = model"):
            _, mv, d = call("model", params, [])
            continue
        if "$m->{h0}" in line:
            out.append("%.1f %.1f %.1f %d" % (mv.h0, mv.om0, mv.ode0, mv.flat))
            continue
        r = re.match(r'printf "%\.6f( Mpc)?\\n", (\w+?)(_f32)?\( (\$c|\$r|\{[^}]*\})((?:, [-\d.]+)*) \);', line)
        assert r, line
        p = params if r.group(4) in ("$c", "$r") else model_of(r.group(4))
        args = [float(x) for x in r.group(5).split(",")[1:]]
        rc, o, d = call(r.group(2), p, args, bool(r.group(3)))
        assert rc == 0, (line, d.reason)
        out.append("%.6f%s" % (o.value, r.group(1) or ""))
    return "\n".join(out)
