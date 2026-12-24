"""Given the Python binding, uncertain arguments follow the shared C propagation.

Scenarios: plain compatibility, measured arguments, shared uncertainty, near limit, rejected
inputs, output availability, usage pages. The offline class ``Meas`` below stands in for any
uncertainty package; the binding never imports one.
"""

import inspect
import math
import re
import sys
import warnings
from operator import attrgetter
from pathlib import Path

import pyrmathcosmo as rc
import pytest
from pyrmathcosmo import _uncertain

ROOT = Path(__file__).resolve().parents[2]
MODEL = rc.Cosmology.flat(70, 0.3)
_SD: dict[int, float] = {}


class Meas:
    """A linear offline uncertain number: nominal plus coefficients on independent sources."""

    def __init__(
        self, nominal: float, std_dev: float = 0.0, terms: dict | None = None
    ) -> None:
        """Make a fresh source, or an expression over existing sources."""
        self.nominal = nominal
        if terms is None:
            terms = {id(self): 1.0}
            _SD[id(self)] = std_dev
        self.terms = terms

    @property
    def std_dev(self) -> float:
        """Deviation of the expression."""
        if self.terms == {id(self): 1.0}:
            return _SD[id(self)]
        return math.sqrt(sum((c * _SD[s]) ** 2 for s, c in self.terms.items()))

    def covariance(self, other: "Meas") -> float:
        """Shared-source covariance."""
        return sum(
            c * other.terms[s] * _SD[s] ** 2
            for s, c in self.terms.items()
            if s in other.terms
        )

    def _lin(self, other: object, sign: float) -> "Meas":
        terms = self.terms.copy()
        nominal = self.nominal
        if isinstance(other, Meas):
            for s, c in other.terms.items():
                terms[s] = terms.get(s, 0.0) + sign * c
            nominal += sign * other.nominal
        else:
            nominal += sign * float(other)  # type: ignore[arg-type]
        return Meas(nominal, terms=terms)

    def __add__(self, other: object) -> "Meas":
        """Operator on the linear terms."""
        return self._lin(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: object) -> "Meas":
        """Operator on the linear terms."""
        return self._lin(other, -1.0)

    def __rsub__(self, other: object) -> "Meas":
        """Operator on the linear terms."""
        return (self * -1.0)._lin(other, 1.0)

    def __mul__(self, factor: float) -> "Meas":
        """Operator on the linear terms."""
        return Meas(
            self.nominal * factor, terms={s: c * factor for s, c in self.terms.items()}
        )

    __rmul__ = __mul__


def test_plain_compatibility() -> None:
    """Scenario Python plain compatibility: the plain path is untouched and probes nothing."""
    assert "pyrmathuncertain" not in sys.modules

    class Probe(float):
        @property
        def nominal(self) -> float:
            message = "nominal probed on the numeric path"
            raise AssertionError(message)

        std_dev = nominal

    value = rc.comoving_distance(MODEL, Probe(0.5))
    assert type(value) is float
    assert value == rc.comoving_distance.__wrapped__(MODEL, 0.5)  # pyright: ignore[reportFunctionMemberAccess]
    assert list(inspect.signature(rc.age).parameters) == list(
        inspect.signature(rc.age.__wrapped__).parameters  # pyright: ignore[reportFunctionMemberAccess]
    )
    with pytest.raises(TypeError):
        rc.comoving_distance(MODEL, "x")  # pyright: ignore[reportCallIssue, reportArgumentType]
    with pytest.raises(rc.InvalidInputError):
        rc.comoving_distance(MODEL, -1.0)


def test_measured_arguments_match_reference() -> None:
    """Scenario Python measured arguments: nominal bits equal the plain result, deviations match."""
    checked = 0
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        name = f[2]
        if (
            f[0] != "1"
            or f[1] != "lambda"
            or float(f[10]) == 0.0
            or not hasattr(rc, name)
        ):
            continue
        values, sds, grad = (
            list(map(float, f[3 + 8 * k : 11 + 8 * k])) for k in range(3)
        )
        model = rc.Cosmology.flat(values[0], values[1])
        try:
            plain = getattr(rc, name).__wrapped__(model, values[7])
        except TypeError:
            continue
        got = getattr(rc, name)(model, Meas(values[7], sds[7]))
        assert got.nominal == plain, name
        assert got.std_dev == pytest.approx(
            abs(grad[7]) * sds[7], rel=1e-9, abs=1e-300
        ), name
        checked += 1
    assert checked >= 10
    exact = rc.comoving_distance(MODEL, 0.5)
    assert type(exact) is float
    low, high = Meas(0.2, 0.01), Meas(0.9, 0.02)
    both = rc.comoving_distance_between(MODEL, low, high)
    assert both.nominal == rc.comoving_distance_between.__wrapped__(MODEL, 0.2, 0.9)  # pyright: ignore[reportFunctionMemberAccess]
    mixed = rc.comoving_distance_between(MODEL, 0.2, high)
    assert 0 < mixed.std_dev < both.std_dev
    hot = rc.Cosmology.flat(70, 0.3, t_cmb0=2.725, n_eff=3.046)
    ob0 = rc.sound_horizon(hot, Meas(0.045, 0.001), 1000.0)
    assert ob0.nominal == rc.sound_horizon.__wrapped__(hot, 0.045, 1000.0)  # pyright: ignore[reportFunctionMemberAccess]
    assert ob0.std_dev > 0
    stub = (ROOT / "python/pyrmathcosmo/__init__.pyi").read_text()
    first = stub.index("def comoving_distance(")
    assert stub.index("@overload", first - 40) < first
    assert stub.index("-> float", first) < stub.index("-> _U", first)


