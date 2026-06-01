"""Type stubs for directiva — a tiny directive mini-language: ACTION:[<KIND>]NAME[@PATH][=NOTE]."""

class DirectiveError(ValueError):
    """Raised when a directive fails to parse, or a ``@file`` fails to load."""

class Directive:
    """One parsed directive: ``ACTION:[<KIND>]NAME[@PATH][=NOTE]``.

    Open-set: ``action`` is the raw token (the crate ships no fixed verb vocabulary). ``str(d)``
    round-trips to the canonical form.
    """

    @property
    def action(self) -> str:
        """The action token, verbatim (e.g. ``"suppress"``, ``"de-escalate"``, or anything)."""

    @property
    def kind(self) -> str | None:
        """The ``<KIND>`` filter, or ``None`` for any kind (``<*>`` / omitted)."""

    @property
    def name(self) -> str:
        """The NAME glob, exactly as written."""

    @property
    def path(self) -> str | None:
        """The ``@PATH`` glob, or ``None``."""

    @property
    def note(self) -> str | None:
        """The ``=NOTE`` text, or ``None``."""

    def matches(
        self,
        names: list[str],
        *,
        qualifier: str | None = None,
        scopes: list[str] | None = None,
    ) -> bool:
        """Does this directive apply to a target with these ``names``?

        ``<KIND>`` (if set) must equal ``qualifier`` exactly; NAME must glob-match one of ``names``;
        ``@PATH`` (if set) must glob-match one of ``scopes``. A directive carrying a ``<KIND>`` never
        matches when ``qualifier`` is ``None``; one carrying ``@PATH`` never matches an empty
        ``scopes``.
        """

class Ladder:
    """A saturating, order-independent ladder over any ordered set.

    Levels are listed most-significant first (``["error", "warning", "info"]``, or anything —
    ``["draft", "review", "final"]``). Stepping is a commutative monoid: sum your deltas, project
    once.
    """

    def __init__(self, levels: list[str]) -> None:
        """Build a ladder from ``levels``, most-significant first."""

    @property
    def levels(self) -> list[str]:
        """All levels, most-significant first."""

    def position(self, level: str) -> int | None:
        """The rung index of ``level``, or ``None`` if it isn't on this ladder."""

    def step(self, level: str, delta: int) -> str:
        """Move ``level`` by ``delta`` rungs, saturating at both ends (``delta>0`` → later)."""

    def fold(
        self,
        current: str,
        directives: list[Directive],
        names: list[str],
        *,
        qualifier: str | None = None,
        scopes: list[str] | None = None,
        steps: dict[str, int] | None = None,
        drop: set[str] | None = None,
        notes: bool = True,
    ) -> tuple[str, bool, list[str]]:
        """Fold matching directives onto a target with **your** verb vocabulary.

        Returns ``(level, dropped, notes)``: notes accumulate from every matching directive,
        ``current`` is stepped by the summed ``steps[action]`` (actions absent from ``steps`` count
        0), and ``dropped`` is ``True`` if any matching action is in ``drop``. The same combine
        shape as :func:`directiva.lint.fold`, but with custom verbs and a custom ladder.
        """

def parse(spec: str, *, actions: set[str] | None = None) -> Directive:
    """Parse one directive string. Raises :class:`DirectiveError` on a malformed input.

    The action token is accepted verbatim (open set). Pass ``actions`` to close the set: an action
    token outside it raises :class:`DirectiveError` (typo catching).
    """

def glob_match(pattern: str, text: str) -> bool:
    """Does the glob ``pattern`` match ``text`` in full?

    Supports ``*`` (any run, **including** ``/``), ``?`` (one byte), ``{a,b}`` alternation,
    ``[a-z]`` / ``[!neg]`` char-classes, and ``\\`` escapes. Linear-time — no catastrophic
    backtracking.
    """

def expand(value: str, *, actions: set[str] | None = None) -> list[Directive]:
    """Expand one ``-D`` value into directives.

    A bare value is one inline directive; a leading ``@`` reads a directive file (one per line,
    ``#`` comments and blanks skipped), and ``@-`` reads stdin. Pure concatenation, no dedup. Pass
    ``actions`` to reject any directive whose action is outside that set. Raises
    :class:`DirectiveError` on a bad directive, unreadable file, or disallowed action.
    """

__all__: list[str]
