"""Given the compiled package, its stub and version match the code."""

import ast
import inspect
import re
from pathlib import Path

import pytest
from pyrmathcosmo import _native_pyo3 as rp  # pyright: ignore[reportMissingModuleSource]

ROOT = Path(__file__).resolve().parents[1]


def test_stub_parameters() -> None:
    """Given each public name, when compared with the stub, then parameter names agree."""
    tree = ast.parse((ROOT.parent / "pyrmathcosmo" / "_native_pyo3.pyi").read_text())
    stub = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef | ast.ClassDef)}

    def names(node: ast.AST) -> list[str]:
        assert isinstance(node, ast.FunctionDef)
        return [a.arg for a in (*node.args.args, *node.args.kwonlyargs)]

    for node in tree.body:
        if isinstance(node, ast.AnnAssign) and isinstance(node.annotation, ast.Name):
            protocol = stub.get(node.annotation.id)
            if isinstance(protocol, ast.ClassDef):
                call = next(n for n in protocol.body if isinstance(n, ast.FunctionDef))
                assert isinstance(node.target, ast.Name)
                stub[node.target.id] = call

    public = [n for n in dir(rp) if not n.startswith("_")]
    assert public
    for name in public:
        assert name in stub, name
        item = getattr(rp, name)
        if callable(item) and not inspect.isclass(item):
            assert list(inspect.signature(item).parameters) == [
                n for n in names(stub[name]) if n != "self"
            ]
    for method in ("flat", "curved"):
        node = next(n for n in stub["Cosmology"].body if getattr(n, "name", "") == method)
        assert list(inspect.signature(getattr(rp.Cosmology, method)).parameters) == names(node)


def test_version() -> None:
    """Given the manifest, when read, then the version equals the module version."""
    text = (ROOT / "Cargo.toml").read_text()
    found = re.search(r'(?m)^version = "([^"]+)"', text)
    assert found
    assert rp.__version__ == found[1]


def test_error_classes() -> None:
    """Given a bad model, when built, then the typed error carries its fields."""
    with pytest.raises(rp.InvalidInputError) as caught:
        rp.Cosmology.flat(-1, 0.3)
    error = caught.value
    assert isinstance(error, rp.CosmoError)
    assert (error.status, error.status_name, error.name) == (1, "invalid_input", "h0")
    assert error.reason


def test_parameters_flat_and_curved() -> None:
    """Given flat and curved models, when read, then parameters hold the nine ctypes values."""
    flat = rp.Cosmology.flat(70, 0.3)
    assert flat.parameters == (70, 0.3, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0)
    curved = rp.Cosmology.curved(70, 0.3, 0.6, rp.W0Wa(-0.9, 0.2))
    assert curved.parameters == (70, 0.3, 0.6, 0.0, 0.0, -0.9, 0.2, 1.0, 2.0)
    constant = rp.Cosmology.flat(70, 0.3, rp.ConstantW(-0.8))
    assert constant.parameters[5:] == (-0.8, 0.0, 0.0, 1.0)


def test_parameters_read_only() -> None:
    """Given a model, when its parameters are assigned, then the assignment is refused."""
    model = rp.Cosmology.flat(70, 0.3)
    with pytest.raises(AttributeError):
        model.parameters = (1.0,) * 9  # type: ignore[misc]


def _public_name(node: ast.AST) -> str | None:
    """Return the public name a stub statement declares, or None."""
    # PEP 695 aliases are typing declarations; they need not exist at runtime.
    if isinstance(node, ast.TypeAlias):
        return None
    name = getattr(node, "name", None) or getattr(getattr(node, "target", None), "id", None)
    if isinstance(name, ast.Name):
        name = name.id
    return name if name and not name.startswith("_") else None


def _missing_fields(name: str, node: ast.ClassDef, cls: object) -> list[str]:
    """Return missing class-visible fields and methods of a stub class."""
    return [
        f"missing field {name}.{member}"
        for member in map(_public_name, node.body)
        if member
        and isinstance(member, str)
        and cls is not None
        and not hasattr(cls, member)
        and not (
            isinstance(next((item for item in node.body if _public_name(item) == member), None), ast.AnnAssign)
            and member not in getattr(cls, "__annotations__", {})
        )
    ]


def _non_int_members(name: str, node: ast.ClassDef) -> list[str]:
    """Return the constant members of a stub IntEnum class whose value is not an int."""
    problems: list[str] = []
    for member in node.body:
        value = member.value if isinstance(member, ast.Assign | ast.AnnAssign) else None
        if isinstance(value, ast.Constant) and not isinstance(value.value, int):
            problems.append(f"member {name} is not an int")
    return problems


def _class_problems(name: str, node: ast.ClassDef, cls: object) -> list[str]:
    """Return missing fields of a stub class and non-int members of an IntEnum class."""
    problems = _missing_fields(name, node, cls)
    if any(getattr(base, "id", "") == "IntEnum" for base in node.bases):
        problems += _non_int_members(name, node)
    return problems


def stub_problems(source: str, module: object) -> list[str]:
    """Return the names where a type stub and a module disagree (public names, members, IntEnum)."""
    problems: list[str] = []
    for node in ast.parse(source).body:
        name = _public_name(node)
        if name is None:
            continue
        if not hasattr(module, name):
            problems.append(f"missing name {name}")
        if isinstance(node, ast.ClassDef):
            problems += _class_problems(name, node, getattr(module, name, None))
    return problems


STUB = ROOT.parent / "pyrmathcosmo" / "_native_pyo3.pyi"


def test_stub_matches_package() -> None:
    """Given the real stub, when compared, then no name, field or member is missing."""
    assert not stub_problems(STUB.read_text(), rp)


def test_stub_finds_missing_name(tmp_path: Path) -> None:
    """Given a stub with an extra public name, when compared, then the missing name is found."""
    copy = tmp_path / "stub.pyi"
    copy.write_text(STUB.read_text() + "\ndef not_in_package() -> None: ...\n")
    assert "missing name not_in_package" in stub_problems(copy.read_text(), rp)


def test_stub_finds_missing_field(tmp_path: Path) -> None:
    """Given a stub with a changed Cosmology, when compared, then the missing field is found."""
    copy = tmp_path / "stub.pyi"
    text = STUB.read_text().replace(
        "class Cosmology:\n",
        "class Cosmology:\n    def not_a_method(self) -> int: ...\n",
        1,
    )
    copy.write_text(text)
    assert "missing field Cosmology.not_a_method" in stub_problems(copy.read_text(), rp)


def test_stub_finds_non_int_intenum_member(tmp_path: Path) -> None:
    """Given an IntEnum stub class with a str member, when compared, then the member is found."""
    text = STUB.read_text() + '\nclass Mode(IntEnum):\n    FAST = "fast"\n'
    text = text.replace(
        "from typing import Protocol",
        "from enum import IntEnum\nfrom typing import Protocol",
        1,
    )
    copy = tmp_path / "stub.pyi"
    copy.write_text(text)
    assert "member Mode is not an int" in stub_problems(copy.read_text(), rp)
