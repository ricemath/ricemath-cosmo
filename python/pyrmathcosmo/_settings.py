"""The settings record: values, ``ricemath.yml`` and ``.env`` text, and the environment.

Python reads files and the environment; the text goes to the parser of the C library.
The order of the sources, last wins: defaults, the file named by ``RICEMATH_CONFIG``, the
variables ``RICEMATH_COSMO_*``, the program (an attribute is set), the argument ``settings=``.
No folder is searched.
"""

from __future__ import annotations

import ctypes as ct
import inspect
import os
import re
from collections.abc import Callable, Mapping
from functools import wraps
from pathlib import Path
from typing import Any

from ._errors import check
from ._native import LIB, ErrorDetail

_CAPACITY = 16384
ENV_PREFIX = "RICEMATH_COSMO_"
CONFIG_VARIABLE = "RICEMATH_CONFIG"
# RICEMATH_COSMO_LIB names the C library for the loader; it is not a key.
_NOT_KEYS = frozenset({"RICEMATH_COSMO_LIB"})
_SELECTS = (
    "parameters",
    "halo_reference",
    "concentration_relation",
    "multiplicity_function",
)


class ConfigError(ValueError):
    """A key or a value that the settings do not accept, or text that is not config text."""

    def __init__(
        self, status: int, key: str, reason: str, line: int, start: int, end: int
    ) -> None:
        """Keep the status, the argument name, the reason, the line and the byte range."""
        super().__init__(
            f"{reason} ({key}, line {line})" if line else f"{reason} ({key})"
        )
        self.status = status
        self.key = key
        self.reason = reason
        self.line = line
        self.start = start
        self.end = end


class KeyInfo(ct.Structure):
    """The record of ``rm_cosmo_settings_info``."""

    _fields_ = [
        ("has_default", ct.c_int32),
        ("default_value", ct.c_double),
        ("min", ct.c_double),
        ("max", ct.c_double),
        ("min_open", ct.c_int32),
        ("key", ct.c_char * 48),
        ("unit", ct.c_char * 32),
        ("default_name", ct.c_char * 64),
        ("citation", ct.c_char * 160),
        ("locator", ct.c_char * 64),
        ("text", ct.c_char * 192),
    ]


_D, _P, _S, _DP = ct.c_double, ct.c_char_p, ct.c_void_p, ct.POINTER(ErrorDetail)
_SIGNATURES: dict[str, list[Any]] = {
    "default": [_S],
    "get": [_S, _P, ct.POINTER(_D), _DP],
    "set": [_S, _P, _D, _DP],
    "set_with_sd": [_S, _P, _D, _D, _DP],
    "set_named": [_S, _P, _P, _DP],
    "apply_yaml": [_S, _P, ct.POINTER(ct.c_size_t), _DP],
    "apply_env_text": [_S, _P, ct.POINTER(ct.c_size_t), _DP],
    "apply_env_var": [_S, _P, _P, ct.POINTER(ct.c_int32), _DP],
    "yaml": [_S, ct.c_char_p, ct.c_size_t, ct.POINTER(ct.c_size_t), _DP],
    "fingerprint": [_S, ct.POINTER(ct.c_uint64), _DP],
    "validate": [_S, _DP],
    "info": [ct.c_size_t, ct.POINTER(KeyInfo), _DP],
}
_ready = False


def _prepare() -> None:
    """Set the argument types of the settings calls, one time."""
    global _ready
    if _ready:
        return
    for name, args in _SIGNATURES.items():
        fn = getattr(LIB, "rm_cosmo_settings_" + name)
        fn.argtypes, fn.restype = args, ct.c_int32
    LIB.rm_cosmo_settings_size.restype = ct.c_size_t
    LIB.rm_cosmo_settings_info_count.restype = ct.c_size_t
    _ready = True


def _call(name: str, *args: Any, key: str = "") -> None:
    """Call a settings function and raise ConfigError on a status other than 0."""
    detail = ErrorDetail()
    status = getattr(LIB, "rm_cosmo_settings_" + name)(*args, ct.byref(detail))
    if status != 0:
        reason = detail.reason.decode()
        line = detail.index if detail.set & 4 else 0
        raise ConfigError(
            status,
            detail.field.decode() or key,
            reason,
            line,
            detail.expected,
            detail.found,
        )


