"""Python glue for spellbook-engine. Every name here is the compiled Rust module's."""

from . import spellbook_engine as _engine
from .spellbook_engine import *  # noqa: F403

__doc__ = _engine.__doc__
__all__ = _engine.__all__
