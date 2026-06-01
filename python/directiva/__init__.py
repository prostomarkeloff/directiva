"""directiva — a tiny, paste-friendly directive mini-language.

One directive fits on one line, in a CLI flag, in a CI config, or in a comment::

    ACTION : [<KIND>] NAME [@PATH] [=NOTE]

- ``parse(spec)`` → a :class:`Directive` you can match against plain ``(qualifier, names, scopes)``
  data.
- ``glob_match(pattern, text)`` → the engine's glob (``* ? {} [..] \\``), full-match, linear-time.
- ``expand(value)`` → the directives one ``-D`` value yields (an inline directive, or every line of
  a ``@file`` — ``@-`` reads stdin).

The crate is domain-agnostic: the action token is opaque (``Directive.action`` is the raw string),
and matching is over whatever names/scopes you pass. The :mod:`directiva.lint` submodule adds a
ready-made lint vocabulary (suppress / de-escalate / escalate / note / set) + a severity fold.
"""

from ._directiva import Directive, DirectiveError, Ladder, expand, glob_match, parse
from . import lint  # noqa: E402 — must follow the _directiva import (lint references Directive)

__all__ = ["Directive", "DirectiveError", "Ladder", "parse", "glob_match", "expand", "lint"]