def _infos() -> list[dict[str, Any]]:
    """The documentation of each key."""
    _prepare()
    out = []
    for i in range(LIB.rm_cosmo_settings_info_count()):
        k = KeyInfo()
        _call("info", i, ct.byref(k))
        out.append(
            {
                "key": k.key.decode(),
                "unit": k.unit.decode(),
                "citation": k.citation.decode(),
                "locator": k.locator.decode(),
                "text": k.text.decode(),
                "default": k.default_value if k.has_default else None,
                "default_name": k.default_name.decode() or None,
                "min": k.min,
                "max": k.max,
            }
        )
    return out


_INFO_CACHE: list[dict[str, Any]] = []
_KEY_CACHE: dict[str, str] = {}


def _info() -> list[dict[str, Any]]:
    if not _INFO_CACHE:
        _INFO_CACHE.extend(_infos())
    return _INFO_CACHE


def _attr(key: str) -> str:
    return key.replace(".", "_")


def load_env_file(path: str | os.PathLike[str]) -> dict[str, str]:
    """Read a ``.env`` file and give the ``RICEMATH_COSMO_*`` lines as a dict; os.environ stays.

    The text is not parsed here: the C parser reads it in ``Settings.apply_env_text``.
    This function only picks the lines of the file, for a program that wants to look at them.
    """
    out: dict[str, str] = {}
    for raw in Path(path).read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if line.startswith("export "):
            line = line[7:].lstrip()
        name, sep, value = line.partition("=")
        name = name.strip()
        if sep and name.startswith(ENV_PREFIX):
            out[name] = value.strip().strip("'\"")
    return out


