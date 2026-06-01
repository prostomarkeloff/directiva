"""directiva.lint — the standard "batteries" pack for the classic lint use case.

A concrete action vocabulary (``suppress`` / ``de-escalate`` / ``escalate`` / ``note`` / ``set``),
a three-rung severity ladder, and a combine policy:

    >>> from directiva import parse
    >>> from directiva import lint
    >>> ds = [parse("de-escalate:<method>get_*@*/tests/*=test fixtures")]
    >>> lint.fold(lint.ERROR, ds, ["get_user"], qualifier="method", scopes=["src/tests/x.py"])
    Outcome(severity='warning', dropped=False, notes=['test fixtures'])

Actions that aren't lint verbs are inert. No dedup — a duplicated ``de-escalate`` steps twice.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Final, Literal, NamedTuple

from ._directiva import lint_fold as _fold, lint_settings as _settings

if TYPE_CHECKING:
    from . import Directive

Severity = Literal["error", "warning", "info"]

ERROR: Final[Severity] = "error"
WARNING: Final[Severity] = "warning"
INFO: Final[Severity] = "info"

__all__ = ["Outcome", "Severity", "fold", "extract_settings", "ERROR", "WARNING", "INFO"]


class Outcome(NamedTuple):
    """The result of folding directives onto one target."""

    severity: Severity
    dropped: bool
    notes: list[str]


def fold(
    current: Severity,
    directives: list[Directive],
    names: list[str],
    *,
    qualifier: str | None = None,
    scopes: list[str] | None = None,
) -> Outcome:
    """Apply the lint combine policy to a target, in order:
    notes accumulate from every match → ``current`` is stepped by the summed
    escalate(−1)/de-escalate(+1) (saturating) → ``dropped`` if any ``suppress`` matches.

    Directives whose action isn't a lint verb (and ``set`` — see :func:`extract_settings`) are inert.
    """
    return Outcome(*_fold(current, directives, names, qualifier=qualifier, scopes=scopes))


def extract_settings(directives: list[Directive]) -> list[tuple[str, str]]:
    """Collect every ``set:KEY=VALUE`` directive as ``(key, value)`` pairs, in order.

    KEY is the directive's NAME (literal), VALUE its NOTE (empty if absent). You validate/apply
    them against your own configuration.
    """
    return _settings(directives)
