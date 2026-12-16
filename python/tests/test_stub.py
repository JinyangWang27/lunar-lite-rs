"""The stub's docstrings match help(). stubtest checks the signatures."""

from __future__ import annotations

import ast
import inspect
from collections.abc import Iterator
from pathlib import Path

import pytest

import lunar_lite

STUB = ast.parse((Path(__file__).parent.parent / "lunar_lite.pyi").read_text(encoding="utf-8"))


def _documented(node: ast.Module | ast.ClassDef, prefix: str = "") -> Iterator[tuple[str, str | None]]:
    for child in node.body:
        if isinstance(child, (ast.ClassDef, ast.FunctionDef)) and not child.name.startswith("_"):
            yield prefix + child.name, ast.get_docstring(child)
            if isinstance(child, ast.ClassDef):
                yield from _documented(child, f"{child.name}.")


@pytest.mark.parametrize(("name", "docstring"), list(_documented(STUB)))
def test_docstrings(name: str, docstring: str | None) -> None:
    """Every public class, method, property and function has the same docstring."""
    item: object = lunar_lite
    for part in name.split("."):
        item = getattr(item, part)
    assert docstring
    assert inspect.getdoc(item) == docstring


def test_stub_covers_the_module() -> None:
    """The stub documents every public name."""
    stub_names = {name for name, _ in _documented(STUB) if "." not in name}
    assert stub_names == {name for name in lunar_lite.__all__ if not name.startswith("_")}


def test_types_without_a_constructor() -> None:
    """Calling them fails, and mypy rejects it (it reports an unused ignore otherwise)."""
    with pytest.raises(TypeError):
        lunar_lite.StemBranch()  # type: ignore[call-arg]
    with pytest.raises(TypeError):
        lunar_lite.SolarTerm()  # type: ignore[call-arg]
    with pytest.raises(TypeError):
        lunar_lite.SolarTermDateTime()  # type: ignore[call-arg]
    with pytest.raises(TypeError):
        lunar_lite.FourPillars()  # type: ignore[call-arg]
    with pytest.raises(TypeError):
        lunar_lite.SolarTerm(0)  # type: ignore[arg-type]