class Settings:
    """The settings of the cosmology functions: one attribute for each key.

    A dot of a key is an underscore in the attribute: ``parameters.h0`` is ``parameters_h0``;
    the standard deviation of ``parameters.h0`` is ``parameters_h0_sd``.
    """

    def __init__(self) -> None:
        """Make the default settings."""
        _prepare()
        object.__setattr__(
            self, "_block", (ct.c_uint64 * (LIB.rm_cosmo_settings_size() // 8 + 1))()
        )
        object.__setattr__(self, "_source", {})
        _call("default", ct.byref(self._block))  # type: ignore[attr-defined]

    # -- the block
    def _p(self) -> Any:
        return ct.byref(self._block)  # type: ignore[attr-defined]

    def _keys(self) -> dict[str, str]:
        if not _KEY_CACHE:
            probe = Settings.__new__(Settings)
            object.__setattr__(
                probe,
                "_block",
                (ct.c_uint64 * (LIB.rm_cosmo_settings_size() // 8 + 1))(),
            )
            _call("default", ct.byref(probe._block))
            for i in _info():
                k = i["key"]
                if k in _SELECTS:
                    continue
                for suffix in ("", "_sd"):
                    try:
                        probe._get(k + suffix)
                    except ConfigError:
                        continue
                    _KEY_CACHE[_attr(k) + suffix] = k + suffix
        return _KEY_CACHE

    def _selects(self) -> dict[str, str]:
        text = self.yaml()
        found: dict[str, str] = {}
        m = re.search(r"^  halo_reference: (\S+)", text, re.MULTILINE)
        if m:
            found["halo_reference"] = m.group(1)
        for block in ("parameters", "concentration_relation", "multiplicity_function"):
            m = re.search(rf"^  {block}:.*\n    set: (\S+)", text, re.MULTILINE)
            if m:
                found[block] = m.group(1)
        return found

    def _snapshot(self) -> dict[str, Any]:
        snap: dict[str, Any] = dict(self._selects())
        for i in _info():
            k = i["key"]
            if k in _SELECTS:
                continue
            for suffix in ("", "_sd"):
                try:
                    snap[k + suffix] = self._get(k + suffix)
                except ConfigError:
                    pass
        return snap

    def _get(self, key: str) -> float:
        out = ct.c_double()
        _call("get", self._p(), key.encode(), ct.byref(out), key=key)
        return out.value

    def _mark(self, before: dict[str, Any], label: str) -> None:
        after = self._snapshot()
        for k, v in after.items():
            if before.get(k) != v:
                self._source[k] = label  # type: ignore[attr-defined]

    # -- attributes
    def __getattr__(self, name: str) -> Any:
        if name.startswith("_"):
            raise AttributeError(name)
        if name in _SELECTS:
            return self._selects()[name]
        key = self._keys().get(name)
        if key is None:
            raise AttributeError(name)
        return self._get(key)

    def __setattr__(self, name: str, value: Any) -> None:
        keys = self._keys()
        if name not in keys and name not in _SELECTS:
            raise AttributeError(f"Settings has no key {name!r}")
        before = self._snapshot()
        if name in _SELECTS:
            _call("set_named", self._p(), name.encode(), str(value).encode(), key=name)
        else:
            _call("set", self._p(), keys[name].encode(), float(value), key=keys[name])
        self._mark(before, "program")

    def __dir__(self) -> list[str]:
        return sorted([*self._keys(), *_SELECTS])

    def __eq__(self, other: object) -> bool:
        """Equal when the fingerprints are equal."""
        return isinstance(other, Settings) and self.fingerprint() == other.fingerprint()

    __hash__ = None  # type: ignore[assignment]

    def __repr__(self) -> str:
        """Show the fingerprint."""
        return f"Settings(fingerprint={self.fingerprint():#018x})"

    # -- text
    def apply_yaml(self, text: str, source: str = "program") -> int:
        """Apply the text of a ``.yml`` file; give the number of lines applied."""
        return self._apply("apply_yaml", text, source)

    def apply_env_text(self, text: str, source: str = "program") -> int:
        """Apply the text of a ``.env`` file; give the number of lines applied."""
        return self._apply("apply_env_text", text, source)

    def _apply(self, name: str, text: str, source: str) -> int:
        before = self._snapshot()
        n = ct.c_size_t()
        _call(name, self._p(), text.encode(), ct.byref(n))
        self._mark(before, source)
        return n.value

    def apply_env_var(self, name: str, value: str, source: str = "env") -> bool:
        """Apply one variable; ``False`` when the name has not the prefix ``RICEMATH_COSMO_``."""
        before = self._snapshot()
        used = ct.c_int32()
        _call(
            "apply_env_var",
            self._p(),
            name.encode(),
            value.encode(),
            ct.byref(used),
            key=name,
        )
        self._mark(before, source)
        return bool(used.value)

    def set(self, key: str, value: float, std_dev: float | None = None) -> None:
        """Set the value of a key and, when given, its standard deviation."""
        before = self._snapshot()
        if std_dev is None:
            _call("set", self._p(), key.encode(), float(value), key=key)
        else:
            _call(
                "set_with_sd",
                self._p(),
                key.encode(),
                float(value),
                float(std_dev),
                key=key,
            )
        self._mark(before, "program")

    def set_named(self, key: str, name: str) -> None:
        """Set a set or a choice by its name."""
        before = self._snapshot()
        _call("set_named", self._p(), key.encode(), name.encode(), key=key)
        self._mark(before, "program")

    def copy(self) -> Settings:
        """Make an independent copy (the sources are copied too)."""
        new = Settings()
        object.__setattr__(new, "_source", dict(self._source))  # type: ignore[attr-defined]
        new.apply_yaml(self.yaml(), source="program")
        object.__setattr__(new, "_source", dict(self._source))  # type: ignore[attr-defined]
        return new

    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> Settings:
        """Read one ``.yml`` file (or ``.env`` file when the name ends with ``.env``)."""
        s = cls()
        s._read(Path(path))
        return s

    def _read(self, path: Path) -> None:
        text = path.read_text(encoding="utf-8")
        label = f"file:{path}"
        if path.suffix == ".env" or path.name.startswith(".env"):
            self.apply_env_text(text, label)
        else:
            self.apply_yaml(text, label)

    @classmethod
    def from_env(cls, environ: Mapping[str, str] | None = None) -> Settings:
        """Defaults, the file that ``RICEMATH_CONFIG`` names, then ``RICEMATH_COSMO_*`` variables."""
        env = os.environ if environ is None else environ
        s = cls()
        path = env.get(CONFIG_VARIABLE)
        if path:
            s._read(Path(path))
        for name in sorted(env):
            if name.startswith(ENV_PREFIX) and name not in _NOT_KEYS:
                s.apply_env_var(name, env[name], "env")
        return s

    def yaml(self) -> str:
        """The settings as ``.yml`` text, with the source of each default as a comment."""
        buf = ct.create_string_buffer(_CAPACITY)
        needed = ct.c_size_t()
        _call("yaml", self._p(), buf, _CAPACITY, ct.byref(needed))
        return buf.value.decode()

    def fingerprint(self) -> int:
        """The 64-bit fingerprint of the settings."""
        out = ct.c_uint64()
        _call("fingerprint", self._p(), ct.byref(out))
        return out.value

    def validate(self) -> None:
        """Raise ConfigError when a number is outside the range of its key."""
        _call("validate", self._p())

    def describe(self) -> dict[str, dict[str, Any]]:
        """For each key: value, standard deviation, unit, citation, locator and source."""
        selects = self._selects()
        out: dict[str, dict[str, Any]] = {}
        for i in _info():
            k = i["key"]
            if k in _SELECTS:
                value, sd = selects[k], None
            elif k.endswith("_sd"):
                continue
            else:
                try:
                    value = self._get(k)
                except ConfigError:
                    value = None
                try:
                    sd = self._get(k + "_sd")
                except ConfigError:
                    sd = None
            out[k] = {
                "value": value,
                "std_dev": sd,
                "unit": i["unit"],
                "citation": i["citation"],
                "locator": i["locator"],
                "source": self._source.get(k)
                or self._source.get(k + "_sd")
                or "default",  # type: ignore[attr-defined]
            }
        return out


def _from_process() -> Settings:
    return Settings.from_env()


class _Process:
    """The module-level ``settings``: read from the process at the first use, then a Settings."""

    _real: Settings | None = None

    def _get_real(self) -> Settings:
        if _Process._real is None:
            _Process._real = _from_process()
        return _Process._real

    def __getattr__(self, name: str) -> Any:
        return getattr(self._get_real(), name)

    def __setattr__(self, name: str, value: Any) -> None:
        setattr(self._get_real(), name, value)

    def __dir__(self) -> list[str]:
        return dir(self._get_real())

    def __repr__(self) -> str:
        return repr(self._get_real())


settings: Any = _Process()


def resolve(argument: Settings | None) -> Settings:
    """The settings of a call: the argument, else the module-level ``settings``."""
    return argument if argument is not None else settings._get_real()


_WITH: dict[str, tuple[str, ...]] = {
    "comoving_distance": ("z",),
    "luminosity_distance": ("z",),
    "angular_diameter_distance": ("z",),
    "distance_modulus": ("z",),
    "lookback_time": ("z",),
    "age": ("z",),
    "proper_kpc_per_arcsec": ("z",),
    "luminosity_erg_s": ("z", "flux_erg_s_cm2"),
    "halo_radius_kpc": ("z", "mass_msun"),
    "halo_mass_msun": ("z", "radius_kpc"),
    "halo_concentration": ("mass_msun", "z"),
    "halo_multiplicity": ("sigma", "z"),
}


def _bind_with(name: str, names: tuple[str, ...]) -> Callable[..., float]:
    fn = getattr(LIB, "rm_cosmo_settings_" + name)
    fn.argtypes = [_S, *([_D] * len(names)), ct.POINTER(_D), _DP]
    fn.restype = ct.c_int32

    def call(*args: float, **kw: Any) -> float:
        bound = call.__signature__.bind(*args, **kw)  # type: ignore[attr-defined]
        bound.apply_defaults()
        values = [bound.arguments[n] for n in names]
        s = resolve(bound.arguments["settings"])
        out = ct.c_double()
        detail = ErrorDetail()
        status = getattr(LIB, "rm_cosmo_settings_" + name)(
            s._p(), *(float(v) for v in values), ct.byref(out), ct.byref(detail)
        )
        check(status, ("settings", *names, "out"), detail)
        return out.value

    call.__name__ = name
    call.__doc__ = f"Return {name} for the model and the constants of ``settings``."
    params = [
        inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in names
    ]
    params.append(
        inspect.Parameter(
            "settings", inspect.Parameter.POSITIONAL_OR_KEYWORD, default=None
        )
    )
    call.__signature__ = inspect.Signature(params)  # type: ignore[attr-defined]
    return call


def install(namespace: dict[str, Any]) -> None:
    """Add ``settings=`` to the functions that have a form with settings in Rust.

    A function that exists with a model (``comoving_distance(model, z)``) keeps its bits and
    its signature; with ``settings=`` the model is in the settings and only the numbers follow.
    A function that exists only with settings is added with ``settings=None`` meaning the
    module-level ``settings``.
    """
    for name, names in _WITH.items():
        with_settings = _bind_with(name, names)
        old = namespace.get(name)
        if old is None:
            namespace[name] = with_settings
            continue

        def make(
            old: Callable[..., Any], with_settings: Callable[..., float]
        ) -> Callable[..., Any]:
            @wraps(old)
            def wrapper(*args: Any, settings: Settings | None = None, **kw: Any) -> Any:
                if settings is None:
                    return old(*args, **kw)
                if args and not isinstance(args[0], (int, float)):
                    message = "give the numbers only: the model is in settings="
                    raise TypeError(message)
                return with_settings(*args, settings=settings, **kw)

            return wrapper

        namespace[name] = make(old, with_settings)