def test_shared_uncertainty_cancels() -> None:
    """Scenario Python shared uncertainty: caller operators keep the combined derivative."""
    x = Meas(0.5, 0.01)
    a = rc.comoving_distance(MODEL, x)
    b = rc.comoving_distance(MODEL, x)
    d = a - b
    assert d.nominal == 0.0
    assert d.std_dev == 0.0
    c = a - 2 * b
    assert c.std_dev == pytest.approx(a.std_dev, rel=1e-12)
    # Correlated inputs: equal inputs through covariance give a fully correlated pair.
    base = Meas(0.5, 0.01)
    twin = base * 1.0
    wide = rc.comoving_distance_between(MODEL, Meas(0.2, 0.01), Meas(0.9, 0.01))
    tied = rc.comoving_distance_between(MODEL, base * 0.2, twin * 0.9)
    assert tied.std_dev != wide.std_dev


def test_near_limit_warns() -> None:
    """Scenario Python near limit: a warning names the input and the result is kept."""
    assert issubclass(rc.NearLimitWarning, UserWarning)
    with pytest.warns(rc.NearLimitWarning, match="z"):
        got = rc.comoving_distance(MODEL, Meas(0.001, 0.01))
    assert got.std_dev > 0
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        rc.comoving_distance(MODEL, Meas(0.5, 0.01))


def test_rejected_inputs() -> None:
    """Scenario Python rejected inputs: errors name the input; arrays raise TypeError."""
    with pytest.raises(rc.CosmoError) as bad:
        rc.comoving_distance(MODEL, Meas(0.5, -1.0))
    assert bad.value.name == "std_dev"
    with pytest.raises(rc.InvalidInputError) as nominal:
        rc.comoving_distance(MODEL, Meas(-1.0, 0.1))
    assert nominal.value.name == "z"
    with pytest.raises(TypeError, match="array"):
        rc.comoving_distance(MODEL, [Meas(0.5, 0.1)])  # pyright: ignore[reportCallIssue, reportArgumentType]
    with pytest.raises(TypeError, match="real number"):
        rc.comoving_distance(MODEL, Meas("x", 0.1))  # type: ignore[arg-type]

    class Wild(Meas):
        def covariance(self, other: Meas) -> float:
            return 9.0 * self.std_dev * other.std_dev

    with pytest.raises(rc.CosmoError) as corr:
        rc.comoving_distance_between(MODEL, Wild(0.2, 0.01), Wild(0.9, 0.01))
    assert corr.value.name == "corr"


def test_output_availability(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario Python output availability: an unavailable output raises the binding error."""

    def fake(*args: object) -> int:
        attrgetter("_obj")(args[-3]).value = 2
        attrgetter("_obj")(args[-5]).value = math.nan
        return 0

    monkeypatch.setattr(_uncertain, "_prepare", lambda *_: fake)
    with pytest.raises(rc.UnavailableError) as error:
        rc.comoving_distance(MODEL, Meas(0.5, 0.01))
    assert isinstance(error.value, rc.CosmoError)
    assert str(error.value)


def test_usage_pages() -> None:
    """Scenario Python usage pages: plain usage first, uncertainty in a later section."""
    for page in ("docs/python.md", "python/README.md"):
        text = (ROOT / page).read_text()
        match = re.search(r"^#+ .*[Uu]ncertain", text, re.MULTILINE)
        assert match, page
        assert "uncertain" not in text[: match.start()].lower(), page
        assert text.index("```python") < match.start(), page
        later = text[match.start() :]
        assert "plain" in later.lower(), page
        assert "unchanged" in later.lower(), page
